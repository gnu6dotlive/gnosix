//! Read-only watch of the XDG application roots.
//!
//! The watcher arms inotify watches on the existing application directories
//! (and their real subdirectories), coalesces bursts into one rescan through
//! [`ApplicationCatalog::discover`] and reports a refresh only when the
//! effective catalog generation changed. It never mutates XDG state and never
//! executes anything read from a desktop entry.
//!
//! Event loss (`IN_Q_OVERFLOW`) forces a complete rescan. Roots and
//! subdirectories created after start are re-armed on the retry tick; an
//! unreadable or vanished directory is reported as a scan issue by the
//! discovery pass and never hides the previous catalog: the caller keeps the
//! last good snapshot until a new generation is published.

use crate::{
    ApplicationCatalog, ApplicationCatalogRoots, CatalogGeneration, DesktopEnvironment,
    LocalePreferences,
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    ffi::CString,
    io,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    path::PathBuf,
    time::{Duration, Instant},
};

const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(250);
const DEFAULT_MAX_COALESCE: Duration = Duration::from_secs(1);
const DEFAULT_RETRY_MISSING_ROOTS: Duration = Duration::from_secs(2);

/// Timing policy for [`CatalogWatcher`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogWatchOptions {
    /// Quiet time after the last event before one rescan is run.
    pub debounce: Duration,
    /// Upper bound on deferral while events keep arriving.
    pub max_coalesce: Duration,
    /// How often missing roots, vanished watches and failed watch additions are
    /// retried.
    pub retry_missing_roots: Duration,
}

impl Default for CatalogWatchOptions {
    fn default() -> Self {
        Self {
            debounce: DEFAULT_DEBOUNCE,
            max_coalesce: DEFAULT_MAX_COALESCE,
            retry_missing_roots: DEFAULT_RETRY_MISSING_ROOTS,
        }
    }
}

/// Why a rescan was run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogRefreshReason {
    /// Filesystem event(s) on a watched root or subdirectory.
    Event,
    /// The kernel queue overflowed or events were lost: full resync.
    Overflow,
    /// A root or subdirectory appeared, or watches had to be re-armed.
    Rearm,
}

impl CatalogRefreshReason {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Overflow => "overflow",
            Self::Rearm => "rearm",
        }
    }
}

/// One changed catalog generation produced by the watcher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogRefresh {
    pub catalog: ApplicationCatalog,
    pub reason: CatalogRefreshReason,
    /// Number of catalog issues reported by this scan.
    pub scan_errors: usize,
    /// Cumulative failures to arm or remove an inotify watch.
    pub watch_errors: u64,
}

const WATCH_MASK: u32 = libc::IN_CREATE
    | libc::IN_DELETE
    | libc::IN_CLOSE_WRITE
    | libc::IN_MOVED_FROM
    | libc::IN_MOVED_TO
    | libc::IN_ATTRIB
    | libc::IN_DELETE_SELF
    | libc::IN_MOVE_SELF
    | libc::IN_ONLYDIR;

const HEADER_LEN: usize = 16;

/// One inotify consumer over the ordered XDG application roots.
pub struct CatalogWatcher {
    fd: OwnedFd,
    roots: ApplicationCatalogRoots,
    locale: LocalePreferences,
    desktop: DesktopEnvironment,
    options: CatalogWatchOptions,
    watches: BTreeMap<PathBuf, i32>,
    wd_to_path: BTreeMap<i32, PathBuf>,
    last_generation: Option<CatalogGeneration>,
    pending_initial: Option<CatalogRefresh>,
    pending_since: Option<Instant>,
    pending_deadline: Option<Instant>,
    pending_reason: Option<CatalogRefreshReason>,
    watch_errors: u64,
}

