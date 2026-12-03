//! GNOSIX-INPUT-02 (Settings): the keyboard layout in the scene.
//!
//! The scene holds no keyboard authority. It reads the profile's layout
//! through the profile authority (`ReadKeyboard`), offers every layout the
//! `xkb` rules list describes, and sends one bounded write (`SetKeyboard`);
//! the authority checks that the layout compiles, keeps it and applies it,
//! and its answer is what Settings shows. No retry, no local fallback.

use super::*;
use crate::settings_keyboard::{KeyboardFacts, KeyboardPicker, preference_label, status_text};
use gnos_ux_profile_client::{
    KeyboardPreference, KeyboardProfileSnapshot, ProfileClient, SetKeyboardPreference,
};

/// How long a read of the profile's layout stands before the page reads it again.
const READ_AGAIN_AFTER: Duration = Duration::from_secs(10);

/// The keyboard layout as Settings last read it, and the picker.
#[derive(Default)]
pub(super) struct KeyboardState {
    snapshot: Option<KeyboardProfileSnapshot>,
    read_at: Option<Instant>,
    busy: bool,
    status: Option<String>,
    /// Every layout `xkb` describes (read once), used to name the current
    /// one and as the picker's list.
    catalogue: Option<KeyboardPicker>,
    open: bool,
}

impl SceneHost {
    /// What the Language & input page shows.
    pub(super) fn settings_keyboard_facts(&self) -> KeyboardFacts {
        let state = &self.utilities_state.keyboard;
        let current = state.snapshot.as_ref().map(|s| s.keyboard.as_ref());
        KeyboardFacts {
            writable: true,
            busy: state.busy,
            current: current.map(|preference| {
                preference.map(|p| {
                    preference_label(p, state.catalogue.as_ref().and_then(|c| c.describe(p)))
                })
            }),
            status: state.status.clone(),
            picker: state
                .catalogue
                .as_ref()
                .filter(|_| state.open)
                .map(|catalogue| catalogue.facts(current.flatten())),
        }
    }

