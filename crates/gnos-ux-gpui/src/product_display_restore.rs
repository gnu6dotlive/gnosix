//! DISPLAY-02: the layout kept in Settings › Display is applied again at
//! session start, so it survives a reboot with nothing added to Hyprland's
//! config. Each kept output is matched by its description, not by the
//! port it was on; an output not connected, disabled, or sharing its
//! description with another is left as it is.
//!
//! Receipt: `GNOS_UX_DISPLAY_RESTORE state=no_layout|refused|applied …`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static STARTED: AtomicBool = AtomicBool::new(false);

/// Where the kept layout lives: beside the lock settings,
/// `~/.config/gnosix/displays.json`.
pub fn kept_layout_dir() -> Option<PathBuf> {
    gnos_lock::default_path().and_then(|p| p.parent().map(PathBuf::from))
}

/// Applies the kept layout once per process, on its own thread.
pub fn ensure_restored() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawn = std::thread::Builder::new()
        .name("gnos-display-restore".into())
        .spawn(restore);
    if let Err(error) = spawn {
        eprintln!("GNOS_UX_DISPLAY_RESTORE state=refused error={error}");
    }
}

fn restore() {
    let Some(path) = kept_layout_dir().map(|d| d.join("displays.json")) else {
        println!("GNOS_UX_DISPLAY_RESTORE state=no_layout reason=no_config_dir");
        return;
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("GNOS_UX_DISPLAY_RESTORE state=no_layout");
            return;
        }
        Err(error) => {
            eprintln!("GNOS_UX_DISPLAY_RESTORE state=refused error={error}");
            return;
        }
    };
    let kept = match gnos_utilities::parse_kept(&text) {
        Ok(kept) => kept,
        Err(error) => {
            eprintln!("GNOS_UX_DISPLAY_RESTORE state=refused error={error:?}");
            return;
        }
    };
    let present = match gnos_utilities::read_outputs() {
        Ok(present) => present,
        Err(error) => {
            eprintln!("GNOS_UX_DISPLAY_RESTORE state=refused error={error:?}");
            return;
        }
    };
    let plan = gnos_utilities::restore_plan(&kept, &present);
    let mut failed = 0usize;
    for spec in &plan.apply {
        if let Err(error) = gnos_utilities::apply(spec) {
            failed += 1;
            eprintln!(
                "GNOS_UX_DISPLAY_RESTORE output={} error={error:?}",
                spec.output
            );
        }
    }
    println!(
        "GNOS_UX_DISPLAY_RESTORE state=applied kept={} applied={} unchanged={} absent={} ambiguous={} failed={failed}",
        kept.len(),
        plan.apply.len() - failed,
        plan.unchanged,
        plan.absent,
        plan.ambiguous,
    );
}