impl CatalogWatcher {
    /// Start watching the given roots. When `baseline` is supplied, a scan is
    /// run immediately after arming the watches so a change between the
    /// caller's initial discovery and this start is not lost; a generation
    /// equal to the baseline is not reported.
    pub fn start(
        roots: ApplicationCatalogRoots,
        locale: LocalePreferences,
        desktop: DesktopEnvironment,
        options: CatalogWatchOptions,
        baseline: Option<CatalogGeneration>,
    ) -> Result<Self, String> {
        let raw = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if raw < 0 {
            return Err(format!("inotify_init1: {}", io::Error::last_os_error()));
        }
        let fd = unsafe { OwnedFd::from_raw_fd(raw) };
        let mut watcher = Self {
            fd,
            roots,
            locale,
            desktop,
            options,
            watches: BTreeMap::new(),
            wd_to_path: BTreeMap::new(),
            last_generation: baseline,
            pending_initial: None,
            pending_since: None,
            pending_deadline: None,
            pending_reason: None,
            watch_errors: 0,
        };
        watcher.sync_watches();
        watcher.pending_initial = watcher.refresh_now(CatalogRefreshReason::Rearm);
        Ok(watcher)
    }

    /// Block until the next changed catalog generation.
    pub fn wait(&mut self) -> Result<Option<CatalogRefresh>, String> {
        self.wait_impl(None)
    }

    /// Wait up to `timeout` for the next changed catalog generation.
    pub fn wait_timeout(&mut self, timeout: Duration) -> Result<Option<CatalogRefresh>, String> {
        self.wait_impl(Some(timeout))
    }

    fn wait_impl(&mut self, timeout: Option<Duration>) -> Result<Option<CatalogRefresh>, String> {
        let started_waiting = Instant::now();
        loop {
            if let Some(initial) = self.pending_initial.take() {
                return Ok(Some(initial));
            }
            let now = Instant::now();
            if self
                .pending_deadline
                .is_some_and(|deadline| now >= deadline)
            {
                let reason = self
                    .pending_reason
                    .take()
                    .unwrap_or(CatalogRefreshReason::Event);
                self.pending_since = None;
                self.pending_deadline = None;
                if let Some(refresh) = self.refresh_now(reason) {
                    return Ok(Some(refresh));
                }
                continue;
            }
            if let Some(limit) = timeout
                && started_waiting.elapsed() >= limit
            {
                return Ok(None);
            }

            let mut timeout_ms = -1_i32;
            if let Some(deadline) = self.pending_deadline {
                timeout_ms = deadline.saturating_duration_since(now).as_millis() as i32;
            } else if self.needs_rearm() {
                timeout_ms = self.options.retry_missing_roots.as_millis() as i32;
            }
            if let Some(limit) = timeout {
                let remaining = limit.saturating_sub(started_waiting.elapsed());
                let remaining_ms = remaining.as_millis().max(1) as i32;
                timeout_ms = if timeout_ms < 0 {
                    remaining_ms
                } else {
                    timeout_ms.min(remaining_ms)
                };
            }

            let mut pollfd = libc::pollfd {
                fd: self.fd.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            let ready = unsafe { libc::poll(&mut pollfd, 1, timeout_ms) };
            if ready < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(format!("poll: {error}"));
            }
            if ready == 0 {
                if self.pending_deadline.is_none() && self.needs_rearm() && self.sync_watches() > 0
                {
                    self.schedule_rearm();
                }
                continue;
            }
            let mut buffer = [0_u8; 4096];
            loop {
                let count = unsafe {
                    libc::read(
                        self.fd.as_raw_fd(),
                        buffer.as_mut_ptr().cast::<libc::c_void>(),
                        buffer.len(),
                    )
                };
                if count > 0 {
                    self.consume_events(&buffer[..count as usize], Instant::now());
                    continue;
                }
                if count == 0 {
                    break;
                }
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::WouldBlock {
                    break;
                }
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(format!("read: {error}"));
            }
        }
    }

