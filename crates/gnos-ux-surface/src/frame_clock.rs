//! ADR-028: one FrameClock per output.
//!
//! The clock owns the presentation cadence of a single output: it follows the
//! monitor's native refresh rate (`wl_output.mode`, in mHz) when the policy is
//! `Auto`, or caps it at a configured ceiling (`CapHz`). It never ticks at
//! rest, coalesces dirty requests between two frames, advances motion on the
//! presentation timestamp, and falls back to a timer at the same target
//! cadence when the compositor stops delivering frame callbacks.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// Refresh assumed when the compositor did not report a mode (60 Hz).
pub const DEFAULT_REFRESH_MHZ: u32 = 60_000;

/// The per-output cadence policy, stored as a configuration parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadencePolicy {
    /// Follow the monitor's current mode (e.g. 75 Hz or 165 Hz).
    Auto,
    /// Cap the cadence at this rate; the monitor's mode remains an upper
    /// bound when it is slower than the cap.
    CapHz(u16),
}

impl CadencePolicy {
    /// Parse `auto` or a refresh rate in Hz (1..=1000).
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.eq_ignore_ascii_case("auto") {
            return Some(Self::Auto);
        }
        let hz = text.strip_suffix("hz").unwrap_or(text).trim();
        let hz = hz.parse::<u16>().ok()?;
        (1..=1000).contains(&hz).then_some(Self::CapHz(hz))
    }

    /// The configuration text for this policy.
    pub fn label(self) -> String {
        match self {
            Self::Auto => "auto".to_owned(),
            Self::CapHz(hz) => hz.to_string(),
        }
    }

    /// The target refresh of this policy on an output reporting `native_mhz`.
    pub fn target_mhz(self, native_mhz: Option<u32>) -> u32 {
        let native = native_mhz
            .filter(|mhz| *mhz > 0)
            .map(|mhz| mhz.clamp(1_000, 1_000_000));
        match self {
            Self::Auto => native.unwrap_or(DEFAULT_REFRESH_MHZ),
            Self::CapHz(hz) => {
                let cap = u32::from(hz) * 1_000;
                native.map_or(cap, |native| cap.min(native)).max(1_000)
            }
        }
    }
}

/// The cadence configuration: a default and per-output entries keyed by the
/// output name (`DP-1`, `HDMI-A-1`, …). Text form, one `key = value` per line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CadenceConfig {
    entries: BTreeMap<String, CadencePolicy>,
}

impl CadenceConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn policy_for(&self, output: &str) -> CadencePolicy {
        self.entries
            .get(output)
            .copied()
            .or_else(|| self.entries.get("default").copied())
            .unwrap_or(CadencePolicy::Auto)
    }

    pub fn set(&mut self, output: &str, policy: CadencePolicy) {
        let output = output.trim();
        if output.is_empty() {
            return;
        }
        self.entries.insert(output.to_owned(), policy);
    }

    pub fn entries(&self) -> &BTreeMap<String, CadencePolicy> {
        &self.entries
    }

    pub fn parse(text: &str) -> Self {
        let mut config = Self::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if let Some(policy) = CadencePolicy::parse(value) {
                config.set(key, policy);
            }
        }
        config
    }

    pub fn format(&self) -> String {
        let mut out = String::from(
            "# Gnosix cadence per output (ADR-028): `auto` follows the monitor mode,\n\
             # a number caps the refresh in Hz (e.g. 60, 75, 120, 165).\n",
        );
        for (output, policy) in &self.entries {
            out.push_str(&format!("{output} = {}\n", policy.label()));
        }
        out
    }
}

/// The path of the cadence configuration:
/// `$XDG_CONFIG_HOME/gnosix/cadence.conf` (fallback `~/.config`).
pub fn cadence_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("gnosix").join("cadence.conf"))
}

pub fn load_cadence_config() -> CadenceConfig {
    cadence_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| CadenceConfig::parse(&text))
        .unwrap_or_default()
}

pub fn save_cadence_config(config: &CadenceConfig) {
    let Some(path) = cadence_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, config.format());
}

/// What the clock asks the caller to do after an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameRequest {
    /// Nothing to schedule (the clock is at rest).
    Idle,
    /// Render a frame now.
    RenderNow,
    /// A frame is already pending; wait until this instant.
    WaitUntil(Instant),
}

