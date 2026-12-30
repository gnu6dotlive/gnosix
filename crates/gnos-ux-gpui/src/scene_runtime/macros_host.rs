//! V-008: running a macro of the authority table (Jokers).
//!
//! A macro plays its steps in order; a step without its authority or its
//! application is skipped and counted (the mockup's « Pas dans le labo »
//! list), never silently substituted. Receipts:
//! `GNOS_UX_MACRO state=run …` and one `GNOS_UX_MACRO_STEP` per action.

use super::*;
use crate::macros::{DefaultRoleKind, MacroStep};

impl SceneHost {
    /// Run the macro `macro_id` of the table. Returns whether the macro
    /// exists and was played.
    #[cfg(feature = "component-lab")]
    pub(super) fn run_macro(
        &mut self,
        macro_id: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(def) = crate::macros::get(macro_id) else {
            println!(
                "GNOS_UX_MACRO state=run id={macro_id} name=\"\" steps=0 ran=0 skipped=0 outcome=absent"
            );
            return false;
        };
        let mut ran = 0_usize;
        let mut skipped = 0_usize;
        for (index, action) in def.actions.iter().enumerate() {
            let result = match crate::macros::parse_step(action) {
                Some(MacroStep::Workspace(number)) => self.macro_workspace(number, cx),
                Some(MacroStep::Launch(role)) => self.macro_launch(role, cx),
                Some(MacroStep::DoNotDisturb) => self.macro_do_not_disturb(true, cx),
                None => Err("not_in_table".to_owned()),
            };
            match result {
                Ok(detail) => {
                    ran += 1;
                    println!(
                        "GNOS_UX_MACRO_STEP id={macro_id} index={index} action={action} outcome=Ok detail={detail}"
                    );
                }
                Err(detail) => {
                    skipped += 1;
                    println!(
                        "GNOS_UX_MACRO_STEP id={macro_id} index={index} action={action} outcome=Skipped detail={detail}"
                    );
                }
            }
        }
        println!(
            "GNOS_UX_MACRO state=run id={macro_id} name={:?} steps={} ran={ran} skipped={skipped}",
            crate::macros::display_name(def),
            def.actions.len()
        );
        cx.notify();
        true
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
    fn workspace_labels_yield_their_number() {
        assert_eq!(workspace_number("3"), Some(3));
        assert_eq!(workspace_number("3:web"), Some(3));
        assert_eq!(workspace_number("12 dev"), Some(12));
        assert_eq!(workspace_number("special:stash"), None);
        assert_eq!(workspace_number(""), None);
    }
}
