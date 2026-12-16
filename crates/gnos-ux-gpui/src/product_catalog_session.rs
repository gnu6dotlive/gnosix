//! Process-global, read-only application-catalog observation for the product.
//!
//! One watcher thread per process watches the XDG application roots off the
//! compositor thread, rescanning through `ApplicationCatalog::discover` and
//! publishing only a changed generation. `SceneHost` observes the session and
//! swaps the runtime's catalog atomically; the previous catalog stays current
//! until the next complete one is accepted.
//!
//! The watcher owns no mutation path: it reads the filesystem and never
//! executes a desktop entry.

use futures::{StreamExt, channel::mpsc};
use gnosix_application_catalog::{
    ApplicationCatalog, ApplicationCatalogRoots, DesktopEnvironment, LocalePreferences,
    watch::{CatalogRefresh, CatalogWatchOptions, CatalogWatcher},
};
use gpui::{AppContext, Context, Entity};
use std::sync::Arc;

pub struct CatalogSession {
    snapshot: Option<Arc<ApplicationCatalog>>,
    scan_errors_total: u64,
    started: bool,
}

#[derive(Clone)]
struct CatalogGlobal(Entity<CatalogSession>);
impl gpui::Global for CatalogGlobal {}

impl CatalogSession {
    fn new() -> Self {
        Self {
            snapshot: None,
            scan_errors_total: 0,
            started: false,
        }
    }

    pub fn shared(cx: &mut gpui::App) -> Entity<Self> {
        if let Some(global) = cx.try_global::<CatalogGlobal>() {
            return global.0.clone();
        }
        let entity = cx.new(|_| Self::new());
        cx.set_global(CatalogGlobal(entity.clone()));
        entity
    }

    pub fn snapshot(&self) -> Option<&Arc<ApplicationCatalog>> {
        self.snapshot.as_ref()
    }

    pub const fn started(&self) -> bool {
        self.started
    }

    pub const fn scan_errors_total(&self) -> u64 {
        self.scan_errors_total
    }

    fn accept(&mut self, refresh: CatalogRefresh, cx: &mut Context<Self>) {
        let previous_generation = self
            .snapshot
            .as_ref()
            .map_or_else(|| "none".to_owned(), |catalog| catalog.generation().hex());
        let reason = refresh.reason.slug();
        let scan_errors = refresh.scan_errors;
        let watch_errors = refresh.watch_errors;
        let catalog = Arc::new(refresh.catalog);
        self.scan_errors_total = self.scan_errors_total.saturating_add(scan_errors as u64);
        println!(
            "GNOS_UX_APPLICATION_CATALOG status=refreshed reason={reason} entries={} visible={} issues={} issue_counts={:?} scan_errors={scan_errors} scan_errors_total={} watch_errors={watch_errors} desktop={:?} generation={} previous_generation={previous_generation}",
            catalog.entries().len(),
            catalog.visible_entries().count(),
            catalog.issues().len(),
            catalog.issue_counts(),
            self.scan_errors_total,
            catalog.desktop_environment().names(),
            catalog.generation().hex(),
        );
        self.snapshot = Some(catalog);
        cx.notify();
    }
}

/// Start the catalog watcher once per process, seeded with the catalog the
/// scene discovered at startup. The initial snapshot is available immediately
/// even before the watcher thread has armed its watches.
pub fn ensure_observation(
    session: &Entity<CatalogSession>,
    initial: Arc<ApplicationCatalog>,
    cx: &mut gpui::App,
) {
    session.update(cx, |this, cx| {
        if this.snapshot.is_none() {
            this.snapshot = Some(Arc::clone(&initial));
        }
        if this.started {
            return;
        }
        this.started = true;
        let roots = match ApplicationCatalogRoots::from_environment() {
            Ok(roots) => roots,
            Err(error) => {
                eprintln!("GNOS_UX_APPLICATION_CATALOG status=unavailable reason={error:?}");
                return;
            }
        };
        let locale = LocalePreferences::from_environment();
        let desktop = DesktopEnvironment::from_environment();
        let baseline = initial.generation().clone();
        let entity = cx.entity();
        let (sender, mut receiver) = mpsc::unbounded::<CatalogRefresh>();
        let spawn = std::thread::Builder::new()
            .name("gnos-app-catalog-observer".into())
            .spawn(move || {
                let mut watcher = match CatalogWatcher::start(
                    roots,
                    locale,
                    desktop,
                    CatalogWatchOptions::default(),
                    Some(baseline),
                ) {
                    Ok(watcher) => watcher,
                    Err(error) => {
                        eprintln!(
                            "GNOS_UX_APPLICATION_CATALOG status=unavailable reason=observer_start_failed error={error}"
                        );
                        return;
                    }
                };
                loop {
                    match watcher.wait() {
                        Ok(Some(refresh)) => {
                            if sender.unbounded_send(refresh).is_err() {
                                break;
                            }
                        }
                        Ok(None) => {}
                        Err(error) => {
                            eprintln!(
                                "GNOS_UX_APPLICATION_CATALOG status=observer_failed error={error}"
                            );
                            break;
                        }
                    }
                }
            });
        if let Err(error) = spawn {
            this.started = false;
            eprintln!(
                "GNOS_UX_APPLICATION_CATALOG status=unavailable reason=observer_thread_failed error={error}"
            );
            return;
        }
        cx.spawn(async move |_this, task_cx| {
            while let Some(refresh) = receiver.next().await {
                entity.update(&mut *task_cx, |this, cx| this.accept(refresh, cx));
            }
        })
        .detach();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_starts_without_a_snapshot_and_with_no_scan_error() {
        let session = CatalogSession::new();
        assert!(session.snapshot().is_none());
        assert!(!session.started());
        assert_eq!(session.scan_errors_total(), 0);
    }
}