/// What the clock decided when a frame or timer woke it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameStep {
    /// The clock is at rest.
    Idle,
    /// Advance motion now; the next frame is due at `next_deadline`.
    Advance { next_deadline: Instant },
    /// Too early for the capped cadence; wake again after `wait`.
    TooEarly { wait: Duration },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameClockStats {
    /// Frames advanced on a presentation callback.
    pub presented_frames: u64,
    /// Dirty requests merged into an already pending frame.
    pub coalesced_requests: u64,
    /// Frames advanced by the timer fallback (no presentation arrived).
    pub timer_frames: u64,
    /// Cap deferrals (a callback arrived before the target deadline).
    pub deferred_frames: u64,
}

/// The one frame clock of an output.
#[derive(Clone, Debug)]
pub struct FrameClock {
    policy: CadencePolicy,
    native_mhz: Option<u32>,
    target_mhz: u32,
    /// Whether a motion episode armed the clock. Idle = zero schedule.
    running: bool,
    last_frame: Option<Instant>,
    next_deadline: Option<Instant>,
    /// A frame has been requested and not presented yet.
    pending: bool,
    stats: FrameClockStats,
}

impl Default for FrameClock {
    fn default() -> Self {
        Self::new(CadencePolicy::Auto, None)
    }
}

impl FrameClock {
    pub fn new(policy: CadencePolicy, native_mhz: Option<u32>) -> Self {
        let target_mhz = policy.target_mhz(native_mhz);
        Self {
            policy,
            native_mhz,
            target_mhz,
            running: false,
            last_frame: None,
            next_deadline: None,
            pending: false,
            stats: FrameClockStats::default(),
        }
    }

    pub fn policy(&self) -> CadencePolicy {
        self.policy
    }

    pub fn native_mhz(&self) -> Option<u32> {
        self.native_mhz
    }

    pub fn target_mhz(&self) -> u32 {
        self.target_mhz
    }

    pub fn target_hz(&self) -> f32 {
        self.target_mhz as f32 / 1_000.0
    }

