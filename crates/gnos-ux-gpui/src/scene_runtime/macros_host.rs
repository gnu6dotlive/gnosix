//! V-008: running a macro of the authority table (Jokers).
//!
//! A macro plays its steps in order; a step without its authority or its
//! application is skipped and counted (the mockup's « Pas dans le labo »
//! list), never silently substituted. Receipts:
//! `GNOS_UX_MACRO state=run …` and one `GNOS_UX_MACRO_STEP` per action.

use super::*;
use crate::macros::{DefaultRoleKind, MacroDef, MacroStep};
use std::time::{Duration, Instant};

/// V-008: where a macro was dropped (its first window opens there; a
/// workspace step is skipped, the place decides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MacroPlace {
    /// Index in `workspace_manager_targets()` of the place's workspace.
    pub ws: Option<usize>,
}

/// V-008 (ADR-021): the mockup plays a macro's steps 160 ms apart, and
/// back-to-back under reduced motion (`runMacro` in `src/render/main.js`).
pub(crate) fn macro_step_gap(reduced: bool) -> Duration {
    if reduced {
        Duration::ZERO
    } else {
        Duration::from_millis(160)
    }
}

impl SceneHost {
    /// Run the macro `macro_id` of the table. Returns whether the macro
    /// exists and was played. Steps play in order, 160 ms apart (immediate
    /// under reduced motion); a silent step keeps the sequence going. Each
    /// step is logged with its elapsed time from the macro's start, and the
    /// final receipt sums what ran and what was skipped.
    #[cfg(feature = "component-lab")]
    pub(super) fn run_macro(
        &mut self,
        macro_id: &str,
        place: Option<MacroPlace>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(def) = crate::macros::get(macro_id) else {
            println!(
                "GNOS_UX_MACRO state=run id={macro_id} name=\"\" steps=0 ran=0 skipped=0 outcome=absent"
            );
            return false;
        };
        if let Some(place) = place {
            let activated = place.ws.is_some_and(|index| self.rail_workspace(index, cx));
            println!(
                "GNOS_UX_MACRO_PLACE id={macro_id} ws={:?} activated={activated}",
                place.ws
            );
        }
        let gap = macro_step_gap(self.effective_reduced_motion());
        let started = Instant::now();
        let mut ran = 0_usize;
        let mut skipped = 0_usize;
        let Some((first, rest)) = def.actions.split_first() else {
            self.finish_macro(def, ran, skipped, gap, cx);
            return true;
        };
        if self.play_macro_step(def, 0, first, started, place, cx) {
            ran += 1;
        } else {
            skipped += 1;
        }
        if rest.is_empty() {
            self.finish_macro(def, ran, skipped, gap, cx);
            return true;
        }
        if gap.is_zero() {
            for (offset, action) in rest.iter().enumerate() {
                if self.play_macro_step(def, offset + 1, action, started, place, cx) {
                    ran += 1;
                } else {
                    skipped += 1;
                }
            }
            self.finish_macro(def, ran, skipped, gap, cx);
            return true;
        }
        let actions = def.actions;
        let macro_id = def.id;
        cx.spawn(async move |this, cx| {
            let mut ran = ran;
            let mut skipped = skipped;
            for (index, action) in actions.iter().enumerate().skip(1) {
                cx.background_executor().timer(gap).await;
                let Some(played) = this
                    .update(cx, |view, cx| {
                        view.play_macro_step_by_id(macro_id, index, action, started, place, cx)
                    })
                    .ok()
                else {
                    return;
                };
                if played {
                    ran += 1;
                } else {
                    skipped += 1;
                }
            }
            let _ = this.update(cx, |view, cx| {
                if let Some(def) = crate::macros::get(macro_id) {
                    view.finish_macro(def, ran, skipped, gap, cx);
                }
            });
        })
        .detach();
        true
    }

    #[cfg(feature = "component-lab")]
    fn play_macro_step_by_id(
        &mut self,
        macro_id: &str,
        index: usize,
        action: &str,
        started: Instant,
        place: Option<MacroPlace>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(def) = crate::macros::get(macro_id) else {
            return false;
        };
        self.play_macro_step(def, index, action, started, place, cx)
    }

