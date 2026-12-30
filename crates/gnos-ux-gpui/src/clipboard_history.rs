//! Agnosix M2/Q11: the clipboard's history.
//!
//! The last copies, newest first, with the application they came from; at
//! most three entries per application (the mockup's rule), click an entry to
//! copy it again (`activate`), "Clear all" empties the history. Native copy
//! capture is a separate authority; this pure model is what the panel shows
//! and what the scene reads.

/// One copied text, with the application that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardEntry {
    pub app: String,
    pub text: String,
}

/// The history model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClipboardHistory {
    entries: Vec<ClipboardEntry>,
    active: Option<usize>,
}

/// How many copies of one application are kept.
pub const PER_APP: usize = 3;

impl ClipboardHistory {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build from the mockup's three sample entries (lab/clipboard fixture).
    pub fn sample() -> Self {
        let mut history = Self::new();
        history.record("files", "~/Projects/gnosix/docs/status/STATUS.md");
        history.record(
            "code",
            "pub fn deck_profile(cards: &[Card], m: f32) -> Profile",
        );
        history.record("terminal", "cargo xtask ci");
        history
    }

    pub fn entries(&self) -> &[ClipboardEntry] {
        &self.entries
    }

    pub fn active(&self) -> Option<usize> {
        self.active
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Record a new copy: newest first; an identical text from the same app
    /// moves to the front instead of duplicating; an app keeps at most
    /// `PER_APP` entries (the oldest of that app leaves).
    pub fn record(&mut self, app: &str, text: &str) {
        let entry = ClipboardEntry {
            app: app.to_owned(),
            text: text.to_owned(),
        };
        self.entries.retain(|existing| *existing != entry);
        self.entries.insert(0, entry);
        let app = app.to_owned();
        let mut seen = 0usize;
        self.entries.retain(|existing| {
            if existing.app != app {
                return true;
            }
            seen += 1;
            seen <= PER_APP
        });
        self.active = None;
    }

    /// Copy an entry again; returns its text (none if the index is stale).
    pub fn activate(&mut self, index: usize) -> Option<String> {
        let text = self.entries.get(index).map(|e| e.text.clone())?;
        self.active = Some(index);
        Some(text)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.active = None;
    }

    /// The status line: "Copied: …" for the active entry, else the hint, or
    /// the empty state.
    pub fn status(&self) -> String {
        if self.entries.is_empty() {
            return gnos_i18n::t("Clipboard is empty").to_owned();
        }
        match self.active.and_then(|i| self.entries.get(i)) {
            Some(entry) => format!(
                "{}{}",
                gnos_i18n::t("Copied: "),
                entry.text.chars().take(36).collect::<String>()
            ),
            None => gnos_i18n::t("Click an entry to copy it.").to_owned(),
        }
    }

    /// The row label: the text, or the app name when empty.
    pub fn label(&self, index: usize) -> &str {
        self.entries
            .get(index)
            .map_or("", |e| if e.text.is_empty() { &e.app } else { &e.text })
    }
}

/// Parse a clipboard watcher wire line (`{"event":"clipboard","text":…}`).
pub fn parse_clipboard_wire(line: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    if value.get("event")?.as_str()? != "clipboard" {
        return None;
    }
    let text = value.get("text")?.as_str()?;
    (!text.is_empty()).then(|| text.to_owned())
}

/// Real clipboard authority on Wayland: `wl-copy` writes, `wl-paste` reads
/// and `wl-copy --clear` empties the selection. Failures are reported as
/// `false`/`None` and the history keeps working in-process.
pub fn system_clipboard_set(text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().is_ok_and(|status| status.success())
}

pub fn system_clipboard_get() -> Option<String> {
    let output = std::process::Command::new("wl-paste")
        .arg("--no-newline")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    (!text.is_empty()).then_some(text)
}

pub fn system_clipboard_clear() -> bool {
    std::process::Command::new("wl-copy")
        .arg("--clear")
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_identical_moves_to_the_front_and_an_app_keeps_three() {
        let mut h = ClipboardHistory::new();
        assert!(h.is_empty());
        assert_eq!(h.status(), gnos_i18n::t("Clipboard is empty"));
        for i in 1..=4 {
            h.record("term", &format!("cmd {i}"));
        }
        let texts: Vec<&str> = h.entries().iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts, ["cmd 4", "cmd 3", "cmd 2"]);
        // Re-copying an old text moves it to the front without duplicating.
        h.record("term", "cmd 2");
        let texts: Vec<&str> = h.entries().iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts, ["cmd 2", "cmd 4", "cmd 3"]);
        // Another app's entries are independent and stay newest first.
        h.record("files", "README");
        assert_eq!(h.entries()[0].app, "files");
        assert_eq!(h.entries().len(), 4);
    }

    #[test]
    fn activating_copies_and_clear_empties_the_history() {
        let mut h = ClipboardHistory::sample();
        assert_eq!(h.entries().len(), 3);
        assert_eq!(h.entries()[0].app, "terminal");
        assert_eq!(
            h.activate(1).as_deref(),
            Some("pub fn deck_profile(cards: &[Card], m: f32) -> Profile")
        );
        assert_eq!(h.active(), Some(1));
        assert!(h.status().starts_with(gnos_i18n::t("Copied: ")));
        assert_eq!(h.activate(99), None);
        assert_eq!(h.active(), Some(1), "a stale index changes nothing");
        h.clear();
        assert!(h.is_empty());
        assert_eq!(h.active(), None);
        assert_eq!(h.status(), gnos_i18n::t("Clipboard is empty"));
    }

    #[test]
    fn clipboard_watcher_lines_parse_only_clipboard_events() {
        assert_eq!(
            parse_clipboard_wire(r#"{"event":"clipboard","text":"hello"}"#),
            Some("hello".to_owned())
        );
        assert_eq!(
            parse_clipboard_wire(r#"{"event":"clipboard","text":""}"#),
            None
        );
        assert_eq!(
            parse_clipboard_wire(r#"{"event":"move","x":1,"y":2}"#),
            None
        );
        assert_eq!(parse_clipboard_wire("not json"), None);
    }
}
