//! ADR-030: retuile des fenêtres Hyprland délégué au compositeur.
//!
//! The mockup's launch retile makes the windows already on the workspace
//! slide into their new tiles before the new card lands (ending 40 ms before
//! landing). The shell does not compose client windows: it writes the
//! managed `gnosix-retile.lua` snippet (`windowsMove` animation, duration
//! from `motion_retile_ms`) and asks Hyprland to reload its config when the
//! snippet changed. Hyprland animates the real windows; the shell keeps its
//! own arrival flight. `held.window` (a contract with no path in the
//! mockup) stays unwired by decision.

use std::path::PathBuf;
use std::process::Command;

/// Hyprland `speed` is in deciseconds (100 ms; 1.4 = 140 ms), clamped to
/// its documented 0..=10 range. 0 disables the animation (jump).
pub fn speed_deciseconds(retile_ms: u32) -> f32 {
    (retile_ms as f32 / 100.0).clamp(0.0, 10.0)
}

/// The managed Lua snippet sourced by the Hyprland config. Kept small and
/// deterministic so `apply_for_launch` skips the config reload when the
/// operator's retile duration did not change.
pub fn lua_snippet(retile_ms: u32) -> String {
    let scheduled = retile_ms > 0;
    let ms = if scheduled { retile_ms } else { 0 };
    format!(
        "-- Gnosix managed — délégué au compositeur (ADR-030).\n\
         -- Ne pas éditer : Réglages › Mouvements › Retuilage au lancement.\n\
         hl.curve(\"gnosixRetile\", {{ type = \"bezier\", points = {{ {{ 0.2, 0 }}, {{ 0, 1 }} }} }})\n\
         hl.animation({{\n\
             leaf = \"windowsMove\",\n\
             enabled = {scheduled},\n\
             speed = {speed:.2},\n\
             bezier = \"gnosixRetile\",\n\
             style = \"slide\",\n\
         }})\n",
        scheduled = if scheduled { "true" } else { "false" },
        speed = speed_deciseconds(ms),
    )
}

fn config_base() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
}

/// `$XDG_CONFIG_HOME/hypr/gnosix-retile.lua` (fallback `~/.config`).
pub fn snippet_path() -> Option<PathBuf> {
    Some(config_base()?.join("hypr").join("gnosix-retile.lua"))
}

/// Apply the delegated retile for the current launch.
/// `reduced_motion` (or `motion_retile_ms == 0`) disables the animation so
/// windows jump to their tiles, as the declared reduced contract requires.
pub fn apply_for_launch(reduced_motion: bool) -> Result<String, String> {
    let prefs = crate::surface_prefs::current();
    let retile_ms = if reduced_motion {
        0
    } else {
        prefs.motion_retile_ms
    };
    let Some(path) = snippet_path() else {
        return Err("no config directory".to_owned());
    };
    let snippet = lua_snippet(retile_ms);
    let current = std::fs::read_to_string(&path).ok();
    let changed = current.as_deref() != Some(snippet.as_str());
    if changed {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        std::fs::write(&path, &snippet).map_err(|error| error.to_string())?;
        // Reload is needed only when the managed animation snippet changed;
        // Hyprland picks the new windowsMove duration up for the next window.
        let output = Command::new("hyprctl")
            .args(["reload", "config-only"])
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(format!(
                "hyprctl reload: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
    }
    let outcome = if changed { "reloaded" } else { "unchanged" };
    let speed = speed_deciseconds(retile_ms);
    let verified = verify_windows_move(speed, retile_ms > 0);
    let receipt = format!(
        "GNOS_UX_HYPRLAND_RETILE source=hyprland leaf=windowsMove retile_ms={retile_ms} speed_ds={speed:.2} outcome={outcome} verified={verified}"
    );
    println!("{receipt}");
    Ok(receipt)
}

/// Read Hyprland's effective animation config (`hyprctl animations`) and
/// check the delegated `windowsMove` leaf matches the snippet we wrote.
fn verify_windows_move(speed: f32, enabled: bool) -> bool {
    let Ok(output) = Command::new("hyprctl").arg("animations").output() else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(start) = text.find("name: windowsMove") else {
        return false;
    };
    let block = &text[start..];
    let block = block.split("\n\n").next().unwrap_or(block);
    let parsed_speed = block.lines().find_map(|line| {
        line.trim()
            .strip_prefix("speed:")
            .and_then(|value| value.trim().parse::<f32>().ok())
    });
    let parsed_enabled = block.lines().find_map(|line| {
        line.trim()
            .strip_prefix("enabled:")
            .and_then(|value| value.trim().parse::<i32>().ok())
    });
    let speed_ok = parsed_speed.is_some_and(|value| (value - speed).abs() <= 0.015);
    let enabled_ok = parsed_enabled.is_some_and(|value| value == i32::from(enabled));
    speed_ok && enabled_ok
}

/// Log the delegated retile receipt without failing a launch when Hyprland
/// is absent (tests, nested without the snippet, non-Hyprland sessions).
pub fn apply_for_launch_logged(reduced_motion: bool) {
    if let Err(error) = apply_for_launch(reduced_motion) {
        println!(
            "GNOS_UX_HYPRLAND_RETILE source=hyprland leaf=windowsMove outcome=failed detail={error}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_is_the_retile_duration_in_deciseconds() {
        assert_eq!(speed_deciseconds(140), 1.4);
        assert_eq!(speed_deciseconds(0), 0.0);
        assert_eq!(speed_deciseconds(200), 2.0);
        assert_eq!(speed_deciseconds(5_000), 10.0);
    }

    #[test]
    fn the_snippet_delegates_windows_move_to_hyprland() {
        let scheduled = lua_snippet(140);
        assert!(scheduled.contains("leaf = \"windowsMove\""));
        assert!(scheduled.contains("enabled = true"));
        assert!(scheduled.contains("speed = 1.40"));
        assert!(scheduled.contains("hl.curve(\"gnosixRetile\""));
        assert!(scheduled.contains("bezier = \"gnosixRetile\""));
        assert!(scheduled.contains("style = \"slide\""));
        let jump = lua_snippet(0);
        assert!(jump.contains("enabled = false"));
        assert!(jump.contains("speed = 0.00"));
    }
}