    fn consume_events(&mut self, buffer: &[u8], now: Instant) {
        let mut offset = 0;
        let mut relevant = false;
        let mut overflow = false;
        while offset + HEADER_LEN <= buffer.len() {
            let wd = i32::from_ne_bytes(buffer[offset..offset + 4].try_into().unwrap());
            let mask = u32::from_ne_bytes(buffer[offset + 4..offset + 8].try_into().unwrap());
            let name_len =
                u32::from_ne_bytes(buffer[offset + 12..offset + 16].try_into().unwrap()) as usize;
            offset += HEADER_LEN;
            let Some(name_bytes) = buffer.get(offset..offset.saturating_add(name_len)) else {
                break;
            };
            offset += name_len;
            if mask & libc::IN_Q_OVERFLOW != 0 {
                overflow = true;
                continue;
            }
            if mask & libc::IN_IGNORED != 0 {
                if let Some(path) = self.wd_to_path.remove(&wd) {
                    self.watches.remove(&path);
                }
                relevant = true;
                continue;
            }
            if mask & libc::IN_DELETE_SELF != 0 {
                if let Some(path) = self.wd_to_path.remove(&wd) {
                    self.watches.remove(&path);
                }
                relevant = true;
                continue;
            }
            // Every event in a watched application directory can change the
            // effective catalog: files, directories (new nested roots) or the
            // directory's own attributes. The name is diagnostic only.
            let _ = name_bytes;
            relevant = true;
        }
        if overflow {
            self.pending_since = None;
            self.pending_deadline = Some(now);
            self.pending_reason = Some(CatalogRefreshReason::Overflow);
            // Immediate resync: clear the queue deadline and return a refresh
            // from the next loop iteration without debounce.
        } else if relevant {
            self.schedule_event(now);
        }
    }

    fn schedule_event(&mut self, now: Instant) {
        let since = *self.pending_since.get_or_insert(now);
        let mut deadline = now + self.options.debounce;
        let ceiling = since + self.options.max_coalesce;
        if deadline > ceiling {
            deadline = ceiling;
        }
        self.pending_deadline = Some(deadline);
        if self.pending_reason.is_none() {
            self.pending_reason = Some(CatalogRefreshReason::Event);
        }
    }

    fn schedule_rearm(&mut self) {
        let now = Instant::now();
        self.pending_since = Some(now);
        self.pending_deadline = Some(now);
        self.pending_reason = Some(CatalogRefreshReason::Rearm);
    }

    fn refresh_now(&mut self, reason: CatalogRefreshReason) -> Option<CatalogRefresh> {
        let catalog = ApplicationCatalog::discover(&self.roots, &self.locale, self.desktop.clone());
        let scan_errors = catalog.issues().len();
        self.sync_watches();
        let changed = self.last_generation.as_ref() != Some(catalog.generation());
        self.last_generation = Some(catalog.generation().clone());
        if changed {
            Some(CatalogRefresh {
                catalog,
                reason,
                scan_errors,
                watch_errors: self.watch_errors,
            })
        } else {
            None
        }
    }

    fn needs_rearm(&self) -> bool {
        self.watch_errors > 0
            || self
                .roots
                .application_dirs()
                .iter()
                .any(|root| !self.watches.contains_key(root))
    }