    #[cfg(feature = "component-lab")]
    fn play_macro_step(
        &mut self,
        def: &MacroDef,
        index: usize,
        action: &str,
        started: Instant,
        place: Option<MacroPlace>,
        cx: &mut Context<Self>,
    ) -> bool {
        let result = match crate::macros::parse_step(action) {
            Some(MacroStep::Workspace(_)) if place.is_some() => Ok("place_decides".to_owned()),
            Some(MacroStep::Workspace(number)) => self.macro_workspace(number, cx),
            Some(MacroStep::Launch(role)) => self.macro_launch(role, cx),
            Some(MacroStep::DoNotDisturb) => self.macro_do_not_disturb(true, cx),
            None => Err("not_in_table".to_owned()),
        };
        let elapsed_ms = started.elapsed().as_millis();
        match result {
            Ok(detail) => {
                println!(
                    "GNOS_UX_MACRO_STEP id={} index={index} action={action} outcome=Ok detail={detail} elapsed_ms={elapsed_ms}",
                    def.id
                );
                true
            }
            Err(detail) => {
                println!(
                    "GNOS_UX_MACRO_STEP id={} index={index} action={action} outcome=Skipped detail={detail} elapsed_ms={elapsed_ms}",
                    def.id
                );
                false
            }
        }
    }

    #[cfg(feature = "component-lab")]
    fn finish_macro(
        &self,
        def: &MacroDef,
        ran: usize,
        skipped: usize,
        gap: Duration,
        cx: &mut Context<Self>,
    ) {
        println!(
            "GNOS_UX_MACRO state=run id={} name={:?} steps={} ran={ran} skipped={skipped} gap_ms={}",
            def.id,
            crate::macros::display_name(def),
            def.actions.len(),
            gap.as_millis()
        );
        cx.notify();
    }

    /// A `wm.ws.<n>` step: the observed workspace whose label names `n`.
    fn macro_workspace(&mut self, number: u32, cx: &mut Context<Self>) -> Result<String, String> {
        #[cfg(feature = "r13-production-client")]
        {
            self.refresh_product_runtime();
            let targets = self.product_runtime.workspace_manager_targets().to_vec();
            let Some(target) = targets
                .into_iter()
                .find(|workspace| workspace_number(&workspace.label) == Some(number))
            else {
                return Err(format!("no_workspace_{number}"));
            };
            let label = target.label.clone();
            self.activate_workspace_intent(target, cx);
            Ok(format!("ws={label}"))
        }
        #[cfg(not(feature = "r13-production-client"))]
        {
            let _ = (number, cx);
            Err("no_workspace_authority".to_owned())
        }
    }

    /// A `launch.<role>` step: start the installed application filling that
    /// default-hand role (ADR-015).
    fn macro_launch(
        &mut self,
        role: DefaultRoleKind,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        self.refresh_product_runtime();
        let installed = self.product_runtime.installed_applications();
        let Some(index) = crate::deck::role_entry(&installed, role) else {
            return Err(format!("no_application_for_{role:?}").to_lowercase());
        };
        let selected = installed[index].clone();
        let record =
            crate::product_launch::launch_application(&mut self.product_runtime, &selected);
        self.note_launch(&record, cx);
        let launched = record.terminal.as_ref().is_some_and(|t| t.is_launched());
        println!(
            "GNOS_UX_MACRO_LAUNCH entry={} outcome={} detail={}",
            record.entry.as_str(),
            record.terminal.as_ref().map_or("NONE", |t| t.code()),
            record.detail
        );
        if launched {
            Ok(format!("entry={}", record.entry.as_str()))
        } else {
            Err(format!(
                "launch_{}",
                record.terminal.as_ref().map_or("NONE", |t| t.code())
            ))
        }
    }

    /// A `notifications.dnd` step: ask the notification session for Do Not
    /// Disturb.
    fn macro_do_not_disturb(
        &mut self,
        enable: bool,
        cx: &mut Context<Self>,
    ) -> Result<String, String> {
        let session = crate::product_notification_session::NotificationSession::shared(cx);
        let sent = session
            .read(cx)
            .send(gnos_notifications::Command::SetDoNotDisturb(enable));
        if sent {
            Ok(format!("dnd={enable}"))
        } else {
            Err("dnd_unavailable".to_owned())
        }
    }
}

/// The workspace number a label starts with ("3", "3:web", "3 dev").
fn workspace_number(label: &str) -> Option<u32> {
    let head: String = label.chars().take_while(|c| c.is_ascii_digit()).collect();
    if head.is_empty() {
        None
    } else {
        head.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::workspace_number;

    #[test]
    fn macro_steps_are_160_ms_apart_and_immediate_under_reduced_motion() {
        assert_eq!(
            super::macro_step_gap(false),
            std::time::Duration::from_millis(160)
        );
        assert_eq!(super::macro_step_gap(true), std::time::Duration::ZERO);
    }

    #[test]
    fn workspace_labels_yield_their_number() {
        assert_eq!(workspace_number("3"), Some(3));
        assert_eq!(workspace_number("3:web"), Some(3));
        assert_eq!(workspace_number("12 dev"), Some(12));
        assert_eq!(workspace_number("special:stash"), None);
        assert_eq!(workspace_number(""), None);
    }
}
