//! The scene's motion: the shared motion driver, the system's colour
//! scheme and motion preference, and each motion step.

use super::*;

#[derive(Default)]
pub(super) struct ProductMotionDriver {
    pub(super) active: bool,
    pub(super) first_frame_pending: bool,
}

impl ProductMotionDriver {
    pub(super) fn arm(&mut self, reduced_motion: bool) -> bool {
        if self.active || reduced_motion {
            return false;
        }
        self.active = true;
        self.first_frame_pending = true;
        true
    }

    pub(super) fn stop(&mut self) {
        self.active = false;
        self.first_frame_pending = false;
    }

    pub(super) fn tick(&mut self, needs_frame: bool) -> bool {
        if !self.active {
            return false;
        }
        if self.first_frame_pending {
            self.first_frame_pending = false;
            return true;
        }
        if needs_frame {
            return true;
        }
        self.active = false;
        false
    }
}

impl SceneHost {
    /// ADR-001: the shell's material spring as configured on the Advanced
    /// page; the native critical default in builds without the surfaces.
    pub(super) fn material_spring_config(&self) -> in_gnu6_core::SpringConfig {
        #[cfg(feature = "component-lab")]
        {
            crate::surface_prefs::current()
                .material_spring
                .spring_config()
        }
        #[cfg(not(feature = "component-lab"))]
        {
            crate::product_shared_envelope::DEFAULT_MATERIAL_SPRING
        }
    }

    pub(super) fn refresh_effective_product_preferences(&mut self) -> bool {
        let effective = resolve_without_profile_authority(
            ProductPreferenceDefaults::default(),
            self.system_product_preferences,
        );
        #[cfg(feature = "r12-production-client")]
        let effective = {
            let mut effective = effective;
            let durable = match self.motion_preference.durable() {
                MotionPreference::Reduce => {
                    Some(in_gnu_os_desktop_profiles::ReducedMotionPreference::Reduce)
                }
                MotionPreference::NoPreference => None,
            };
            crate::product_preferences::apply_reduced_motion_projection(&mut effective, durable);
            crate::product_preferences::preserve_durable_bar_projection(
                effective,
                self.product_runtime.preferences(),
            )
        };
        self.product_runtime.set_preferences(effective)
    }

    pub(super) fn set_system_color_scheme(
        &mut self,
        scheme: Option<ProductColorScheme>,
        cx: &mut Context<Self>,
    ) {
        self.system_product_preferences.color_scheme = scheme;
        let changed = self.refresh_effective_product_preferences();
        let effective = self.product_runtime.preferences();
        println!(
            "GNOS_UX_EFFECTIVE_PREFERENCES output={} field=color_scheme value={:?} source={:?} projection_state={:?}",
            self.runtime_output
                .as_ref()
                .map_or("UNKNOWN", RuntimeId::as_str),
            effective.color_scheme,
            effective.color_scheme_source,
            effective.projection_state,
        );
        if changed {
            cx.notify();
        }
    }

    pub(super) fn set_system_motion_preference(
        &mut self,
        preference: MotionPreference,
        cx: &mut Context<Self>,
    ) {
        let motion_changed = self.motion_preference.update_system(preference);
        self.system_product_preferences.reduced_motion = preference.as_system_observation();
        let preferences_changed = self.refresh_effective_product_preferences();
        let effective = self.effective_reduced_motion();
        println!(
            "GNOS_UX_MOTION_PREFERENCE output={} source=portal value={} effective={} cli_override={}",
            self.runtime_output
                .as_ref()
                .map_or("UNKNOWN", RuntimeId::as_str),
            preference.as_str(),
            if effective { "reduce" } else { "no_preference" },
            self.motion_preference.cli_override_enabled(),
        );
        if motion_changed && effective {
            self.motion_driver.stop();
        }
        let product_preferences = self.product_runtime.preferences();
        println!(
            "GNOS_UX_EFFECTIVE_PREFERENCES output={} field=reduced_motion value={} source={:?} projection_state={:?}",
            self.runtime_output
                .as_ref()
                .map_or("UNKNOWN", RuntimeId::as_str),
            product_preferences.reduced_motion,
            product_preferences.reduced_motion_source,
            product_preferences.projection_state,
        );
        if motion_changed || preferences_changed {
            cx.notify();
        }
    }