    fn sync_watches(&mut self) -> usize {
        let desired = self.desired_directories();
        let stale: Vec<PathBuf> = self
            .watches
            .keys()
            .filter(|path| !desired.contains(*path))
            .cloned()
            .collect();
        for path in stale {
            if let Some(wd) = self.watches.remove(&path) {
                let removed = unsafe { libc::inotify_rm_watch(self.fd.as_raw_fd(), wd) };
                if removed < 0 {
                    let error = io::Error::last_os_error();
                    if error.raw_os_error() != Some(libc::EINVAL) {
                        self.watch_errors = self.watch_errors.saturating_add(1);
                    }
                }
                self.wd_to_path.remove(&wd);
            }
        }
        let mut added = 0;
        for path in desired {
            if self.watches.contains_key(&path) {
                continue;
            }
            let Ok(c_string) = CString::new(path.as_os_str().as_encoded_bytes()) else {
                self.watch_errors = self.watch_errors.saturating_add(1);
                continue;
            };
            let wd = unsafe {
                libc::inotify_add_watch(self.fd.as_raw_fd(), c_string.as_ptr(), WATCH_MASK)
            };
            if wd < 0 {
                let error = io::Error::last_os_error();
                // A missing root/subdirectory is expected while a package is
                // being installed or removed; retry later, never fail the
                // watcher. Only real kernel/resource failures are counted.
                if !matches!(
                    error.raw_os_error(),
                    Some(libc::ENOENT) | Some(libc::ENOTDIR)
                ) {
                    self.watch_errors = self.watch_errors.saturating_add(1);
                }
                continue;
            }
            if let Some(old_path) = self.wd_to_path.insert(wd, path.clone()) {
                self.watches.remove(&old_path);
            }
            self.watches.insert(path, wd);
            added += 1;
        }
        added
    }

