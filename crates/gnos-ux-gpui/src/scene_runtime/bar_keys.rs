//! BAR-02B: the Bar from the keyboard.
//!
//! `SIGUSR1` (the operator binds a key to send it, e.g. `systemctl --user
//! kill -s USR1 gnos-ux-scene.service`) asks the output Hyprland has focused
//! to take the keyboard. Its layer turns `Exclusive` for as long as the Bar
//! is driven, then returns to `OnDemand`; the runtime change is the
//! `set_keyboard_interactivity` patch in vendor GPUI.
//!
//! - **Arrows** move between modules along the Bar (either axis).
//! - **Enter** or **Space** uses the module as a click would, and gives the
//!   keyboard back.
//! - **Shift + arrows** move the module one place earlier or later in the
//!   order, across groups at their ends; the profile learns it as a drop
//!   would (BAR-01I).
//! - **Escape**, a second signal, a press on the shell or on the bare
//!   desktop, or 30 s without a key give the keyboard back, so the shell
//!   never keeps it by accident. A press in an application window is not the
//!   shell's to see; the 30 s cover it.

use super::*;
use crate::bar_pointer_routing::BarPointerIntent;
use crate::bar_strip::{ModulePlacement, moved};
use crate::deck::modules::DeckModuleId;
use crate::reference_bar::{BarModuleOrder, IdleBarEntry};
use crate::theme::rgba;
use blobin_ui_core::layout::Rect;

/// The keyboard returns after this long without a key.
const IDLE: Duration = Duration::from_secs(30);

/// One process-wide request: the output that should take the keyboard.
pub(crate) struct BarKeysSignal {
    pub generation: u64,
    pub output: Option<String>,
}

struct BarKeysGlobal(gpui::Entity<BarKeysSignal>);
impl gpui::Global for BarKeysGlobal {}

impl BarKeysSignal {
    /// The shared request, installing the `SIGUSR1` listener on first use.
    pub(crate) fn shared(cx: &mut App) -> gpui::Entity<Self> {
        if let Some(global) = cx.try_global::<BarKeysGlobal>() {
            return global.0.clone();
        }
        let entity = cx.new(|_| Self {
            generation: 0,
            output: None,
        });
        cx.set_global(BarKeysGlobal(entity.clone()));
        let (sender, mut receiver) = async_mpsc::unbounded::<Option<String>>();
        match Signals::new([signal_hook::consts::SIGUSR1]) {
            Ok(mut signals) => {
                let spawned = thread::Builder::new()
                    .name("gnos-ux-bar-keys".to_owned())
                    .spawn(move || {
                        for _ in signals.forever() {
                            if sender.unbounded_send(focused_output()).is_err() {
                                break;
                            }
                        }
                    });
                if let Err(error) = spawned {
                    println!("GNOS_UX_BAR_KEYS state=unavailable reason={error}");
                }
            }
            Err(error) => println!("GNOS_UX_BAR_KEYS state=unavailable reason={error}"),
        }
        let target = entity.clone();
        cx.spawn(async move |cx| {
            while let Some(output) = receiver.next().await {
                target.update(cx, |this, cx| {
                    this.generation += 1;
                    this.output = output;
                    cx.notify();
                });
            }
        })
        .detach();
        entity
    }
}

/// The connector Hyprland has focused (`hyprctl -j monitors`).
fn focused_output() -> Option<String> {
    let out = std::process::Command::new("hyprctl")
        .args(["-j", "monitors"])
        .output()
        .ok()?;
    let monitors: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    monitors
        .as_array()?
        .iter()
        .find(|m| m["focused"].as_bool() == Some(true))
        .and_then(|m| m["name"].as_str())
        .map(str::to_owned)
}

/// V-006: what the keyboard stands on when Tab has moved it from the
/// Bar to the Deck region (the mockup's `deckmodule` focus).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeckKeyTarget {
    Module(DeckModuleId),
    /// ADR-018: the single « Modules » token that stands for the row.
    Menu,
}

impl DeckKeyTarget {
    pub(super) fn receipt(self) -> &'static str {
        match self {
            Self::Module(module) => module.manifest_id(),
            Self::Menu => "modmenu",
        }
    }
}

/// The Bar being driven from the keyboard.
#[derive(Clone, Debug)]
pub(super) struct BarKeys {
    /// The module the keyboard is on.
    pub entry: IdleBarEntry,
    pub last_key: Instant,
    /// When this drive began: its idle wakes end with it.
    pub since: Instant,
    /// V-006: the Deck module the keyboard moved onto, when it is in the
    /// Deck region rather than on the Bar.
    pub deck: Option<DeckKeyTarget>,
}

/// How long the keyboard may still go without a key.
fn idle_left(since_last_key: Duration) -> Duration {
    IDLE.saturating_sub(since_last_key)
}

/// What the next frame does with the layer's keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BarKeysWant {
    Take,
    Give(BarKeysStop),
}

/// Why the keyboard goes back, as the journal says it
/// (`GNOS_UX_BAR_KEYS state=stop reason=…`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BarKeysStop {
    /// No key for [`IDLE`].
    Idle,
    /// A second signal.
    Signal,
    /// A press anywhere.
    Press,
    Escape,
    /// Enter or Space used a module (done or refused).
    Used,
    /// The Bar lost its modules while driven.
    NoModules,
}