    /// Read the profile's layout (and, once, the layout list), off the UI
    /// thread, at most every 10 s.
    pub(super) fn settings_read_keyboard(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.utilities_state.keyboard;
        if state.busy
            || state
                .read_at
                .is_some_and(|t| t.elapsed() < READ_AGAIN_AFTER)
        {
            return;
        }
        state.busy = true;
        state.read_at = Some(Instant::now());
        let need_catalogue = state.catalogue.is_none();
        cx.spawn(async move |this, cx| {
            let (snapshot, rules) = cx
                .background_executor()
                .spawn(async move {
                    let snapshot = ProfileClient::session().and_then(|c| c.read_keyboard());
                    let rules = need_catalogue.then(read_rules);
                    (snapshot, rules)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let state = &mut view.utilities_state.keyboard;
                println!(
                    "GNOS_UX_SETTINGS_LIVE keyboard_read outcome={}",
                    match &snapshot {
                        Ok(_) => "current".to_owned(),
                        Err(error) => format!("unavailable reason={error:?}"),
                    }
                );
                state.snapshot = snapshot.ok();
                if let Some(rules) = rules {
                    state.catalogue = Some(KeyboardPicker::open(rules));
                }
                state.busy = false;
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// The keyboard controls of the Language & input page.
    pub(super) fn settings_keyboard_control(
        &mut self,
        control: crate::settings_pages::LiveControl,
        cx: &mut Context<Self>,
    ) {
        use crate::settings_pages::LiveControl;
        match control {
            LiveControl::KeyboardPicker => {
                let state = &mut self.utilities_state.keyboard;
                state.open = !state.open;
                if state.open {
                    // Each opening starts from the whole list.
                    let catalogue = state
                        .catalogue
                        .get_or_insert_with(|| KeyboardPicker::open(read_rules()));
                    catalogue.query.clear();
                }
                println!("GNOS_UX_SETTINGS_LIVE keyboard_picker open={}", state.open);
            }
            LiveControl::KeyboardChoose(index) => {
                self.settings_keyboard_choose(usize::from(index), cx)
            }
            LiveControl::KeyboardClear => self.settings_keyboard_write(None, cx),
            _ => return,
        }
        self.refresh_settings_lines(cx);
        cx.notify();
    }

    /// Write the layout shown at `index` of the open picker, keeping the
    /// XKB options the profile already holds.
    fn settings_keyboard_choose(&mut self, index: usize, cx: &mut Context<Self>) {
        let state = &mut self.utilities_state.keyboard;
        if state.busy {
            return;
        }
        let Some(choice) = state
            .catalogue
            .as_ref()
            .filter(|_| state.open)
            .and_then(|catalogue| catalogue.shown(index))
            .cloned()
        else {
            return;
        };
        let options = state
            .snapshot
            .as_ref()
            .and_then(|s| s.keyboard.as_ref())
            .map(|k| k.options.clone())
            .unwrap_or_default();
        match choice.preference(&options) {
            Ok(preference) => {
                state.open = false;
                self.settings_keyboard_write(Some(preference), cx);
            }
            // The catalogue only offers names a preference can hold, so this
            // is a defect; say it rather than write something else.
            Err(error) => state.status = Some(error.to_string()),
        }
    }

    /// One write to the profile authority, then its fresh read-back.
    fn settings_keyboard_write(
        &mut self,
        keyboard: Option<KeyboardPreference>,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.utilities_state.keyboard;
        if state.busy {
            return;
        }
        let Some(snapshot) = &state.snapshot else {
            state.status = Some(gnos_i18n::t("The profile authority is not available.").into());
            return;
        };
        let request = SetKeyboardPreference {
            request_id: *uuid::Uuid::new_v4().as_bytes(),
            epoch: snapshot.epoch,
            profile_id: snapshot.profile_id,
            expected: snapshot.version.clone(),
            keyboard,
        };
        state.busy = true;
        state.status = None;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    ProfileClient::session().map(|client| client.set_keyboard_once(&request))
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let state = &mut view.utilities_state.keyboard;
                match result {
                    Ok(result) => {
                        println!(
                            "GNOS_UX_SETTINGS_LIVE keyboard_write state={:?} compositor={}",
                            result.state,
                            result
                                .receipt
                                .as_ref()
                                .and_then(|r| r.compositor.as_ref())
                                .map_or_else(|| "none".to_owned(), ToString::to_string)
                        );
                        state.status = Some(status_text(&result));
                        // The fresh read is the truth shown, whatever the receipt says.
                        state.snapshot = result.projection;
                    }
                    Err(error) => {
                        println!(
                            "GNOS_UX_SETTINGS_LIVE keyboard_write unavailable reason={error:?}"
                        );
                        state.status =
                            Some(gnos_i18n::t("The profile authority is not available.").into());
                        state.snapshot = None;
                    }
                }
                state.busy = false;
                state.read_at = Some(Instant::now());
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// A key while the picker is open on its page: the search takes text,
    /// Backspace, Enter (the first match) and Escape. Every other key stays
    /// Settings' own (arrows, Tab). Returns whether the picker took it.
    pub(super) fn settings_keyboard_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.utilities_state.keyboard.open
            || self.settings.page() != crate::settings_pages::PageId::LanguageAndRegion
        {
            return false;
        }
        let keystroke = &event.keystroke;
        if keystroke.modifiers.control || keystroke.modifiers.alt || keystroke.modifiers.platform {
            return false;
        }
        match keystroke.key.as_str() {
            "escape" => self.utilities_state.keyboard.open = false,
            "enter" => self.settings_keyboard_choose(0, cx),
            "backspace" => {
                if let Some(catalogue) = self.utilities_state.keyboard.catalogue.as_mut() {
                    catalogue.backspace();
                }
            }
            _ => match (
                keystroke.key_char.as_deref(),
                self.utilities_state.keyboard.catalogue.as_mut(),
            ) {
                (Some(text), Some(catalogue)) if text.chars().all(|c| !c.is_control()) => {
                    catalogue.type_text(text);
                }
                _ => return false,
            },
        }
        self.refresh_settings_lines(cx);
        cx.notify();
        true
    }
}

/// The `xkb` rules list's text, or why it cannot be read.
fn read_rules() -> Result<String, String> {
    std::fs::read_to_string(in_gnu_os_settings_core::XKB_RULES_LIST)
        .map_err(|error| format!("{}: {error}", in_gnu_os_settings_core::XKB_RULES_LIST))
}
