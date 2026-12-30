//! Agnosix M4/Q11: capture and screen sharing surface (pure state machine).
//!
//! One surface chooses what to capture (a dragged zone, a window or an
//! output) and what to share (output, window, zone), optionally recording
//! the session. Sharing asks the xdg portal for consent first; allowing
//! starts the share indicator (with a recording clock), denying closes and
//! reports refusal; stopping clears the indicator. A zone drag only counts
//! when the rectangle is at least 8 × 8 px.

use std::time::Instant;

pub const MIN_ZONE: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureSource {
    Zone,
    Window,
    Output,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareSource {
    Output,
    Window,
    Zone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureStage {
    Closed,
    Choose,
    ZoneSelect,
    Portal,
    Sharing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaptureRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl CaptureRect {
    pub fn from_corners(a: (f32, f32), b: (f32, f32)) -> Self {
        let x = a.0.min(b.0);
        let y = a.1.min(b.1);
        Self {
            x,
            y,
            w: (a.0 - b.0).abs(),
            h: (a.1 - b.1).abs(),
        }
    }

    pub fn valid(self) -> bool {
        self.w >= MIN_ZONE && self.h >= MIN_ZONE
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureReceipt {
    /// Captured a window or the output (zone capture produces `ZoneTaken`).
    Captured {
        source: CaptureSource,
        window: Option<String>,
    },
    /// A zone rectangle was drawn and accepted.
    ZoneTaken { rect: (i32, i32, i32, i32) },
    /// The zone drag was too small or cancelled.
    ZoneCancelled,
    /// The portal refused sharing.
    ShareDenied,
    /// Sharing started (after the portal's consent).
    SharingStarted { what: String, video: bool },
    /// Sharing stopped.
    ShareStopped { what: String },
}

#[derive(Clone, Debug)]
pub struct CaptureShare {
    stage: CaptureStage,
    source: CaptureSource,
    share: ShareSource,
    video: bool,
    window: Option<String>,
    zone: Option<CaptureRect>,
    share_what: String,
    share_video: bool,
    share_since: Option<Instant>,
}

impl Default for CaptureShare {
    fn default() -> Self {
        Self {
            stage: CaptureStage::Closed,
            source: CaptureSource::Zone,
            share: ShareSource::Output,
            video: false,
            window: None,
            zone: None,
            share_what: String::new(),
            share_video: false,
            share_since: None,
        }
    }
}

impl CaptureShare {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stage(&self) -> CaptureStage {
        self.stage
    }

    pub fn is_open(&self) -> bool {
        self.stage != CaptureStage::Closed
    }

    pub fn source(&self) -> CaptureSource {
        self.source
    }

    pub fn share_source(&self) -> ShareSource {
        self.share
    }

    pub fn video(&self) -> bool {
        self.video
    }

    pub fn target_window(&self) -> Option<&str> {
        self.window.as_deref()
    }

    pub fn zone(&self) -> Option<CaptureRect> {
        self.zone
    }

    pub fn share_what(&self) -> &str {
        &self.share_what
    }

    pub fn sharing_video(&self) -> bool {
        self.share_video
    }

    pub fn open(&mut self) {
        self.stage = CaptureStage::Choose;
        self.source = CaptureSource::Zone;
        self.share = ShareSource::Output;
        self.video = false;
        self.window = None;
        self.zone = None;
    }

    pub fn close(&mut self) {
        self.stage = CaptureStage::Closed;
        self.share_since = None;
        self.share_video = false;
    }

    pub fn choose_source(&mut self, source: CaptureSource) {
        if self.stage == CaptureStage::Choose {
            self.source = source;
        }
    }

    pub fn choose_share(&mut self, share: ShareSource) {
        if self.stage == CaptureStage::Choose {
            self.share = share;
        }
    }

    pub fn choose_window(&mut self, window: Option<String>) {
        if self.stage == CaptureStage::Choose {
            self.window = window;
        }
    }

    pub fn toggle_video(&mut self) {
        if self.stage == CaptureStage::Choose {
            self.video = !self.video;
        }
    }

    /// "Capture": a zone source enters zone selection; window/output emits a
    /// capture receipt and closes the chooser.
    pub fn capture(&mut self) -> Option<CaptureReceipt> {
        if self.stage != CaptureStage::Choose {
            return None;
        }
        match self.source {
            CaptureSource::Zone => {
                self.stage = CaptureStage::ZoneSelect;
                None
            }
            source => {
                let window = if source == CaptureSource::Window {
                    self.window.clone()
                } else {
                    None
                };
                self.stage = CaptureStage::Closed;
                Some(CaptureReceipt::Captured { source, window })
            }
        }
    }

    /// Finish the zone drag with corners `a` and `b`. A rectangle under
    /// 8 × 8 px cancels.
    pub fn finish_zone(&mut self, a: (f32, f32), b: (f32, f32)) -> CaptureReceipt {
        if self.stage != CaptureStage::ZoneSelect {
            return CaptureReceipt::ZoneCancelled;
        }
        let rect = CaptureRect::from_corners(a, b);
        self.stage = CaptureStage::Closed;
        if !rect.valid() {
            return CaptureReceipt::ZoneCancelled;
        }
        self.zone = Some(rect);
        CaptureReceipt::ZoneTaken {
            rect: (
                rect.x.round() as i32,
                rect.y.round() as i32,
                rect.w.round() as i32,
                rect.h.round() as i32,
            ),
        }
    }

    pub fn cancel_zone(&mut self) {
        if self.stage == CaptureStage::ZoneSelect {
            self.stage = CaptureStage::Closed;
        }
    }

    /// "Share": open the portal consent stage (from the chooser).
    pub fn request_share(&mut self) -> bool {
        if self.stage == CaptureStage::Choose {
            self.stage = CaptureStage::Portal;
            true
        } else {
            false
        }
    }

    fn share_text(&self, output: &str, focused_window: Option<&str>) -> String {
        match self.share {
            ShareSource::Output => format!("{}{output}", gnos_i18n::t("Output ")),
            ShareSource::Window => match self.window.as_deref().or(focused_window) {
                Some(title) => {
                    format!("{}{}{}", gnos_i18n::t("Window “"), title, gnos_i18n::t("”"))
                }
                None => gnos_i18n::t("No window").to_owned(),
            },
            ShareSource::Zone => gnos_i18n::t("Screen area").to_owned(),
        }
    }

    pub fn preview_share_text(&self, output: &str, focused_window: Option<&str>) -> String {
        self.share_text(output, focused_window)
    }

    /// Portal answer: allow starts sharing (with the chosen video flag and
    /// the current time for the recording clock); deny closes.
    pub fn portal_answer(
        &mut self,
        allow: bool,
        now: Instant,
        output: &str,
        focused_window: Option<&str>,
    ) -> CaptureReceipt {
        if self.stage != CaptureStage::Portal {
            return CaptureReceipt::ShareDenied;
        }
        if !allow {
            self.stage = CaptureStage::Closed;
            return CaptureReceipt::ShareDenied;
        }
        self.share_what = self.share_text(output, focused_window);
        self.share_video = self.video;
        self.share_since = Some(now);
        self.stage = CaptureStage::Sharing;
        CaptureReceipt::SharingStarted {
            what: self.share_what.clone(),
            video: self.share_video,
        }
    }

    /// "Stop": clears the sharing indicator and returns what was shared.
    pub fn stop_sharing(&mut self) -> Option<CaptureReceipt> {
        if self.stage != CaptureStage::Sharing {
            return None;
        }
        let what = std::mem::take(&mut self.share_what);
        self.stage = CaptureStage::Closed;
        self.share_video = false;
        self.share_since = None;
        Some(CaptureReceipt::ShareStopped { what })
    }

    /// Recording clock `mm:ss` while sharing with video; `None` otherwise.
    pub fn recording_clock(&self, now: Instant) -> Option<String> {
        let since = self.share_since?;
        if !self.share_video {
            return None;
        }
        let seconds = now.saturating_duration_since(since).as_secs();
        Some(format!("{:02}:{:02}", seconds / 60, seconds % 60))
    }

    pub fn escape(&mut self) -> bool {
        match self.stage {
            CaptureStage::Closed => false,
            CaptureStage::ZoneSelect => {
                self.stage = CaptureStage::Closed;
                true
            }
            _ => {
                self.close();
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn capture_chooses_zone_window_or_output_and_only_a_zone_drag_captures_a_rect() {
        let mut cap = CaptureShare::new();
        assert!(!cap.is_open());
        cap.open();
        assert_eq!(cap.stage(), CaptureStage::Choose);
        // Zone: starts a selection, a small drag cancels, a valid one is taken.
        assert_eq!(cap.source(), CaptureSource::Zone);
        assert_eq!(cap.capture(), None);
        assert_eq!(cap.stage(), CaptureStage::ZoneSelect);
        assert_eq!(
            cap.finish_zone((10.0, 10.0), (15.0, 40.0)),
            CaptureReceipt::ZoneCancelled
        );
        assert_eq!(cap.stage(), CaptureStage::Closed);
        cap.open();
        cap.capture();
        assert_eq!(
            cap.finish_zone((100.4, 50.6), (40.2, 90.1)),
            CaptureReceipt::ZoneTaken {
                rect: (40, 51, 60, 40)
            }
        );
        assert_eq!(cap.zone().map(|z| z.w.round()), Some(60.0));
        // Window and output emit their capture receipt and close directly.
        cap.open();
        cap.choose_source(CaptureSource::Output);
        assert_eq!(
            cap.capture(),
            Some(CaptureReceipt::Captured {
                source: CaptureSource::Output,
                window: None
            })
        );
        assert_eq!(cap.stage(), CaptureStage::Closed);
        cap.open();
        cap.choose_source(CaptureSource::Window);
        cap.choose_window(Some("Editor".to_owned()));
        assert_eq!(
            cap.capture(),
            Some(CaptureReceipt::Captured {
                source: CaptureSource::Window,
                window: Some("Editor".to_owned())
            })
        );
    }

    #[test]
    fn sharing_waits_for_the_portal_and_then_shows_the_indicator_and_recording_clock() {
        let start = Instant::now();
        let mut cap = CaptureShare::new();
        cap.open();
        cap.choose_share(ShareSource::Output);
        cap.toggle_video();
        assert!(cap.video());
        assert!(cap.request_share());
        assert_eq!(cap.stage(), CaptureStage::Portal);
        // Denying closes without sharing.
        let mut denied = cap.clone();
        assert_eq!(
            denied.portal_answer(false, start, "DP-1", None),
            CaptureReceipt::ShareDenied
        );
        assert_eq!(denied.stage(), CaptureStage::Closed);
        // Allowing starts sharing; the recording clock counts up.
        let receipt = cap.portal_answer(true, start, "DP-1", None);
        assert_eq!(
            receipt,
            CaptureReceipt::SharingStarted {
                what: "Output DP-1".to_owned(),
                video: true
            }
        );
        assert_eq!(cap.stage(), CaptureStage::Sharing);
        assert_eq!(
            cap.recording_clock(start + Duration::from_secs(65))
                .as_deref(),
            Some("01:05")
        );
        assert_eq!(
            cap.stop_sharing(),
            Some(CaptureReceipt::ShareStopped {
                what: "Output DP-1".to_owned()
            })
        );
        assert_eq!(cap.stage(), CaptureStage::Closed);
        assert_eq!(cap.recording_clock(start), None);
        // Window share uses the focused window when no target was chosen.
        let mut cap = CaptureShare::new();
        cap.open();
        cap.choose_share(ShareSource::Window);
        cap.request_share();
        assert_eq!(
            cap.preview_share_text("DP-1", Some("Terminal")),
            "Window “Terminal”"
        );
        assert_eq!(
            cap.portal_answer(true, start, "DP-1", Some("Terminal")),
            CaptureReceipt::SharingStarted {
                what: "Window “Terminal”".to_owned(),
                video: false
            }
        );
        assert_eq!(cap.recording_clock(start + Duration::from_secs(5)), None);
    }

    #[test]
    fn escape_closes_every_stage_and_zone_drag_uses_both_corners() {
        let mut cap = CaptureShare::new();
        assert!(!cap.escape());
        cap.open();
        cap.capture();
        assert_eq!(cap.stage(), CaptureStage::ZoneSelect);
        assert!(cap.escape());
        assert_eq!(cap.stage(), CaptureStage::Closed);
        let rect = CaptureRect::from_corners((80.0, 90.0), (20.0, 30.0));
        assert_eq!((rect.x, rect.y, rect.w, rect.h), (20.0, 30.0, 60.0, 60.0));
        assert!(!CaptureRect::from_corners((0.0, 0.0), (7.9, 20.0)).valid());
    }
}