impl BarKeysStop {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Signal => "signal",
            Self::Press => "press",
            Self::Escape => "escape",
            Self::Used => "used",
            Self::NoModules => "no_modules",
        }
    }
}

impl SceneHost {
    /// The modules at rest, along the Bar.
    fn bar_keys_modules(&self) -> Vec<ModulePlacement> {
        let Some((side, placements)) = self.bar_rest_previous.as_ref() else {
            return Vec::new();
        };
        let mut modules: Vec<ModulePlacement> = placements
            .iter()
            .filter(|m| m.entry != IdleBarEntry::Spacer)
            .copied()
            .collect();
        if side.is_horizontal() {
            modules.sort_by(|a, b| a.rect.x.total_cmp(&b.rect.x));
        } else {
            modules.sort_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
        }
        modules
    }

    /// V-006: the Deck targets the keyboard can stand on, in painted row
    /// order (modules, or the single menu token when the row is a menu).
    fn deck_key_targets(&self) -> Vec<DeckKeyTarget> {
        let Some(shape) = self.deck_shape.as_ref() else {
            return Vec::new();
        };
        let modules: Vec<DeckKeyTarget> = shape
            .modules
            .iter()
            .map(|(module, _)| DeckKeyTarget::Module(*module))
            .collect();
        if modules.is_empty() && shape.menu.is_some() {
            vec![DeckKeyTarget::Menu]
        } else {
            modules
        }
    }

    /// V-006: whether the keyboard is on a Deck module token (arms the
    /// tokens' spread, as the mockup's `deckmodule` focus does).
    pub(super) fn deck_keys_active(&self) -> bool {
        self.bar_keys
            .as_ref()
            .is_some_and(|keys| keys.deck.is_some())
    }

    /// V-006: the Deck module the keyboard is on, if any.
    pub(super) fn deck_key_focus_module(&self) -> Option<DeckModuleId> {
        match self.bar_keys.as_ref().and_then(|keys| keys.deck) {
            Some(DeckKeyTarget::Module(module)) => Some(module),
            _ => None,
        }
    }

    /// V-006: whether the keyboard is on the single « Modules » token.
    pub(super) fn deck_key_focus_menu(&self) -> bool {
        self.bar_keys.as_ref().and_then(|keys| keys.deck) == Some(DeckKeyTarget::Menu)
    }