    pub fn target_interval(&self) -> Duration {
        // `target_mhz` is in millihertz: 1e12 / mHz = nanoseconds per frame.
        Duration::from_nanos(1_000_000_000_000u64 / u64::from(self.target_mhz.max(1)))
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn stats(&self) -> FrameClockStats {
        self.stats
    }

    /// Apply a new policy and/or output mode. While running and not waiting
    /// for a pending frame, the next deadline follows the new interval.
    pub fn configure(&mut self, policy: CadencePolicy, native_mhz: Option<u32>) {
        let target_mhz = policy.target_mhz(native_mhz);
        let changed = policy != self.policy || native_mhz != self.native_mhz;
        self.policy = policy;
        self.native_mhz = native_mhz;
        self.target_mhz = target_mhz;
        if changed && self.running && !self.pending {
            self.next_deadline = Some(
                self.last_frame
                    .map_or_else(Instant::now, |t| t + self.target_interval()),
            );
        }
    }

    /// Motion intent appeared. Arms the clock and asks for its first frame;
    /// calling it twice coalesces.
    pub fn begin(&mut self, now: Instant) -> FrameRequest {
        if self.running {
            self.stats.coalesced_requests += 1;
            return self
                .next_deadline
                .map_or(FrameRequest::RenderNow, FrameRequest::WaitUntil);
        }
        self.running = true;
        self.last_frame = None;
        self.pending = true;
        self.next_deadline = Some(now + self.target_interval());
        FrameRequest::RenderNow
    }

    /// A surface became dirty while motion is running. Requests arriving
    /// between two frames merge into the pending one.
    pub fn dirty(&mut self, now: Instant) -> FrameRequest {
        if !self.running {
            return FrameRequest::Idle;
        }
        if self.pending {
            self.stats.coalesced_requests += 1;
            return self
                .next_deadline
                .map_or(FrameRequest::RenderNow, FrameRequest::WaitUntil);
        }
        match self.next_deadline {
            Some(deadline) if now >= deadline => {
                self.pending = true;
                self.next_deadline = Some(now + self.target_interval());
                FrameRequest::RenderNow
            }
            Some(deadline) => {
                self.stats.coalesced_requests += 1;
                FrameRequest::WaitUntil(deadline)
            }
            None => FrameRequest::Idle,
        }
    }

    /// A presented frame arrived (Wayland frame callback / presentation
    /// timestamp). Advances if the target cadence allows it, otherwise asks
    /// to wait until the deadline (cap).
    pub fn on_frame(&mut self, now: Instant) -> FrameStep {
        if !self.running {
            return FrameStep::Idle;
        }
        if !self.pending
            && let Some(deadline) = self.next_deadline
            && now < deadline
        {
            self.stats.deferred_frames += 1;
            return FrameStep::TooEarly {
                wait: deadline.saturating_duration_since(now),
            };
        }
        self.pending = false;
        self.last_frame = Some(now);
        let next_deadline = now + self.target_interval();
        self.next_deadline = Some(next_deadline);
        self.stats.presented_frames += 1;
        FrameStep::Advance { next_deadline }
    }

    /// The timer fallback fired (no presentation callback arrived in time).
    /// Behaves as a frame at the same target cadence.
    pub fn on_timer(&mut self, now: Instant) -> FrameStep {
        if !self.running {
            return FrameStep::Idle;
        }
        if !self.pending
            && let Some(deadline) = self.next_deadline
            && now < deadline
        {
            return FrameStep::TooEarly {
                wait: deadline.saturating_duration_since(now),
            };
        }
        self.pending = false;
        self.last_frame = Some(now);
        let next_deadline = now + self.target_interval();
        self.next_deadline = Some(next_deadline);
        self.stats.timer_frames += 1;
        FrameStep::Advance { next_deadline }
    }

    /// Whether presentation feedback stopped arriving for `factor` target
    /// intervals (the timer fallback should take over).
    pub fn stale(&self, now: Instant, factor: u32) -> bool {
        let Some(last) = self.last_frame else {
            return false;
        };
        now.saturating_duration_since(last) > self.target_interval().saturating_mul(factor.max(1))
    }

    /// The next deadline while running, `None` at rest.
    pub fn next_deadline(&self) -> Option<Instant> {
        if self.running {
            self.next_deadline
        } else {
            None
        }
    }

    /// Motion settled: park the clock. Nothing remains scheduled.
    pub fn stop(&mut self) -> FrameClockStats {
        self.running = false;
        self.last_frame = None;
        self.next_deadline = None;
        self.pending = false;
        self.stats
    }
}

/// The fallback timer clock: sleeps the target interval and fires
/// `on_timer`; used behind the same interface only when presentation
/// feedback is missing.
pub struct TimerClock {
    interval: Duration,
}

impl TimerClock {
    pub fn new(interval: Duration) -> Self {
        Self {
            interval: interval.max(Duration::from_millis(1)),
        }
    }

    pub fn interval(&self) -> Duration {
        self.interval
    }

