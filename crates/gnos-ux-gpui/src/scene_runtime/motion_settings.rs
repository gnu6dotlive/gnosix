//! ADR-003 (Settings): reduced motion on the Appearance page.
//!
//! The profile authority owns the durable preference; the scene reads it
//! through the fixed client and sends one bounded write, then shows what the
//! fresh read kept. No retry, no local fallback.

use super::*;
use crate::settings_motion::{MotionFacts, status_text};
use gnos_ux_profile_client::{
    ProfileClient, ReducedMotionPreference, ReducedMotionProfileSnapshot,
    SetReducedMotionPreference,
};

/// How long a read of the profile's preference stands before the page reads
/// it again.
const READ_AGAIN_AFTER: Duration = Duration::from_secs(10);

/// The durable reduced-motion preference as Settings last read it.
#[derive(Default)]
pub(super) struct MotionState {
    pub(super) snapshot: Option<ReducedMotionProfileSnapshot>,
    pub(super) read_at: Option<Instant>,
    pub(super) busy: bool,
    pub(super) status: Option<String>,
}

impl SceneHost {
    /// ADR-003: the reduced-motion preference for the Appearance page.
    pub(super) fn settings_motion_facts(&self) -> MotionFacts {
        let state = &self.utilities_state.motion;
        MotionFacts {
            writable: true,
            busy: state.busy,
            current: state.snapshot.as_ref().map(|snapshot| {
                snapshot
                    .reduced_motion
                    .unwrap_or(ReducedMotionPreference::FollowSystem)
            }),
            status: state.status.clone(),
        }
    }

    /// Read the profile's reduced-motion preference, off the UI thread, at
    /// most every 10 s. The effective motion follows the authority's answer.
    pub(super) fn settings_read_reduced_motion(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.utilities_state.motion;
        if state.busy
            || state
                .read_at
                .is_some_and(|t| t.elapsed() < READ_AGAIN_AFTER)
        {
            return;
        }
        state.busy = true;
        state.read_at = Some(Instant::now());
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async {
                    ProfileClient::session().and_then(|client| client.read_reduced_motion())
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let state = &mut view.utilities_state.motion;
                println!(
                    "GNOS_UX_SETTINGS_LIVE reduced_motion_read outcome={}",
                    match &result {
                        Ok(_) => "current".to_owned(),
                        Err(error) => format!("unavailable reason={error:?}"),
                    }
                );
                let applied = result.as_ref().ok().map(|snapshot| snapshot.reduced_motion);
                state.snapshot = result.ok();
                if let Some(durable) = applied {
                    view.apply_durable_reduced_motion(durable, cx);
                }
                view.utilities_state.motion.busy = false;
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// ADR-003: one click on the Appearance page's Reduced motion line. With
    /// the profile holding `Reduce` it clears the override (the system
    /// decides again); otherwise it keeps `Reduce`.
    pub(super) fn settings_motion_control(
        &mut self,
        control: crate::settings_pages::LiveControl,
        cx: &mut Context<Self>,
    ) {
        let want_reduce = match control {
            crate::settings_pages::LiveControl::ReducedMotion => None,
            crate::settings_pages::LiveControl::ReducedMotionSet(reduce) => Some(reduce),
            _ => return,
        };
        let state = &mut self.utilities_state.motion;
        if state.busy {
            return;
        }
        let Some(snapshot) = &state.snapshot else {
            state.status = Some(gnos_i18n::t("The profile authority is not available.").into());
            self.refresh_settings_lines(cx);
            cx.notify();
            return;
        };
        let next = match (want_reduce, snapshot.reduced_motion) {
            (Some(false), _) => None,
            (Some(true), _) => Some(ReducedMotionPreference::Reduce),
            (None, Some(ReducedMotionPreference::Reduce)) => None,
            (None, _) => Some(ReducedMotionPreference::Reduce),
        };
        let request = SetReducedMotionPreference {
            request_id: *uuid::Uuid::new_v4().as_bytes(),
            epoch: snapshot.epoch,
            profile_id: snapshot.profile_id,
            expected: snapshot.version.clone(),
            reduced_motion: next,
        };
        state.busy = true;
        state.status = None;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    ProfileClient::session().map(|client| client.set_reduced_motion_once(&request))
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let state = &mut view.utilities_state.motion;
                match result {
                    Ok(result) => {
                        println!(
                            "GNOS_UX_SETTINGS_LIVE reduced_motion_write state={:?}",
                            result.state
                        );
                        state.status = Some(status_text(&result));
                        state.snapshot = result.projection;
                        if let Some(snapshot) = &state.snapshot {
                            let durable = snapshot.reduced_motion;
                            view.apply_durable_reduced_motion(durable, cx);
                        }
                    }
                    Err(error) => {
                        println!(
                            "GNOS_UX_SETTINGS_LIVE reduced_motion_write unavailable reason={error:?}"
                        );
                        state.status = Some(
                            gnos_i18n::t("The profile authority is not available.").into(),
                        );
                        state.snapshot = None;
                    }
                }
                view.utilities_state.motion.busy = false;
                view.utilities_state.motion.read_at = Some(Instant::now());
                view.refresh_settings_lines(cx);
                cx.notify();
            });
        })
        .detach();
    }
}