    /// The signal reached this process: take the keyboard if this output is
    /// the focused one, or give it back if the Bar is already driven.
    pub(super) fn bar_keys_signal(&mut self, output: Option<&str>, cx: &mut Context<Self>) {
        let here = self.runtime_output.as_ref().map(RuntimeId::as_str);
        if self.bar_keys.is_some() {
            self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::Signal));
        } else if output.is_some() && output == here {
            self.bar_keys_want = Some(BarKeysWant::Take);
        } else {
            return;
        }
        cx.notify();
    }

    /// What the next frame does: the asked take or give, else the idle give.
    /// An asked give keeps its own reason when the idle limit has also passed.
    fn bar_keys_due(&self) -> Option<BarKeysWant> {
        self.bar_keys_want.or_else(|| {
            self.bar_keys
                .as_ref()
                .filter(|keys| keys.last_key.elapsed() >= IDLE)
                .map(|_| BarKeysWant::Give(BarKeysStop::Idle))
        })
    }

    /// Apply a pending take or give, with the window (each frame).
    pub(super) fn bar_keys_apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let due = self.bar_keys_due();
        self.bar_keys_want = None;
        match due {
            Some(BarKeysWant::Take) => {
                let Some(first) = self.bar_keys_modules().first().map(|m| m.entry) else {
                    println!("GNOS_UX_BAR_KEYS state=refused reason=no_modules");
                    return;
                };
                window.set_keyboard_interactivity(
                    gpui::layer_shell::KeyboardInteractivity::Exclusive,
                );
                window.focus(&self.settings_focus, cx);
                let now = Instant::now();
                self.bar_keys = Some(BarKeys {
                    entry: first,
                    last_key: now,
                    since: now,
                    deck: None,
                });
                println!("GNOS_UX_BAR_KEYS state=start module={first:?}");
                self.schedule_bar_keys_idle(cx);
                self.sync_desktop_presses(cx);
                cx.notify();
            }
            Some(BarKeysWant::Give(reason)) => {
                window
                    .set_keyboard_interactivity(gpui::layer_shell::KeyboardInteractivity::OnDemand);
                if let Some(keys) = self.bar_keys.take() {
                    println!(
                        "GNOS_UX_BAR_KEYS state=stop reason={} after_key_ms={}",
                        reason.as_str(),
                        keys.last_key.elapsed().as_millis()
                    );
                }
                self.sync_desktop_presses(cx);
                cx.notify();
            }
            None => {}
        }
    }

    /// Wake when the idle limit could have passed, and again for what is left
    /// of it after each key, until this drive ends. The scene does not redraw
    /// at rest, so without the later wakes a key pressed after the start
    /// would keep the keyboard until something else drew a frame.
    fn schedule_bar_keys_idle(&self, cx: &mut Context<Self>) {
        let Some(since) = self.bar_keys.as_ref().map(|keys| keys.since) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let mut wait = IDLE;
            loop {
                cx.background_executor().timer(wait).await;
                let left = this.update(cx, |host, cx| {
                    let keys = host.bar_keys.as_ref().filter(|keys| keys.since == since)?;
                    cx.notify();
                    Some(idle_left(keys.last_key.elapsed()))
                });
                match left {
                    Ok(Some(left)) if !left.is_zero() => wait = left,
                    _ => break,
                }
            }
        })
        .detach();
    }

    /// A press on the shell, or on the bare desktop, gives the keyboard back.
    pub(super) fn bar_keys_pointer(&mut self, cx: &mut Context<Self>) {
        if self.bar_keys.is_some() {
            self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::Press));
            cx.notify();
        }
    }

    /// A key while the Bar is driven; true when it was the Bar's.
    pub(super) fn bar_keys_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(keys) = self.bar_keys.as_mut() else {
            return false;
        };
        keys.last_key = Instant::now();
        let entry = keys.entry;
        let deck = keys.deck;
        if let Some(target) = deck {
            return self.bar_keys_deck_key(target, event, window, cx);
        }
        let shift = event.keystroke.modifiers.shift;
        let modules = self.bar_keys_modules();
        // The Bar lost its modules while driven (it travelled, or the
        // output went away): there is nothing left to drive.
        if modules.is_empty() {
            println!("GNOS_UX_BAR_KEYS state=refused reason=no_modules");
            self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::NoModules));
            cx.notify();
            return true;
        }
        // BAR-01K: Shift+F10 or the ContextMenu key opens the focused
        // module's context menu, as the mockup's keyboard route does.
        if event.keystroke.key == "contextmenu" || (shift && event.keystroke.key == "f10") {
            if let Some(module) = modules.iter().find(|m| m.entry == entry) {
                let (x, y) = centre(module.clip);
                if self.bar_menu_secondary(x, y, cx) {
                    if let Some(menu) = self.bar_menu.as_mut() {
                        menu.keyboard = true;
                    }
                    println!("GNOS_UX_BAR_KEYS state=menu module={entry:?}");
                }
            }
            cx.notify();
            return true;
        }
        let step: Option<isize> = match event.keystroke.key.as_str() {
            "left" | "up" => Some(-1),
            "right" | "down" => Some(1),
            _ => None,
        };
        match (event.keystroke.key.as_str(), step) {
            (_, Some(dir)) if shift => {
                let outcome = self.bar_keys_move(entry, dir, cx);
                println!(
                    "GNOS_UX_BAR_KEYS state=move module={entry:?} dir={dir} outcome={outcome}"
                );
            }
            (_, Some(dir)) => {
                let next = focus_step(&modules, entry, dir);
                if let Some(keys) = self.bar_keys.as_mut() {
                    keys.entry = next;
                    println!("GNOS_UX_BAR_KEYS state=focus module={next:?}");
                }
            }
            ("enter" | "space", None) => {
                let used = modules
                    .iter()
                    .find(|m| m.entry == entry)
                    .map(|m| centre(m.clip))
                    .ok_or("not_on_bar")
                    .and_then(|at| self.bar_keys_use(entry, at, window, cx));
                match used {
                    Ok(()) => println!("GNOS_UX_BAR_KEYS state=use module={entry:?} done=true"),
                    Err(reason) => println!(
                        "GNOS_UX_BAR_KEYS state=use module={entry:?} done=false reason={reason}"
                    ),
                }
                self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::Used));
            }
            ("tab", None) => {
                // V-006: Tab moves the shell keyboard from the Bar to the
                // Deck region (the mockup's `deckmodule` focus); the deck
                // module tokens spread while it stands there.
                if let Some(target) = self.deck_key_targets().first().copied() {
                    if let Some(keys) = self.bar_keys.as_mut() {
                        keys.deck = Some(target);
                    }
                    println!(
                        "GNOS_UX_BAR_KEYS state=focus region=deck module={}",
                        target.receipt()
                    );
                }
            }
            ("escape", None) => {
                self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::Escape));
            }
            _ => {}
        }
        cx.notify();
        true
    }

    /// V-006: a key while the keyboard stands on a Deck module token.
    /// Arrows move along the row, Enter/Space uses the module, Tab returns
    /// to the Bar, Escape gives the keyboard back.
    fn bar_keys_deck_key(
        &mut self,
        target: DeckKeyTarget,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = event.keystroke.key.as_str();
        match key {
            "tab" => {
                if let Some(keys) = self.bar_keys.as_mut() {
                    keys.deck = None;
                }
                let entry = self.bar_keys.as_ref().map(|keys| keys.entry);
                println!(
                    "GNOS_UX_BAR_KEYS state=focus region=bar module={}",
                    entry.map_or("None".to_owned(), |e| format!("{e:?}"))
                );
            }
            "left" | "up" => {
                let targets = self.deck_key_targets();
                if let Some(keys) = self.bar_keys.as_mut()
                    && let Some(next) = deck_focus_step(&targets, target, -1)
                {
                    keys.deck = Some(next);
                    println!(
                        "GNOS_UX_BAR_KEYS state=focus region=deck module={}",
                        next.receipt()
                    );
                }
            }
            "right" | "down" => {
                let targets = self.deck_key_targets();
                if let Some(keys) = self.bar_keys.as_mut()
                    && let Some(next) = deck_focus_step(&targets, target, 1)
                {
                    keys.deck = Some(next);
                    println!(
                        "GNOS_UX_BAR_KEYS state=focus region=deck module={}",
                        next.receipt()
                    );
                }
            }
            "enter" | "space" => {
                println!(
                    "GNOS_UX_BAR_KEYS state=use region=deck module={}",
                    target.receipt()
                );
                match target {
                    DeckKeyTarget::Module(module) => self.deck_module_activate(module, window, cx),
                    DeckKeyTarget::Menu => self.toggle_deck_menu_sheet(cx),
                }
                self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::Used));
            }
            "escape" => {
                self.bar_keys_want = Some(BarKeysWant::Give(BarKeysStop::Escape));
            }
            _ => {}
        }
        cx.notify();
        true
    }

    /// Move `entry` one place along the order, across a group's end.
    pub(super) fn bar_keys_move(
        &mut self,
        entry: IdleBarEntry,
        dir: isize,
        cx: &mut Context<Self>,
    ) -> &'static str {
        if crate::surface_prefs::current().bar_layout_locked {
            return "LOCKED";
        }
        let Some(order) = self.bar_rest_order.clone() else {
            return "NO_ORDER";
        };
        let to = match move_target(&order, entry, dir) {
            Ok(to) => to,
            Err(outcome) => return outcome,
        };
        let next: BarModuleOrder = moved(&order, entry, Some(to));
        let outcome = self.write_module_order(&next, cx);
        if outcome == "SENT" {
            self.bar_order_pending = Some((next, Instant::now()));
        }
        outcome
    }

    /// Use a module as a click on it would (`bar_module_up`): the same
    /// owners, at the module's centre. A refusal names its reason, so no
    /// module the keyboard can reach answers with a bare silence.
    fn bar_keys_use(
        &mut self,
        entry: IdleBarEntry,
        at: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), &'static str> {
        match entry {
            IdleBarEntry::Overflow => {
                self.toggle_overflow(cx);
                Ok(())
            }
            // RAIL-01: the logo's click is the AppStack's toggle.
            IdleBarEntry::Logo => self
                .rail_intent(BarPointerIntent::ToggleLauncher, at, window, cx)
                .then_some(())
                .ok_or("refused"),
            // The first item the rail presents, as a primary click on it:
            // activate, or its menu when that is its primary action.
            IdleBarEntry::Notifications => {
                let outcome = if self.notification_centre.is_open() {
                    self.notification_centre.close()
                } else {
                    self.notification_centre.open()
                };
                self.apply_toast_outcome(outcome, cx);
                Ok(())
            }
            IdleBarEntry::Settings => {
                self.attention_toggle(crate::attention::Attendant::Settings, cx);
                Ok(())
            }
            IdleBarEntry::Applications => {
                self.deck_module_activate(crate::deck::modules::DeckModuleId::AppStack, window, cx);
                Ok(())
            }
            IdleBarEntry::Tray => {
                if self.rail_tray_count() == 0 {
                    return Err("no_tray_items");
                }
                self.rail_tray(0, false, at, cx)
                    .then_some(())
                    .ok_or("tray_unavailable")
            }
            // The click's own route. Today the router asks for a popout the
            // host has no content for, so the refusal is the click's too.
            IdleBarEntry::ActiveWindow => self
                .rail_click(at.0, at.1, false, window, cx)
                .then_some(())
                .ok_or("no_click_action"),
            other => self
                .use_hidden_module(other, cx)
                .then_some(())
                .ok_or("no_click_action"),
        }
    }

    /// The ring around the module the keyboard is on.
    pub(super) fn bar_keys_layer(&self) -> Option<gpui::Div> {
        let keys = self.bar_keys.as_ref()?;
        let m = self
            .bar_keys_modules()
            .into_iter()
            .find(|m| m.entry == keys.entry)?;
        let r = m.clip;
        Some(
            div()
                .absolute()
                .left(px(r.x - 3.0))
                .top(px(r.y - 3.0))
                .w(px(r.width + 6.0))
                .h(px(r.height + 6.0))
                .rounded(px(crate::panel_rail::radius()))
                .border_2()
                .border_color(rgba(crate::reference_bar::COLOR_PRIMARY)),
        )
    }
}