    pub fn tick<F: FnOnce(Instant) -> FrameStep>(&self, now: Instant, wake: F) -> FrameStep {
        wake(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct At(Instant);
    impl At {
        fn new() -> Self {
            Self(Instant::now())
        }
        fn ms(&self, ms: u64) -> Instant {
            self.0 + Duration::from_millis(ms)
        }
    }

    #[test]
    fn auto_follows_the_monitor_mode_75_and_165_hz() {
        assert_eq!(CadencePolicy::Auto.target_mhz(Some(75_000)), 75_000);
        assert_eq!(CadencePolicy::Auto.target_mhz(Some(165_000)), 165_000);
        let clock75 = FrameClock::new(CadencePolicy::Auto, Some(75_000));
        let clock165 = FrameClock::new(CadencePolicy::Auto, Some(165_000));
        assert_eq!(clock75.target_mhz(), 75_000);
        assert_eq!(clock165.target_mhz(), 165_000);
        assert_eq!(
            clock75.target_interval(),
            Duration::from_nanos(1_000_000_000_000 / 75_000)
        );
        assert_eq!(
            clock165.target_interval(),
            Duration::from_nanos(1_000_000_000_000 / 165_000)
        );
    }

    #[test]
    fn a_cap_lowers_the_target_and_never_raises_it_above_the_monitor() {
        assert_eq!(CadencePolicy::CapHz(60).target_mhz(Some(165_000)), 60_000);
        assert_eq!(CadencePolicy::CapHz(60).target_mhz(Some(75_000)), 60_000);
        assert_eq!(CadencePolicy::CapHz(240).target_mhz(Some(165_000)), 165_000);
        assert_eq!(CadencePolicy::CapHz(75).target_mhz(Some(75_000)), 75_000);
        // Unknown mode: the cap is the target, the 60 Hz default bounds Auto.
        assert_eq!(CadencePolicy::Auto.target_mhz(None), DEFAULT_REFRESH_MHZ);
        assert_eq!(CadencePolicy::CapHz(120).target_mhz(None), 120_000);
    }

    #[test]
    fn policy_parsing_round_trips_and_config_is_per_output() {
        assert_eq!(CadencePolicy::parse("auto"), Some(CadencePolicy::Auto));
        assert_eq!(
            CadencePolicy::parse(" 165 "),
            Some(CadencePolicy::CapHz(165))
        );
        assert_eq!(CadencePolicy::parse("60hz"), Some(CadencePolicy::CapHz(60)));
        assert_eq!(CadencePolicy::parse("0"), None);
        assert_eq!(CadencePolicy::parse("fast"), None);
        assert_eq!(CadencePolicy::CapHz(60).label(), "60");
        assert_eq!(CadencePolicy::Auto.label(), "auto");

        let mut config = CadenceConfig::new();
        config.set("DP-1", CadencePolicy::Auto);
        config.set("DP-2", CadencePolicy::CapHz(60));
        let text = config.format();
        let parsed = CadenceConfig::parse(&text);
        assert_eq!(parsed.policy_for("DP-1"), CadencePolicy::Auto);
        assert_eq!(parsed.policy_for("DP-2"), CadencePolicy::CapHz(60));
        assert_eq!(parsed.policy_for("HDMI-A-1"), CadencePolicy::Auto);
        let mut with_default = CadenceConfig::parse("default = 120\nDP-2 = 60\n");
        assert_eq!(with_default.policy_for("DP-2"), CadencePolicy::CapHz(60));
        assert_eq!(
            with_default.policy_for("HDMI-A-1"),
            CadencePolicy::CapHz(120)
        );
        with_default.set("default", CadencePolicy::Auto);
        assert_eq!(with_default.policy_for("HDMI-A-1"), CadencePolicy::Auto);
    }

    #[test]
    fn an_idle_clock_schedules_nothing_and_never_ticks() {
        let clock = FrameClock::new(CadencePolicy::Auto, Some(165_000));
        assert!(!clock.is_running());
        assert_eq!(clock.next_deadline(), None);
        assert_eq!(clock.stats().presented_frames, 0);
        let mut clock = clock;
        let now = At::new().ms(0);
        assert_eq!(clock.dirty(now), FrameRequest::Idle);
        assert_eq!(clock.on_frame(now), FrameStep::Idle);
        assert_eq!(clock.on_timer(now), FrameStep::Idle);
        assert_eq!(clock.next_deadline(), None);
        assert_eq!(clock.stats(), FrameClockStats::default());
    }

    #[test]
    fn dirty_requests_between_two_frames_coalesce_into_one_pending_frame() {
        let mut clock = FrameClock::new(CadencePolicy::Auto, Some(165_000));
        let base = At::new();
        let t0 = base.ms(0);
        assert_eq!(clock.begin(t0), FrameRequest::RenderNow);
        // While the first frame is pending, further requests wait.
        assert!(matches!(clock.dirty(t0), FrameRequest::WaitUntil(_)));
        assert!(matches!(clock.dirty(t0), FrameRequest::WaitUntil(_)));
        assert_eq!(clock.stats().coalesced_requests, 2);
        // The presented frame advances the clock and opens the next interval.
        let t1 = t0 + Duration::from_micros(6_060);
        assert!(matches!(clock.on_frame(t1), FrameStep::Advance { .. }));
        assert_eq!(clock.stats().presented_frames, 1);
        // Requests before the next deadline still coalesce.
        let t2 = t1 + Duration::from_micros(1_000);
        assert!(matches!(clock.dirty(t2), FrameRequest::WaitUntil(_)));
        // At/after the deadline a new frame is requested.
        let t3 = t1 + clock.target_interval();
        assert_eq!(clock.dirty(t3), FrameRequest::RenderNow);
    }

    #[test]
    fn frame_callbacks_pace_the_clock_and_a_cap_defers_early_callbacks() {
        let mut clock = FrameClock::new(CadencePolicy::CapHz(60), Some(165_000));
        let base = At::new();
        let t0 = base.ms(0);
        assert_eq!(clock.begin(t0), FrameRequest::RenderNow);
        // First frame arrives immediately.
        assert!(matches!(clock.on_frame(t0), FrameStep::Advance { .. }));
        // A second callback 6 ms later (165 Hz) is too early for the 60 Hz cap.
        let early = t0 + Duration::from_millis(6);
        match clock.on_frame(early) {
            FrameStep::TooEarly { wait } => {
                assert!(wait > Duration::from_millis(10) && wait <= Duration::from_millis(11));
            }
            other => panic!("expected TooEarly, got {other:?}"),
        }
        assert_eq!(clock.stats().deferred_frames, 1);
        assert_eq!(clock.stats().presented_frames, 1);
        // The timer clock wakes at the deadline and advances at the capped cadence.
        let due = t0 + clock.target_interval();
        assert!(matches!(clock.on_timer(due), FrameStep::Advance { .. }));
        assert_eq!(clock.stats().timer_frames, 1);
        assert!(matches!(
            clock.on_timer(due + clock.target_interval()),
            FrameStep::Advance { .. }
        ));
    }

    #[test]
    fn explicit_presentation_timestamp_anchors_the_next_deadline() {
        let mut clock = FrameClock::new(CadencePolicy::Auto, Some(75_000));
        let base = At::new();
        clock.begin(base.ms(0));
        // A wp_presentation_feedback timestamp later than arrival of begin:
        // the next interval is anchored on the presented time, not on the
        // callback's wall arrival.
        let presented = base.ms(50);
        let step = clock.on_frame(presented);
        assert_eq!(
            step,
            FrameStep::Advance {
                next_deadline: presented + clock.target_interval()
            }
        );
        assert_eq!(
            clock.next_deadline(),
            Some(presented + clock.target_interval())
        );
        assert_eq!(clock.stats().presented_frames, 1);
    }

    #[test]
    fn stopping_the_clock_parks_it_and_clears_the_schedule() {
        let mut clock = FrameClock::new(CadencePolicy::Auto, Some(75_000));
        let base = At::new();
        let t0 = base.ms(0);
        clock.begin(t0);
        clock.on_frame(t0);
        assert!(clock.next_deadline().is_some());
        let stats = clock.stop();
        assert!(!clock.is_running());
        assert_eq!(clock.next_deadline(), None);
        assert_eq!(stats.presented_frames, 1);
        // After stopping, nothing wakes the clock.
        assert_eq!(
            clock.dirty(t0 + clock.target_interval()),
            FrameRequest::Idle
        );
        assert_eq!(
            clock.on_frame(t0 + clock.target_interval()),
            FrameStep::Idle
        );
    }

    #[test]
    fn stale_detection_requests_the_timer_fallback_when_feedback_is_missing() {
        let mut clock = FrameClock::new(CadencePolicy::Auto, Some(75_000));
        let base = At::new();
        let t0 = base.ms(0);
        clock.begin(t0);
        assert!(!clock.stale(t0, 3), "no presented frame yet");
        clock.on_frame(t0);
        assert!(!clock.stale(base.ms(20), 3));
        assert!(clock.stale(base.ms(41), 3));
        let timer = TimerClock::new(clock.target_interval());
        assert_eq!(
            timer.interval(),
            Duration::from_nanos(1_000_000_000_000 / 75_000)
        );
        assert!(matches!(
            timer.tick(base.ms(50), |n| clock.on_timer(n)),
            FrameStep::Advance { .. }
        ));
    }

    #[test]
    fn reconfiguring_the_policy_retargets_the_next_deadline_while_running() {
        let mut clock = FrameClock::new(CadencePolicy::Auto, Some(165_000));
        let base = At::new();
        let t0 = base.ms(0);
        clock.begin(t0);
        clock.on_frame(t0);
        clock.configure(CadencePolicy::CapHz(60), Some(165_000));
        assert_eq!(clock.target_mhz(), 60_000);
        assert_eq!(
            clock.next_deadline(),
            Some(t0 + Duration::from_nanos(1_000_000_000_000 / 60_000))
        );
        clock.configure(CadencePolicy::Auto, Some(75_000));
        assert_eq!(clock.target_mhz(), 75_000);
        assert_eq!(clock.native_mhz(), Some(75_000));
    }
}