    fn desired_directories(&self) -> BTreeSet<PathBuf> {
        let mut directories = BTreeSet::new();
        let mut queue: VecDeque<PathBuf> = self.roots.application_dirs().iter().cloned().collect();
        while let Some(directory) = queue.pop_front() {
            if !directories.insert(directory.clone()) {
                continue;
            }
            let metadata = match std::fs::metadata(&directory) {
                Ok(metadata) if metadata.is_dir() => metadata,
                _ => {
                    directories.remove(&directory);
                    continue;
                }
            };
            let _ = metadata;
            let Ok(entries) = std::fs::read_dir(&directory) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(file_type) = entry.file_type() else {
                    continue;
                };
                // Match discovery: real subdirectories only, never following
                // symlinked directories into a cycle.
                if file_type.is_dir() {
                    queue.push_back(entry.path());
                }
            }
        }
        directories
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CatalogIssueKind, DesktopEnvironment, LocalePreferences};
    use std::{
        env, fs,
        path::Path,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT: AtomicU64 = AtomicU64::new(1);

    struct TempTree {
        root: PathBuf,
    }

    impl TempTree {
        fn new() -> Self {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let root =
                env::temp_dir().join(format!("gnosix-catalog-watch-{}-{id}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }

        fn applications(&self) -> PathBuf {
            let path = self.root.join("applications");
            fs::create_dir_all(&path).unwrap();
            path
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn options() -> CatalogWatchOptions {
        CatalogWatchOptions {
            debounce: Duration::from_millis(60),
            max_coalesce: Duration::from_millis(400),
            retry_missing_roots: Duration::from_millis(60),
        }
    }

    fn discover(root: &Path) -> ApplicationCatalog {
        ApplicationCatalog::discover(
            &ApplicationCatalogRoots::from_application_dirs(vec![root.to_path_buf()]),
            &LocalePreferences::neutral(),
            DesktopEnvironment::default(),
        )
    }

    fn app(name: &str) -> String {
        format!("[Desktop Entry]\nType=Application\nName={name}\nExec=/usr/bin/true\n")
    }

    #[test]
    fn installed_and_removed_entries_are_reported_once_per_generation() {
        let tree = TempTree::new();
        let root = tree.applications();
        let baseline = discover(&root);
        let mut watcher = CatalogWatcher::start(
            ApplicationCatalogRoots::from_application_dirs(vec![root.clone()]),
            LocalePreferences::neutral(),
            DesktopEnvironment::default(),
            options(),
            Some(baseline.generation().clone()),
        )
        .unwrap();

        fs::write(root.join("alpha.desktop"), app("Alpha")).unwrap();
        let refresh = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("install refresh");
        assert_eq!(refresh.reason, CatalogRefreshReason::Event);
        assert_eq!(refresh.scan_errors, 0);
        assert_eq!(refresh.catalog.entries().len(), 1);
        assert_eq!(refresh.catalog.entries()[0].name, "Alpha");
        assert_eq!(refresh.catalog.generation(), discover(&root).generation());

        // No second report for the same generation.
        assert!(
            watcher
                .wait_timeout(Duration::from_millis(250))
                .unwrap()
                .is_none()
        );

        fs::write(root.join("alpha.desktop"), app("Alpha Updated")).unwrap();
        let update = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("update refresh");
        assert_eq!(update.catalog.entries()[0].name, "Alpha Updated");

        fs::remove_file(root.join("alpha.desktop")).unwrap();
        let removed = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("remove refresh");
        assert!(removed.catalog.entries().is_empty());
    }

    #[test]
    fn a_burst_of_entries_is_coalesced_into_one_refresh() {
        let tree = TempTree::new();
        let root = tree.applications();
        let baseline = discover(&root);
        let mut watcher = CatalogWatcher::start(
            ApplicationCatalogRoots::from_application_dirs(vec![root.clone()]),
            LocalePreferences::neutral(),
            DesktopEnvironment::default(),
            CatalogWatchOptions {
                debounce: Duration::from_millis(160),
                max_coalesce: Duration::from_millis(500),
                retry_missing_roots: Duration::from_millis(100),
            },
            Some(baseline.generation().clone()),
        )
        .unwrap();

        for i in 0..8 {
            fs::write(
                root.join(format!("app{i}.desktop")),
                app(&format!("App {i}")),
            )
            .unwrap();
        }
        let refresh = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("burst refresh");
        assert_eq!(refresh.catalog.entries().len(), 8);
        assert!(
            watcher
                .wait_timeout(Duration::from_millis(300))
                .unwrap()
                .is_none(),
            "the burst coalesces into one rescan"
        );
    }

    #[test]
    fn nested_directory_and_missing_root_are_armed_later() {
        let tree = TempTree::new();
        let root = tree.root.join("late-applications");
        let baseline = discover(&root);
        let mut watcher = CatalogWatcher::start(
            ApplicationCatalogRoots::from_application_dirs(vec![root.clone()]),
            LocalePreferences::neutral(),
            DesktopEnvironment::default(),
            options(),
            Some(baseline.generation().clone()),
        )
        .unwrap();
        fs::create_dir_all(root.join("vendor")).unwrap();
        fs::write(root.join("vendor/app.desktop"), app("Vendor App")).unwrap();
        let refresh = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("late root refresh");
        assert_eq!(refresh.reason, CatalogRefreshReason::Rearm);
        assert_eq!(refresh.catalog.entries().len(), 1);

        fs::write(root.join("vendor/second.desktop"), app("Second")).unwrap();
        let nested = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("nested refresh");
        assert_eq!(nested.catalog.entries().len(), 2);
    }

    #[test]
    fn bad_entry_issues_are_counted_without_hiding_the_good_entries() {
        let tree = TempTree::new();
        let root = tree.applications();
        let baseline = discover(&root);
        let mut watcher = CatalogWatcher::start(
            ApplicationCatalogRoots::from_application_dirs(vec![root.clone()]),
            LocalePreferences::neutral(),
            DesktopEnvironment::default(),
            options(),
            Some(baseline.generation().clone()),
        )
        .unwrap();
        fs::write(root.join("good.desktop"), app("Good")).unwrap();
        fs::write(root.join("bad.desktop"), "not a desktop entry\n").unwrap();
        let refresh = watcher
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("refresh with issues");
        assert_eq!(refresh.catalog.entries().len(), 1);
        assert_eq!(refresh.scan_errors, 1);
        assert!(
            refresh
                .catalog
                .issues()
                .iter()
                .any(|issue| issue.kind == CatalogIssueKind::MissingDesktopEntrySection)
        );
    }
}
