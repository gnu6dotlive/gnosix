//! Compile-time-gated pause points for the repository's crash and concurrency
//! gates.
//!
//! Nothing here runs unless a test configures it. The module is compiled for
//! this crate's own tests and for the `test-hooks` feature, which no production
//! build enables; `cargo xtask ci` runs the crate without that feature.
//!
//! The hook deliberately lives behind a process-global slot rather than an
//! environment variable read inside the store: a crashed commit is proven by a
//! child process that configures the slot itself and is then killed, so the
//! production write path never inspects the environment.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// How long a paused commit waits for the supervising process to kill it.
///
/// A misconfigured run must fail rather than hang the suite forever.
const MAX_PAUSE: Duration = Duration::from_secs(60);

/// The pause point installed for the next commit in this process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashPoint {
    /// Written once the candidate exists and before the atomic install, so the
    /// supervisor knows the crash window is open.
    pub marker: PathBuf,
}

static CRASH_POINT: OnceLock<Mutex<Option<CrashPoint>>> = OnceLock::new();

fn slot() -> &'static Mutex<Option<CrashPoint>> {
    CRASH_POINT.get_or_init(|| Mutex::new(None))
}

/// Installs or clears the crash point for this process.
pub fn set_crash_after_pending_write(point: Option<CrashPoint>) {
    *slot().lock().expect("crash point lock") = point;
}

/// Called between the candidate write and its atomic install.
pub(crate) fn after_pending_write(_candidate: &Path) {
    let point = slot().lock().expect("crash point lock").clone();
    let Some(point) = point else {
        return;
    };
    std::fs::write(&point.marker, b"candidate-written\n").expect("write crash marker");
    std::thread::sleep(MAX_PAUSE);
}