/// The centre of a module's footprint on the material.
fn centre(r: Rect) -> (f32, f32) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// V-006: the Deck target an arrow lands on, held at the row's ends.
fn deck_focus_step(
    targets: &[DeckKeyTarget],
    current: DeckKeyTarget,
    dir: isize,
) -> Option<DeckKeyTarget> {
    if targets.is_empty() {
        return None;
    }
    let at = targets.iter().position(|t| *t == current).unwrap_or(0) as isize;
    let last = targets.len().saturating_sub(1) as isize;
    targets.get((at + dir).clamp(0, last) as usize).copied()
}

/// The module an arrow lands on: one step along the Bar, held at its ends.
/// A module no longer on the Bar counts as the first. `modules` is not empty.
fn focus_step(modules: &[ModulePlacement], entry: IdleBarEntry, dir: isize) -> IdleBarEntry {
    let at = modules.iter().position(|m| m.entry == entry).unwrap_or(0);
    let last = modules.len().saturating_sub(1) as isize;
    modules[(at as isize + dir).clamp(0, last) as usize].entry
}

/// Where Shift + arrow moves `entry` in the order: one place earlier or
/// later, across a group's end; refused for a hidden module or at the Bar's
/// ends.
pub(super) fn move_target(
    order: &BarModuleOrder,
    entry: IdleBarEntry,
    dir: isize,
) -> Result<(usize, usize), &'static str> {
    let (g, i) = order
        .0
        .iter()
        .enumerate()
        .find_map(|(g, group)| group.iter().position(|e| *e == entry).map(|i| (g, i)))
        .ok_or("HIDDEN")?;
    let last_group = order.0.len() - 1;
    let to = if dir < 0 {
        if i > 0 {
            Some((g, i - 1))
        } else if g > 0 {
            Some((g - 1, order.0[g - 1].len()))
        } else {
            None
        }
    } else if i + 1 < order.0[g].len() {
        Some((g, i + 1))
    } else if g < last_group {
        Some((g + 1, 0))
    } else {
        None
    };
    to.ok_or("AT_END")
}