    /// ADR-003: the profile's durable reduced-motion choice takes effect at
    /// once, beside the system's portal observation and the command line's
    /// override. `None` clears the durable override.
    #[cfg(feature = "r12-production-client")]
    pub(super) fn apply_durable_reduced_motion(
        &mut self,
        preference: Option<in_gnu_os_desktop_profiles::ReducedMotionPreference>,
        cx: &mut Context<Self>,
    ) {
        let durable = MotionPreference::from_durable(preference);
        let motion_changed = self.motion_preference.update_durable(durable);
        let preferences_changed = self.refresh_effective_product_preferences();
        let effective = self.effective_reduced_motion();
        println!(
            "GNOS_UX_MOTION_PREFERENCE output={} source=profile value={} effective={} cli_override={}",
            self.runtime_output
                .as_ref()
                .map_or("UNKNOWN", RuntimeId::as_str),
            durable.as_str(),
            if effective { "reduce" } else { "no_preference" },
            self.motion_preference.cli_override_enabled(),
        );
        if motion_changed && effective {
            self.motion_driver.stop();
        }
        let product_preferences = self.product_runtime.preferences();
        println!(
            "GNOS_UX_EFFECTIVE_PREFERENCES output={} field=reduced_motion value={} source={:?} projection_state={:?}",
            self.runtime_output
                .as_ref()
                .map_or("UNKNOWN", RuntimeId::as_str),
            product_preferences.reduced_motion,
            product_preferences.reduced_motion_source,
            product_preferences.projection_state,
        );
        if motion_changed || preferences_changed {
            self.start_motion_driver(cx);
            cx.notify();
        }
    }

    /// ADR-028: arm the shared motion driver. There is no timer loop: motion
    /// advances on the output's presented frames (render() chains
    /// `window.on_next_frame` while the driver is active), at the cadence of
    /// the output's FrameClock, and nothing is scheduled at rest.
    pub(super) fn start_motion_driver(&mut self, cx: &mut Context<Self>) {
        if !self.product_mode || self.effective_reduced_motion() {
            return;
        }
        if !self.motion_driver.active {
            // Reload the per-output cadence parameters only when a new motion
            // episode starts: no file read at rest.
            self.cadence_config = gnos_ux_surface::frame_clock::load_cadence_config();
        }
        if !self.motion_driver.arm(self.effective_reduced_motion()) {
            return;
        }
        let first_bar_transition_driver = self.bar_transition_driver_started.is_none()
            && self
                .bar_transition_qualification
                .as_ref()
                .is_some_and(|(plan, started)| started.elapsed() < plan.total_duration());
        if first_bar_transition_driver {
            self.bar_transition_driver_started = Some(Instant::now());
        }
        self.motion_tick_previous = None;
        if let Some(perf) = &self.perf_counters {
            perf.motion_active.store(true, Ordering::Relaxed);
            if let Ok(mut paints) = perf.motion_paints.lock() {
                paints.clear();
            }
            if let Ok(mut work) = perf.motion_tick_work_us.lock() {
                work.clear();
            }
            perf.largest_motion_tick_gap_us.store(0, Ordering::Relaxed);
            if first_bar_transition_driver {
                perf.bar_transition_ticks.store(0, Ordering::Relaxed);
                perf.bar_transition_trace_emitted
                    .store(false, Ordering::Relaxed);
                if let Ok(mut gaps) = perf.bar_transition_gaps_us.lock() {
                    gaps.clear();
                }
            }
        }
        let now = Instant::now();
        self.motion_generation = self.motion_generation.wrapping_add(1);
        let generation = self.motion_generation;
        self.frame_clock_deferred = false;
        self.frame_clock_timer_mode = false;
        self.frame_clock_callback_at = Some(now);
        let _ = self.frame_clock.begin(now);
        self.spawn_motion_watchdog(generation, cx);
        cx.notify();
    }

