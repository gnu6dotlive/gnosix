//! TRAY-02: the shell serves the StatusNotifierItem watcher itself, so
//! applications can register their tray icons with no other shell running.
//! It never displaces a watcher that already serves (`NameTaken` is a
//! receipt, not a failure), and the tray host registers with whichever
//! watcher owns the name.
//!
//! Receipt: `GNOS_UX_TRAY_WATCHER state=serving|item_registered|
//! item_unregistered|host_registered|hosts_unregistered|name_taken|ended`.

use gnos_tray_watcher::{ServeError, WatcherEvent};
use std::sync::atomic::{AtomicBool, Ordering};

static STARTED: AtomicBool = AtomicBool::new(false);

/// Starts the watcher once per process, on its own thread.
pub fn ensure_watcher() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawn = std::thread::Builder::new()
        .name("gnos-tray-watcher".into())
        .spawn(|| {
            let result = gnos_tray_watcher::run_session(|event| match event {
                WatcherEvent::Serving => println!("GNOS_UX_TRAY_WATCHER state=serving"),
                WatcherEvent::ItemRegistered(id) => {
                    println!("GNOS_UX_TRAY_WATCHER state=item_registered item={id}")
                }
                WatcherEvent::ItemUnregistered(id) => {
                    println!("GNOS_UX_TRAY_WATCHER state=item_unregistered item={id}")
                }
                WatcherEvent::HostRegistered(host) => {
                    println!("GNOS_UX_TRAY_WATCHER state=host_registered host={host}")
                }
                WatcherEvent::HostsUnregistered(n) => {
                    println!("GNOS_UX_TRAY_WATCHER state=hosts_unregistered count={n}")
                }
            });
            match result {
                Err(ServeError::NameTaken { owner }) => println!(
                    "GNOS_UX_TRAY_WATCHER state=name_taken owner={}",
                    owner.as_deref().unwrap_or("unknown")
                ),
                Err(error) => eprintln!("GNOS_UX_TRAY_WATCHER state=ended error={error}"),
                Ok(()) => {}
            }
        });
    if let Err(error) = spawn {
        eprintln!("GNOS_UX_TRAY_WATCHER state=ended error={error}");
    }
}