#[cfg(test)]
mod tests {
    use super::*;
    use IdleBarEntry as E;

    fn placed(entries: &[IdleBarEntry]) -> Vec<ModulePlacement> {
        entries
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let rect = Rect::new(i as f32 * 40.0, 0.0, 32.0, 32.0);
                ModulePlacement {
                    entry: *entry,
                    rect,
                    clip: rect,
                    horizontal: true,
                }
            })
            .collect()
    }

    #[test]
    fn arrows_step_along_the_bar_and_hold_at_its_ends() {
        let modules = placed(&[E::Logo, E::Workspaces, E::ActiveWindow, E::Tray]);
        assert_eq!(focus_step(&modules, E::Logo, 1), E::Workspaces);
        assert_eq!(focus_step(&modules, E::Tray, -1), E::ActiveWindow);
        assert_eq!(focus_step(&modules, E::Logo, -1), E::Logo);
        assert_eq!(focus_step(&modules, E::Tray, 1), E::Tray);
        // A module that left the Bar: the arrow starts from the first.
        assert_eq!(focus_step(&modules, E::Power, 1), E::Workspaces);
        // One module: every arrow stays on it.
        let one = placed(&[E::Clock]);
        assert_eq!(focus_step(&one, E::Clock, 1), E::Clock);
        assert_eq!(focus_step(&one, E::Clock, -1), E::Clock);
    }

    #[test]
    fn deck_focus_steps_along_the_row_and_holds_at_its_ends() {
        use crate::deck::modules::DeckModuleId::{AppStack, Dictation, Settings};
        use DeckKeyTarget::*;
        let targets = [Module(Dictation), Module(Settings), Module(AppStack)];
        assert_eq!(
            deck_focus_step(&targets, Module(Dictation), 1),
            Some(Module(Settings))
        );
        assert_eq!(
            deck_focus_step(&targets, Module(Dictation), -1),
            Some(Module(Dictation))
        );
        assert_eq!(
            deck_focus_step(&targets, Module(AppStack), 1),
            Some(Module(AppStack))
        );
        assert_eq!(deck_focus_step(&[Menu], Menu, 1), Some(Menu));
        assert_eq!(deck_focus_step(&[], Menu, 1), None);
    }

    #[test]
    fn shift_arrows_move_within_and_across_groups() {
        let order = BarModuleOrder::default();
        assert_eq!(move_target(&order, E::Workspaces, -1), Ok((0, 0)));
        assert_eq!(move_target(&order, E::Logo, 1), Ok((0, 1)));
        // Across a group's end: to the next group's start, or the previous
        // group's end.
        assert_eq!(move_target(&order, E::Workspaces, 1), Ok((1, 0)));
        assert_eq!(move_target(&order, E::ActiveWindow, -1), Ok((0, 2)));
        assert_eq!(move_target(&order, E::ActiveWindow, 1), Ok((2, 0)));
        assert_eq!(move_target(&order, E::Tray, -1), Ok((1, 1)));
    }

    #[test]
    fn shift_arrows_refuse_at_the_ends_and_for_hidden_modules() {
        let order = BarModuleOrder::default();
        assert_eq!(move_target(&order, E::Logo, -1), Err("AT_END"));
        assert_eq!(move_target(&order, E::Power, 1), Err("AT_END"));
        assert_eq!(move_target(&order, E::Overflow, 1), Err("HIDDEN"));
        // An empty middle group is still crossed one step at a time.
        let order = BarModuleOrder([vec![E::Logo], vec![], vec![E::Power]]);
        assert_eq!(move_target(&order, E::Logo, 1), Ok((1, 0)));
        assert_eq!(move_target(&order, E::Power, -1), Ok((1, 0)));
    }

    #[test]
    fn a_module_is_used_at_the_centre_of_its_clip() {
        assert_eq!(centre(Rect::new(10.0, 20.0, 30.0, 40.0)), (25.0, 40.0));
    }

    /// A real `SceneHost` in a GPUI test window, on output `DP-1`, its Bar
    /// across the top with `entries` in that order. The test binary carries
    /// no `--product-scene`, so no provider, portal or compositor is reached;
    /// the keyboard path below is the product's own.
    struct Scene {
        /// Kept alive for as long as the window it opened.
        _app: gpui::TestAppContext,
        cx: std::cell::RefCell<&'static mut gpui::VisualTestContext>,
        host: gpui::Entity<SceneHost>,
    }

    impl Scene {
        fn new(entries: &[IdleBarEntry]) -> Self {
            let mut app = gpui::TestAppContext::single();
            let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
            let built = slot.clone();
            let window = app.add_window(move |_, cx: &mut Context<SceneHost>| {
                *built.borrow_mut() = Some(cx.entity());
                SceneHost::new(
                    MonitorSceneId::new(1),
                    Some(RuntimeId::new("DP-1")),
                    (0, 0),
                    None,
                    SceneSemanticConsumer::default(),
                    Arc::new(ApplicationCatalog::empty()),
                    ProductFocusCoordinator::new(),
                    ProductHostWindows::new(),
                    cx,
                )
            });
            let cx = gpui::VisualTestContext::from_window(window.into(), &app).into_mut();
            cx.run_until_parked();
            let host = slot.borrow_mut().take().expect("the scene host was built");
            let scene = Self {
                _app: app,
                cx: std::cell::RefCell::new(cx),
                host,
            };
            let placements = placed(entries);
            scene.with(|host, _, _| {
                host.bar_rest_previous = Some((crate::rail_topology::RailSide::Top, placements));
            });
            scene
        }

        fn with<R>(
            &self,
            f: impl FnOnce(&mut SceneHost, &mut Window, &mut Context<SceneHost>) -> R,
        ) -> R {
            let host = self.host.clone();
            self.cx
                .borrow_mut()
                .update(|window, cx| host.update(cx, |host, cx| f(host, window, cx)))
        }

        /// `SIGUSR1` reached this process naming `output`; the next frame.
        fn signal(&self, output: Option<&str>) {
            self.with(|host, window, cx| {
                host.bar_keys_signal(output, cx);
                host.bar_keys_apply(window, cx);
            });
        }

        /// One key while driven (then the next frame); whether the Bar took it.
        fn key(&self, keystroke: &str) -> bool {
            let event = gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse(keystroke).expect("keystroke"),
                is_held: false,
                prefer_character_input: false,
            };
            self.with(|host, window, cx| {
                let taken = host.bar_keys_key(&event, window, cx);
                host.bar_keys_apply(window, cx);
                taken
            })
        }

        fn driven(&self) -> Option<IdleBarEntry> {
            self.with(|host, _, _| host.bar_keys.as_ref().map(|keys| keys.entry))
        }
    }

    const BAR: [IdleBarEntry; 4] = [E::Logo, E::Workspaces, E::ActiveWindow, E::Tray];

    #[test]
    fn the_signal_takes_the_keyboard_only_on_the_focused_output() {
        let scene = Scene::new(&BAR);
        scene.signal(Some("HDMI-A-1"));
        assert_eq!(scene.driven(), None, "another output was focused");
        scene.signal(None);
        assert_eq!(scene.driven(), None, "no output was focused");
        scene.signal(Some("DP-1"));
        assert_eq!(scene.driven(), Some(E::Logo), "starts on the first module");
        // A second signal gives the keyboard back, wherever it names.
        scene.signal(Some("HDMI-A-1"));
        assert_eq!(scene.driven(), None);
    }

    #[test]
    fn a_bar_without_modules_refuses_the_keyboard() {
        let scene = Scene::new(&[]);
        scene.signal(Some("DP-1"));
        assert_eq!(scene.driven(), None);
    }

    #[test]
    fn keys_are_the_bars_only_while_driven() {
        let scene = Scene::new(&BAR);
        assert!(!scene.key("right"), "an idle Bar leaves keys to the scene");
        scene.signal(Some("DP-1"));
        assert!(scene.key("a"), "a driven Bar keeps every key");
        assert_eq!(
            scene.driven(),
            Some(E::Logo),
            "an unbound key changes nothing"
        );
    }

    #[test]
    fn arrows_move_the_focus_along_the_bar_and_hold_at_its_ends() {
        let scene = Scene::new(&BAR);
        scene.signal(Some("DP-1"));
        scene.key("right");
        scene.key("down");
        assert_eq!(scene.driven(), Some(E::ActiveWindow));
        scene.key("left");
        assert_eq!(scene.driven(), Some(E::Workspaces));
        for _ in 0..3 {
            scene.key("up");
        }
        assert_eq!(scene.driven(), Some(E::Logo));
        for _ in 0..6 {
            scene.key("right");
        }
        assert_eq!(scene.driven(), Some(E::Tray));
    }

    #[test]
    fn escape_and_a_press_give_the_keyboard_back() {
        let scene = Scene::new(&BAR);
        scene.signal(Some("DP-1"));
        scene.key("escape");
        assert_eq!(scene.driven(), None);
        scene.signal(Some("DP-1"));
        scene.with(|host, window, cx| {
            host.bar_keys_pointer(cx);
            host.bar_keys_apply(window, cx);
        });
        assert_eq!(scene.driven(), None);
    }

    #[test]
    fn enter_on_the_logo_toggles_the_appstack_as_its_click_does() {
        let scene = Scene::new(&BAR);
        assert!(!scene.with(|host, _, _| host.stack.is_open()));
        scene.signal(Some("DP-1"));
        scene.key("enter");
        assert!(
            scene.with(|host, _, _| host.stack.is_open()),
            "Enter opens it"
        );
        assert_eq!(
            scene.driven(),
            None,
            "using a module gives the keyboard back"
        );
        scene.signal(Some("DP-1"));
        scene.key("space");
        assert!(
            !scene.with(|host, _, _| host.stack.is_open()),
            "Space closes it"
        );
    }

    #[test]
    fn modules_without_an_action_refuse_with_a_reason() {
        let scene = Scene::new(&BAR);
        // No tray provider in the test process: no item to activate.
        let tray =
            scene.with(|host, window, cx| host.bar_keys_use(E::Tray, (0.0, 0.0), window, cx));
        assert_eq!(tray, Err("no_tray_items"));
        // The active window's click has no action today; neither has its key.
        let at = centre(placed(&BAR)[2].clip);
        let active =
            scene.with(|host, window, cx| host.bar_keys_use(E::ActiveWindow, at, window, cx));
        assert_eq!(active, Err("no_click_action"));
        // Enter on a refusing module still gives the keyboard back.
        scene.signal(Some("DP-1"));
        scene.key("right");
        scene.key("right");
        scene.key("right");
        assert_eq!(scene.driven(), Some(E::Tray));
        scene.key("enter");
        assert_eq!(scene.driven(), None);
    }

    #[test]
    fn enter_on_the_overflow_asks_the_shell_to_bring_its_panel_out() {
        let scene = Scene::new(&[E::Logo, E::Overflow]);
        scene.signal(Some("DP-1"));
        scene.key("right");
        assert_eq!(scene.driven(), Some(E::Overflow));
        scene.key("enter");
        // As a click does: the shell's attention holds the overflow and asks
        // the next frame to bring the panel out. Whether the panel can (an
        // anchor, hidden modules) is the panel's own rule, not the key's.
        let asked = scene.with(|host, _, _| {
            host.attention_state
                .asks(crate::attention::Attendant::Overflow, true)
        });
        assert!(asked, "Enter on the overflow asks for its panel");
        assert_eq!(scene.driven(), None);
    }

    #[test]
    fn shift_arrows_without_a_known_order_write_nothing() {
        let scene = Scene::new(&BAR);
        scene.signal(Some("DP-1"));
        let outcome = scene.with(|host, _, cx| host.bar_keys_move(E::Logo, 1, cx));
        assert_eq!(outcome, "NO_ORDER");
        assert!(scene.with(|host, _, _| host.bar_order_pending.is_none()));
    }

    #[test]
    fn a_bar_that_loses_its_modules_while_driven_gives_the_keyboard_back() {
        let scene = Scene::new(&BAR);
        scene.signal(Some("DP-1"));
        scene.with(|host, _, _| host.bar_rest_previous = None);
        assert!(scene.key("right"), "the key is still the Bar's");
        assert_eq!(scene.driven(), None, "and nothing panicked");
    }

    /// L2-bis (2026-12-03): the Bar keys stopped after 16 s and the line did
    /// not say why, so the 30 s release could not be told from a press or a
    /// second signal.
    #[test]
    fn every_stop_says_why() {
        let given = |scene: &Scene| {
            scene.with(|host, _, _| match host.bar_keys_due() {
                Some(BarKeysWant::Give(reason)) => Some(reason),
                _ => None,
            })
        };
        let event = |key: &str| gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse(key).expect("keystroke"),
            is_held: false,
            prefer_character_input: false,
        };
        let scene = Scene::new(&BAR);
        scene.signal(Some("DP-1"));
        assert_eq!(given(&scene), None, "a fresh drive is not due to stop");

        scene.with(|host, window, cx| host.bar_keys_key(&event("escape"), window, cx));
        assert_eq!(given(&scene), Some(BarKeysStop::Escape));
        scene.with(|host, window, cx| host.bar_keys_apply(window, cx));
        assert_eq!(scene.driven(), None);

        scene.signal(Some("DP-1"));
        scene.with(|host, _, cx| host.bar_keys_pointer(cx));
        assert_eq!(given(&scene), Some(BarKeysStop::Press));
        scene.with(|host, window, cx| host.bar_keys_apply(window, cx));

        scene.signal(Some("DP-1"));
        scene.with(|host, _, cx| host.bar_keys_signal(Some("HDMI-A-1"), cx));
        assert_eq!(given(&scene), Some(BarKeysStop::Signal));
        scene.with(|host, window, cx| host.bar_keys_apply(window, cx));

        scene.signal(Some("DP-1"));
        scene.with(|host, window, cx| host.bar_keys_key(&event("enter"), window, cx));
        assert_eq!(given(&scene), Some(BarKeysStop::Used));
        scene.with(|host, window, cx| host.bar_keys_apply(window, cx));

        scene.signal(Some("DP-1"));
        scene.with(|host, _, _| host.bar_rest_previous = None);
        scene.with(|host, window, cx| host.bar_keys_key(&event("right"), window, cx));
        assert_eq!(given(&scene), Some(BarKeysStop::NoModules));
        scene.with(|host, window, cx| host.bar_keys_apply(window, cx));
        assert_eq!(scene.driven(), None);
    }

    #[test]
    fn thirty_seconds_without_a_key_give_the_keyboard_back_as_idle() {
        let scene = Scene::new(&BAR);
        scene.signal(Some("DP-1"));
        let back = |by: Duration| {
            scene.with(|host, _, _| {
                let keys = host.bar_keys.as_mut().expect("driven");
                keys.last_key = Instant::now().checked_sub(by).expect("clock");
            })
        };
        back(IDLE - Duration::from_secs(1));
        assert_eq!(scene.with(|host, _, _| host.bar_keys_due()), None);
        back(IDLE);
        assert_eq!(
            scene.with(|host, _, _| host.bar_keys_due()),
            Some(BarKeysWant::Give(BarKeysStop::Idle))
        );
        // An asked give keeps its own reason past the idle limit.
        scene.with(|host, _, cx| host.bar_keys_pointer(cx));
        assert_eq!(
            scene.with(|host, _, _| host.bar_keys_due()),
            Some(BarKeysWant::Give(BarKeysStop::Press))
        );
        scene.with(|host, window, cx| host.bar_keys_apply(window, cx));
        assert_eq!(scene.driven(), None);
    }

    /// L4 (2026-12-03): a press on the desktop did not give the keyboard
    /// back, because the desktop took input on its modules only.
    #[test]
    fn the_bare_desktop_takes_presses_only_while_the_bar_holds_the_keyboard() {
        let scene = Scene::new(&BAR);
        let model = scene.with(|host, _, cx| {
            let model = cx.new(|_| crate::desktop_layer::DesktopModel::default());
            host.desktop_state.model = Some(model.clone());
            model
        });
        let takes = |scene: &Scene| scene.with(|_, _, cx| model.read(cx).takes_presses);
        assert!(!takes(&scene), "an idle Bar leaves the desktop as it is");
        scene.signal(Some("DP-1"));
        assert!(
            takes(&scene),
            "a driven Bar has the bare desktop take presses"
        );
        // The desktop's press, as its subscription delivers it.
        scene.with(|host, window, cx| {
            host.bar_keys_pointer(cx);
            host.bar_keys_apply(window, cx);
        });
        assert_eq!(scene.driven(), None);
        assert!(!takes(&scene), "and gives them back with the keyboard");
    }

    #[test]
    fn the_desktop_takes_the_whole_surface_only_while_it_takes_presses() {
        use crate::desktop_layer::desktop_input_region;
        assert_eq!(desktop_input_region(false, vec![1, 2]), Some(vec![1, 2]));
        assert_eq!(desktop_input_region(true, vec![1, 2]), None);
    }

    #[test]
    fn the_idle_wake_waits_for_what_is_left_after_the_last_key() {
        assert_eq!(idle_left(Duration::ZERO), IDLE);
        assert_eq!(idle_left(Duration::from_secs(12)), Duration::from_secs(18));
        assert_eq!(idle_left(IDLE), Duration::ZERO);
        assert_eq!(idle_left(IDLE + Duration::from_secs(5)), Duration::ZERO);
    }

    #[test]
    fn the_keyboard_on_a_deck_module_arms_the_spread_and_tab_returns_to_the_bar() {
        use crate::deck::modules::DeckModuleId::Settings;
        let scene = Scene::new(&[E::Logo, E::Clock]);
        scene.with(|host, _, _| {
            assert!(!host.deck_keys_active());
            assert_eq!(host.deck_key_focus_module(), None);
            // Stand the keyboard on a Deck module without a painted Deck:
            // the focus state alone arms the spread flags.
            host.bar_keys = Some(BarKeys {
                entry: E::Logo,
                last_key: Instant::now(),
                since: Instant::now(),
                deck: Some(DeckKeyTarget::Module(Settings)),
            });
            assert!(host.deck_keys_active());
            assert_eq!(host.deck_key_focus_module(), Some(Settings));
        });
        // Tab returns the keyboard to the Bar; the deck focus is gone.
        assert!(scene.key("tab"));
        scene.with(|host, _, _| {
            assert!(!host.deck_keys_active());
            assert_eq!(host.bar_keys.as_ref().and_then(|k| k.deck), None);
        });
    }
}