    /// Read the output's mode and configured policy into its FrameClock and
    /// log the cadence once per (output, mode, policy, target) combination.
    pub(super) fn sync_frame_clock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let display = window.display(cx);
        let name = display
            .as_ref()
            .and_then(|display| display.name())
            .or_else(|| {
                self.runtime_output
                    .as_ref()
                    .map(|output| output.as_str().to_owned())
            });
        let native_mhz = display
            .as_ref()
            .and_then(|display| display.refresh_rate_mhz());
        let policy = match &name {
            Some(name) => self.cadence_config.policy_for(name),
            None => self.cadence_config.policy_for("default"),
        };
        self.frame_clock.configure(policy, native_mhz);
        let key = (name, native_mhz, policy, self.frame_clock.target_mhz());
        if self.frame_clock_reported.as_ref() != Some(&key) {
            let output = key.0.as_deref().unwrap_or_else(|| {
                self.runtime_output
                    .as_ref()
                    .map_or("UNKNOWN", RuntimeId::as_str)
            });
            println!(
                "GNOS_UX_FRAMECLOCK output={} native_hz={} target_hz={:.0} policy={} mode={} source=wayland",
                output,
                native_mhz.map_or("unknown".to_owned(), |mhz| format!(
                    "{:.0}",
                    mhz as f32 / 1000.0
                )),
                self.frame_clock.target_hz(),
                policy.label(),
                if native_mhz.is_some() {
                    "presentation"
                } else {
                    "timer_fallback"
                },
            );
            self.frame_clock_reported = Some(key);
        }
    }

    /// Chain the next motion step on the next presented frame. The callback is
    /// registered by render() so it exists only while motion is active and
    /// not deferred by the configured cadence cap.
    pub(super) fn schedule_motion_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.motion_driver.active || self.frame_clock_deferred {
            return;
        }
        let entity = cx.weak_entity();
        window.on_next_frame(move |window, cx| {
            let feedback = window.take_presentation_feedback();
            let _ = entity.update(cx, |view, cx| {
                view.on_motion_frame_presented(feedback, cx);
            });
        });
    }

    /// A presented frame arrived from the compositor's frame loop. ADR-028:
    /// uses the explicit `wp_presentation_feedback` timestamp when available
    /// (and recent), falling back to arrival time on backends without it.
    pub(super) fn on_motion_frame_presented(
        &mut self,
        feedback: Option<gpui::PresentationFeedback>,
        cx: &mut Context<Self>,
    ) {
        if !self.motion_driver.active {
            return;
        }
        let arrival = Instant::now();
        let freshness = self
            .frame_clock
            .target_interval()
            .saturating_mul(4)
            .max(Duration::from_millis(250));
        let feedback = feedback.filter(|f| f.presented_at.elapsed() <= freshness);
        let now = feedback.map_or(arrival, |f| f.presented_at);
        if self.frame_clock_feedback_reported != Some(self.motion_generation) {
            let output = self
                .runtime_output
                .as_ref()
                .map_or("UNKNOWN", RuntimeId::as_str);
            match feedback {
                Some(f) => println!(
                    "GNOS_UX_PRESENTATION_FEEDBACK output={output} source=wp_presentation seq={} refresh_mhz={} age_us={}",
                    f.seq,
                    f.refresh_mhz
                        .map_or("unknown".to_owned(), |mhz| mhz.to_string()),
                    f.presented_at.elapsed().as_micros(),
                ),
                None => println!(
                    "GNOS_UX_PRESENTATION_FEEDBACK output={output} source=frame_callback_fallback"
                ),
            }
            self.frame_clock_feedback_reported = Some(self.motion_generation);
        }
        self.frame_clock_callback_at = Some(arrival);
        self.frame_clock_timer_mode = false;
        match self.frame_clock.on_frame(now) {
            gnos_ux_surface::frame_clock::FrameStep::Idle => {}
            gnos_ux_surface::frame_clock::FrameStep::TooEarly { wait } => {
                // The compositor presented faster than the configured cap:
                // defer the step to the clock's deadline (dirty-only, no
                // wasted render frames). The wait is measured from arrival.
                let wait = wait
                    .checked_sub(arrival.saturating_duration_since(now))
                    .unwrap_or(Duration::ZERO);
                self.frame_clock_deferred = true;
                self.spawn_motion_wait(wait, cx);
            }
            gnos_ux_surface::frame_clock::FrameStep::Advance { .. } => {
                self.frame_clock_deferred = false;
                let continue_motion = self.motion_frame_at(now);
                if continue_motion {
                    cx.notify();
                }
            }
        }
    }

    /// The timer fallback (or a capped deadline) fired.
    pub(super) fn on_motion_timer_fire(&mut self, cx: &mut Context<Self>) {
        if !self.motion_driver.active {
            return;
        }
        let now = Instant::now();
        match self.frame_clock.on_timer(now) {
            gnos_ux_surface::frame_clock::FrameStep::Idle => {}
            gnos_ux_surface::frame_clock::FrameStep::TooEarly { wait } => {
                self.frame_clock_deferred = true;
                self.spawn_motion_wait(wait, cx);
            }
            gnos_ux_surface::frame_clock::FrameStep::Advance { .. } => {
                self.frame_clock_deferred = false;
                self.frame_clock_callback_at = Some(now);
                let continue_motion = self.motion_frame_at(now);
                if continue_motion {
                    cx.notify();
                }
            }
        }
    }

    fn spawn_motion_wait(&mut self, wait: Duration, cx: &mut Context<Self>) {
        let generation = self.motion_generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |view, cx| {
                if view.motion_generation == generation {
                    view.on_motion_timer_fire(cx);
                }
            });
        })
        .detach();
    }

    /// TimerClock fallback behind the same FrameClock: if presentation
    /// callbacks stop arriving for three target intervals, the watchdog
    /// advances motion on the target interval itself. It exits as soon as
    /// the motion episode settles (zero tick at rest).
    fn spawn_motion_watchdog(&mut self, generation: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let (alive, interval, stale, timer_mode) = match this.update(cx, |view, _| {
                    let interval = view.frame_clock.target_interval();
                    let stale = view
                        .frame_clock_callback_at
                        .is_none_or(|at| at.elapsed() > interval.saturating_mul(3));
                    (
                        view.motion_generation == generation && view.motion_driver.active,
                        interval,
                        stale,
                        view.frame_clock_timer_mode,
                    )
                }) {
                    Ok(state) => state,
                    Err(_) => break,
                };
                if !alive {
                    break;
                }
                let sleep = if stale || timer_mode {
                    interval
                } else {
                    interval.saturating_mul(3).max(Duration::from_millis(40))
                };
                cx.background_executor().timer(sleep).await;
                let alive = this
                    .update(cx, |view, cx| {
                        if view.motion_generation != generation || !view.motion_driver.active {
                            return false;
                        }
                        let interval = view.frame_clock.target_interval();
                        let stale = view
                            .frame_clock_callback_at
                            .is_none_or(|at| at.elapsed() > interval.saturating_mul(3));
                        if stale && !view.frame_clock_timer_mode {
                            view.frame_clock_timer_mode = true;
                        }
                        if view.frame_clock_timer_mode {
                            view.frame_clock_deferred = false;
                            view.on_motion_timer_fire(cx);
                        }
                        view.motion_driver.active
                    })
                    .unwrap_or(false);
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }

    /// ADR-028: one motion step at a presentation timestamp; returns whether
    /// anything still moves.
    pub(super) fn motion_frame_at(&mut self, now: Instant) -> bool {
        if !self.motion_driver.active {
            return false;
        }
        if let Some(perf) = &self.perf_counters {
            perf.timer_ticks.fetch_add(1, Ordering::Relaxed);
            if self.bar_transition_qualification.is_some() && !self.effective_reduced_motion() {
                perf.bar_transition_ticks.fetch_add(1, Ordering::Relaxed);
                if let Some(gap) = self
                    .motion_tick_previous
                    .map(|previous| now.duration_since(previous).as_micros() as u64)
                    && let Ok(mut gaps) = perf.bar_transition_gaps_us.lock()
                {
                    gaps.push(gap);
                }
            }
        }
        if let Some(previous) = self.motion_tick_previous.replace(now)
            && let Some(perf) = &self.perf_counters
        {
            let gap_us = now.duration_since(previous).as_micros() as u64;
            perf.largest_motion_tick_gap_us
                .fetch_max(gap_us, Ordering::Relaxed);
        }
        let work_started = Instant::now();
        let needs_frame = self.advance_product_motion();
        let continue_motion = self.motion_driver.tick(needs_frame);
        if let Some(perf) = &self.perf_counters
            && let Ok(mut work) = perf.motion_tick_work_us.lock()
        {
            work.push(work_started.elapsed().as_micros() as u64);
        }
        if continue_motion {
            if let Some(perf) = &self.perf_counters {
                perf.motion_notifies.fetch_add(1, Ordering::Relaxed);
            }
        } else {
            // Motion settled: park the clock (zero schedule until re-armed).
            self.frame_clock.stop();
            self.frame_clock_callback_at = None;
            self.frame_clock_deferred = false;
            self.frame_clock_timer_mode = false;
            self.log_frame_stats();
            self.log_bar_transition_trace();
        }
        continue_motion
    }

    pub(super) fn advance_product_motion(&mut self) -> bool {
        if self.cycle_enabled {
            self.advance_scene();
        }
        #[cfg(feature = "r12-production-client")]
        if self.consume_profile_edge() {
            return true;
        }
        self.refresh_product_runtime();
        // Re-constrain on every frame. The product's capability to show a
        // surface can be lost at any time - a projection goes stale, semantics
        // become unavailable - and a panel that outlives its capability would be
        // showing something the product can no longer honour.
        self.product_panel = self.product_panel.constrained_by(
            self.product_runtime.semantic().can_open_workspace(),
            self.product_runtime.semantic().can_open_appstack(),
        );
        // Every transient surface advances on every frame, before the solver
        // check: behind a short-circuit, an unsettled Dock hull would stall a
        // surface that is still sliding. BAR-01C: they also advance while
        // the rail travels (a popout retracting, toasts sliding, the Deck).
        // BAR-01D: the surfaces' springs run on the motion clock, which the
        // profile's motion speed scales; the Deck keeps its own speed.
        let motion_now = self.motion_now();
        let surfaces_moving = self.tick_bar_popout(motion_now)
            | self.tick_notification_toasts(motion_now)
            | self.tick_stack(motion_now)
            | self.tick_settings(motion_now)
            | self.tick_rail_metrics()
            | self.tick_toast_base()
            | self.relayout_active()
            | self.tick_deck();
        #[cfg(feature = "component-lab")]
        let surfaces_moving = surfaces_moving
            | self.tick_bar_overlay_reveal(motion_now)
            | self.tick_deck_flight()
            | self.tick_deck_retile();
        if !self.effective_reduced_motion()
            && let Some((plan, started)) = &self.bar_transition_qualification
        {
            if started.elapsed() < plan.total_duration() {
                return true;
            }
            if !self.bar_transition_completion_notified {
                // One final notification renders the exact target endpoint and
                // releases the source input/reservation generation.
                self.bar_transition_completion_notified = true;
                return true;
            }
        }
        // One scene driver owns every reactive surface with unsettled motion.
        // Each solver retains its own target and lineage; the driver only asks
        // whether either one still needs a render step.
        let solver_moving = !self.effective_reduced_motion()
            && (self
                .bar_transition_qualification
                .as_ref()
                .is_some_and(|(plan, started)| started.elapsed() < plan.total_duration())
                || crate::product_scene::reactive_motion_needs_frame(
                    self.product_hull.as_ref(),
                    self.product_panel.is_workspace_summary(),
                    false,
                )
                || !self
                    .appstack_motion
                    .is_settled_for(self.product_panel.is_appstack()));
        #[cfg(all(feature = "component-lab", feature = "indicator-production-client"))]
        let dictation_moving = self.dictation_frames_wanted;
        #[cfg(not(all(feature = "component-lab", feature = "indicator-production-client")))]
        let dictation_moving = false;
        // ADR-027: the arming ring fills and the held card follows the cursor
        // on the same frame clock.
        let window_card_moving = crate::window_card_host::shared_window_card().is_active();
        solver_moving || surfaces_moving || dictation_moving || window_card_moving
    }
}
