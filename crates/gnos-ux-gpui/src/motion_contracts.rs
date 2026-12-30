//! S-006 / ADR-025: declared motion contracts.
//!
//! Native port of the mockup's pure motion registry (`gnu6/desk`
//! `src/motion/motion.js`): a contract declares one movement between two
//! places by its ends — path, turn, duration, ease and reduced-motion
//! behaviour, never a fade. The registry refuses a second contract for the
//! same ends and a broken contract when it is defined; operator overrides
//! are laid on top of a resolved contract and refused whole if they break
//! it. Flight contracts (everything but the layout motions) feed the
//! Mouvements page; the same values are what the native motion paths read.

use serde::{Deserialize, Serialize};

/// Every place a motion can start from or land on, as the mockup declares
/// them (`PLACES`). Patterns used by contracts are `*` and `prefix.*`.
pub const PLACES: &[&str] = &[
    "desktop.window",
    "deck.hand.card",
    "deck.stash.card",
    "deck.module.token",
    "appstack.card",
    "bar.ws",
    "discard",
    "surface.panel",
    "held.card",
    "held.window",
    // the layout of a workspace: the windows already there, sliding to new tiles
    "desktop.layout",
    // the Bar's envelope, from one module to the next
    "bar.envelope",
];

/// The layout motions: each has its own row (a duration), not a flight's
/// path and turn.
pub const LAYOUT_PLACES: &[&str] = &["desktop.layout", "bar.envelope"];

/// The properties a contract may carry: transitions only, never a fade.
pub const ALLOWED_PROPS: &[&str] = &["x", "y", "w", "h", "rot", "turn", "clip", "scale"];

/// The retile finishes this many milliseconds before the landing.
pub const RETILE_MARGIN_MS: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractPath {
    Straight,
    Arc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractTurn {
    None,
    #[serde(rename = "flipX")]
    FlipX,
    #[serde(rename = "flipY")]
    FlipY,
    Fold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractEase {
    Linear,
    Standard,
    Out,
    In,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractReduced {
    Snap,
    Short,
}

/// One declared contract. The ends are static places or patterns of the
/// registry; operator changes go through `MotionOverride`, never through a
/// redefinition.
#[derive(Clone, Debug, PartialEq)]
pub struct MotionContract {
    pub from: &'static str,
    pub to: &'static str,
    pub dur_ms: f32,
    pub path: ContractPath,
    pub arc: f32,
    pub turn: ContractTurn,
    pub turn_at: f32,
    pub ease: ContractEase,
    pub reduced: ContractReduced,
    pub props: &'static [&'static str],
}

impl ContractPath {
    pub const ALL: [Self; 2] = [Self::Straight, Self::Arc];

    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

impl ContractTurn {
    pub const ALL: [Self; 4] = [Self::None, Self::FlipX, Self::FlipY, Self::Fold];

    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

impl MotionContract {
    /// The contract's key in the overrides map (`from->to`).
    pub fn key(&self) -> String {
        contract_key(self.from, self.to)
    }

    /// Whether this contract is a flight (shown on Mouvements) rather than a
    /// layout motion.
    pub fn is_flight(&self) -> bool {
        !LAYOUT_PLACES.contains(&self.from)
    }
}

/// The contract key the overrides use (`from->to`).
pub fn contract_key(from: &str, to: &str) -> String {
    format!("{from}->{to}")
}

/// A pattern matches an exact place, `*`, or a `prefix.*` family.
pub fn place_matches(pattern: &str, place: &str) -> bool {
    pattern == "*"
        || pattern == place
        || (pattern.ends_with(".*") && place.starts_with(&pattern[..pattern.len() - 1]))
}

/// How specific an end pattern is: wildcard, family, or exact.
pub fn specificity(pattern: &str) -> u32 {
    if pattern == "*" {
        0
    } else if pattern.ends_with(".*") {
        pattern.split('.').count() as u32
    } else {
        100
    }
}

/// Whether a place pattern or place is legal for one end of a contract.
pub fn place_ok(place: &str) -> bool {
    place == "*"
        || PLACES.contains(&place)
        || place_matches(place, PLACES[0]) && place.ends_with(".*")
        || (place.ends_with(".*") && PLACES.iter().any(|p| place_matches(place, p)))
}

/// Every reason a contract breaks the declared invariants (empty when valid).
pub fn check_contract(c: &MotionContract) -> Vec<&'static str> {
    let mut bad = Vec::new();
    if c.from.is_empty() || c.to.is_empty() {
        bad.push("needs from and to");
    } else {
        if !place_ok(c.from) {
            bad.push("from place unknown");
        }
        if !place_ok(c.to) {
            bad.push("to place unknown");
        }
    }
    if !c.dur_ms.is_finite() || c.dur_ms <= 0.0 {
        bad.push("dur must be > 0");
    }
    if !c.turn_at.is_finite() || c.turn_at <= 0.0 || c.turn_at >= 1.0 {
        bad.push("turnAt must be in (0, 1)");
    }
    if c.props.iter().any(|p| !ALLOWED_PROPS.contains(p)) {
        bad.push("prop is not a transition (no fades)");
    }
    bad
}

/// Operator overrides for one contract, laid over the declared one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct MotionOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dur_ms: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<ContractPath>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arc: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<ContractTurn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_at: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ease: Option<ContractEase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduced: Option<ContractReduced>,
}

impl MotionOverride {
    pub fn is_empty(&self) -> bool {
        self.dur_ms.is_none()
            && self.path.is_none()
            && self.arc.is_none()
            && self.turn.is_none()
            && self.turn_at.is_none()
            && self.ease.is_none()
            && self.reduced.is_none()
    }
}

/// Lay an override over a declared contract, without changing its ends.
pub fn apply_override(base: &MotionContract, o: &MotionOverride) -> MotionContract {
    MotionContract {
        from: base.from,
        to: base.to,
        dur_ms: o.dur_ms.unwrap_or(base.dur_ms),
        path: o.path.unwrap_or(base.path),
        arc: o.arc.unwrap_or(base.arc),
        turn: o.turn.unwrap_or(base.turn),
        turn_at: o.turn_at.unwrap_or(base.turn_at),
        ease: o.ease.unwrap_or(base.ease),
        reduced: o.reduced.unwrap_or(base.reduced),
        props: base.props,
    }
}

/// Default retile duration for a launch (`prefs.retileMs` in the mockup).
pub const RETILE_DEFAULT_MS: u32 = 140;
/// Duration bounds and step of a contract and of the retile (`rng` in the
/// mockup: 60..=1200 by 10, 0..=200 by 10).
pub const DURATION_MIN_MS: f32 = 60.0;
pub const DURATION_MAX_MS: f32 = 1200.0;
pub const DURATION_STEP_MS: f32 = 10.0;
pub const RETILE_MAX_MS: u32 = 200;
pub const RETILE_STEP_MS: u32 = 10;

/// Whether every override names a default contract and stays valid over it.
pub fn overrides_valid(overrides: &std::collections::BTreeMap<String, MotionOverride>) -> bool {
    if overrides.len() > 14 {
        return false;
    }
    let registry = MotionRegistry::defaults();
    overrides.iter().all(|(key, o)| {
        registry
            .contracts()
            .iter()
            .find(|c| c.key() == *key)
            .is_some_and(|base| check_contract(&apply_override(base, o)).is_empty())
    })
}

/// The registry of declared contracts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionRegistry {
    contracts: Vec<MotionContract>,
}

impl MotionRegistry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Declare one contract. A broken contract, or a second contract for the
    /// same ends, is refused when it is written, not when it plays.
    pub fn define(&mut self, spec: MotionContract) -> Result<(), String> {
        let key = spec.key();
        if self.contracts.iter().any(|c| c.key() == key) {
            return Err(format!(
                "motion contract {key}: already declared (use overrides to change it)"
            ));
        }
        let bad = check_contract(&spec);
        if !bad.is_empty() {
            return Err(format!("motion contract {key}: {}", bad.join("; ")));
        }
        self.contracts.push(spec);
        Ok(())
    }

    /// The declared contracts, in declaration order.
    pub fn contracts(&self) -> &[MotionContract] {
        &self.contracts
    }

    /// The flights shown on Mouvements (layout motions excluded), in
    /// declaration order.
    pub fn flights(&self) -> impl Iterator<Item = &MotionContract> {
        self.contracts.iter().filter(|c| c.is_flight())
    }

    /// The default contracts of the shell, in the mockup's order.
    pub fn defaults() -> Self {
        let base = |from: &'static str, to: &'static str| MotionContract {
            from,
            to,
            dur_ms: 300.0,
            path: ContractPath::Straight,
            arc: 0.0,
            turn: ContractTurn::None,
            turn_at: 0.5,
            ease: ContractEase::Standard,
            reduced: ContractReduced::Snap,
            props: &["x", "y", "w", "h", "rot", "turn"],
        };
        let no_turn = &["x", "y", "w", "h", "rot"];
        let layout = &["x", "y", "w", "h"];
        let specs = [
            MotionContract {
                from: "desktop.window",
                to: "deck.stash.card",
                dur_ms: 340.0,
                path: ContractPath::Arc,
                arc: 40.0,
                turn: ContractTurn::Fold,
                turn_at: 0.55,
                ..base("desktop.window", "deck.stash.card")
            },
            MotionContract {
                from: "deck.stash.card",
                to: "desktop.window",
                dur_ms: 340.0,
                path: ContractPath::Arc,
                arc: -40.0,
                turn: ContractTurn::Fold,
                turn_at: 0.45,
                ..base("deck.stash.card", "desktop.window")
            },
            MotionContract {
                from: "desktop.window",
                to: "held.window",
                dur_ms: 260.0,
                turn: ContractTurn::Fold,
                ease: ContractEase::Out,
                ..base("desktop.window", "held.window")
            },
            MotionContract {
                from: "desktop.window",
                to: "held.card",
                dur_ms: 260.0,
                turn: ContractTurn::Fold,
                ease: ContractEase::Out,
                ..base("desktop.window", "held.card")
            },
            MotionContract {
                from: "held.window",
                to: "desktop.window",
                turn: ContractTurn::Fold,
                ..base("held.window", "desktop.window")
            },
            MotionContract {
                from: "held.window",
                to: "deck.stash.card",
                dur_ms: 260.0,
                ease: ContractEase::Out,
                props: no_turn,
                ..base("held.window", "deck.stash.card")
            },
            MotionContract {
                from: "deck.*",
                to: "desktop.window",
                dur_ms: 320.0,
                turn: ContractTurn::FlipY,
                turn_at: 0.45,
                ..base("deck.*", "desktop.window")
            },
            MotionContract {
                from: "appstack.card",
                to: "desktop.window",
                dur_ms: 320.0,
                turn: ContractTurn::FlipY,
                turn_at: 0.45,
                ..base("appstack.card", "desktop.window")
            },
            MotionContract {
                from: "held.card",
                to: "desktop.window",
                turn: ContractTurn::FlipY,
                turn_at: 0.45,
                ..base("held.card", "desktop.window")
            },
            MotionContract {
                from: "held.card",
                to: "bar.ws",
                dur_ms: 260.0,
                path: ContractPath::Arc,
                arc: 30.0,
                ease: ContractEase::In,
                props: no_turn,
                ..base("held.card", "bar.ws")
            },
            MotionContract {
                from: "held.card",
                to: "deck.*",
                dur_ms: 240.0,
                ease: ContractEase::Out,
                props: no_turn,
                ..base("held.card", "deck.*")
            },
            MotionContract {
                from: "desktop.layout",
                to: "desktop.layout",
                dur_ms: 140.0,
                ease: ContractEase::Out,
                props: layout,
                ..base("desktop.layout", "desktop.layout")
            },
            MotionContract {
                from: "bar.envelope",
                to: "bar.envelope",
                dur_ms: 140.0,
                ease: ContractEase::Out,
                props: layout,
                ..base("bar.envelope", "bar.envelope")
            },
            MotionContract {
                from: "*",
                to: "*",
                dur_ms: 260.0,
                props: no_turn,
                ..base("*", "*")
            },
        ];
        let mut reg = MotionRegistry::new();
        for spec in specs {
            reg.define(spec).expect("default motion contract is valid");
        }
        reg
    }

    /// The most specific contract matching `(from, to)`, with the operator's
    /// override for that contract laid over it. An invalid override is
    /// refused whole: the declared contract wins.
    pub fn resolve(
        &self,
        from: &str,
        to: &str,
        overrides: &std::collections::BTreeMap<String, MotionOverride>,
    ) -> Option<MotionContract> {
        let mut best: Option<(&MotionContract, u32)> = None;
        for c in &self.contracts {
            if !place_matches(c.from, from) || !place_matches(c.to, to) {
                continue;
            }
            let score = specificity(c.from) + specificity(c.to);
            if best.is_none_or(|(_, s)| score > s) {
                best = Some((c, score));
            }
        }
        let (best, _) = best?;
        let Some(o) = overrides.get(&best.key()) else {
            return Some(best.clone());
        };
        let candidate = apply_override(best, o);
        if check_contract(&candidate).is_empty() {
            Some(candidate)
        } else {
            Some(best.clone())
        }
    }
}

/// The contract under reduced motion: `snap` disappears; `short` keeps a
/// third of its duration (at least 60 ms), straight, no turn and no arc.
pub fn reduced_contract(c: &MotionContract) -> Option<MotionContract> {
    match c.reduced {
        ContractReduced::Snap => None,
        ContractReduced::Short => Some(MotionContract {
            dur_ms: (c.dur_ms / 3.0).max(60.0),
            turn: ContractTurn::None,
            path: ContractPath::Straight,
            arc: 0.0,
            ..c.clone()
        }),
    }
}

/// A rectangle in the shell, with an optional rotation in radians: the pose
/// a flight starts from or lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
}

/// One object in flight under a declared contract.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub contract: MotionContract,
    pub from: Pose,
    pub to: Pose,
    pub phi0: f32,
    pub phi1: f32,
}

/// The pose of a flight at phase `p` (0..=1): rect, rotation, face phase,
/// visible face and turn, exactly as the mockup's `stepFlight`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightPose {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
    pub phi: f32,
    pub face: u8,
    pub turn: f32,
    pub p: f32,
    pub done: bool,
}

impl Flight {
    pub fn new(contract: MotionContract, from: Pose, to: Pose) -> Self {
        let phi0 = 0.0_f32;
        let phi1 = if contract.turn == ContractTurn::None {
            if phi0 < 90.0 { 0.0 } else { 180.0 }
        } else if phi0 < 90.0 {
            180.0
        } else {
            0.0
        };
        Self {
            contract,
            from,
            to,
            phi0,
            phi1,
        }
    }

    /// The flight's pose at progress `p` in 0..=1.
    pub fn pose_at(&self, p: f32) -> FlightPose {
        let p = p.clamp(0.0, 1.0);
        let e = ease(self.contract.ease, p);
        let mix = |a: f32, b: f32| a + (b - a) * e;
        let (fx, fy) = (
            self.from.x + self.from.w / 2.0,
            self.from.y + self.from.h / 2.0,
        );
        let (tx, ty) = (self.to.x + self.to.w / 2.0, self.to.y + self.to.h / 2.0);
        let (mut cx, mut cy) = (mix(fx, tx), mix(fy, ty));
        if self.contract.path == ContractPath::Arc && self.contract.arc != 0.0 {
            let dx = tx - fx;
            let dy = ty - fy;
            let len = (dx * dx + dy * dy).sqrt();
            let len = if len > 0.0 { len } else { 1.0 };
            let bow = (std::f32::consts::PI * e).sin() * self.contract.arc;
            cx += (-dy / len) * bow;
            cy += (dx / len) * bow;
        }
        let w = mix(self.from.w, self.to.w);
        let h = mix(self.from.h, self.to.h);
        let rot = mix(self.from.rot, self.to.rot);
        // The phase follows the contract's turnAt when it is a whole turn,
        // linearly otherwise.
        let turn_at = self.contract.turn_at.clamp(1.0e-4, 1.0 - 1.0e-4);
        let phi = if self.phi0 == 0.0 && self.phi1 == 180.0 {
            if e < turn_at {
                90.0 * e / turn_at
            } else {
                90.0 + 90.0 * (e - turn_at) / (1.0 - turn_at)
            }
        } else if self.phi0 == 180.0 && self.phi1 == 0.0 {
            if e < 1.0 - turn_at {
                180.0 - 90.0 * e / (1.0 - turn_at)
            } else {
                90.0 - 90.0 * (e - (1.0 - turn_at)) / turn_at
            }
        } else {
            mix(self.phi0, self.phi1)
        };
        let (face, turn) = face_at(phi);
        FlightPose {
            x: cx - w / 2.0,
            y: cy - h / 2.0,
            w,
            h,
            rot,
            phi,
            face,
            turn,
            p,
            done: p >= 1.0,
        }
    }
}

/// The contract's easing curve at `p` in 0..=1.
pub fn ease(ease: ContractEase, p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    match ease {
        ContractEase::Linear => p,
        ContractEase::Standard => {
            if p < 0.5 {
                4.0 * p * p * p
            } else {
                1.0 - (-2.0 * p + 2.0).powi(3) / 2.0
            }
        }
        ContractEase::Out => 1.0 - (1.0 - p).powi(3),
        ContractEase::In => p * p * p,
    }
}

/// The face at phase `phi` (0° first face up, 180° second face up, edge-on
/// at 90°): the face index and its visible turn angle (-90..90).
pub fn face_at(phi: f32) -> (u8, f32) {
    if phi < 90.0 {
        (0, phi)
    } else {
        (1, phi - 180.0)
    }
}

/// A rectangle of the shell for the layout retile (`desktop.layout`): the
/// shell's own surfaces (Deck cards) sliding to their new slots before the
/// landing card touches down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// One object retiling from its old slot to its new one under the layout
/// contract.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Retile {
    pub from: LayoutRect,
    pub to: LayoutRect,
}

impl Retile {
    /// The slot at progress `p` in 0..=1 under the layout contract's ease.
    pub fn pose_at(&self, contract: &MotionContract, p: f32) -> LayoutRect {
        let e = ease(contract.ease, p.clamp(0.0, 1.0));
        let mix = |a: f32, b: f32| a + (b - a) * e;
        LayoutRect {
            x: mix(self.from.x, self.to.x),
            y: mix(self.from.y, self.to.y),
            w: mix(self.from.w, self.to.w),
            h: mix(self.from.h, self.to.h),
        }
    }
}

/// How long the retile of a launch lasts: the setting (or the layout
/// contract's), never longer than the landing's flight less the margin, so
/// the windows already there have arrived before the card lands. 0 is a
/// jump.
pub fn retile_duration(layout_ms: f32, landing_ms: f32) -> f32 {
    layout_ms.min(landing_ms - RETILE_MARGIN_MS).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn the_defaults_are_the_mockups_fourteen_contracts_and_twelve_flights() {
        let reg = MotionRegistry::defaults();
        assert_eq!(reg.contracts().len(), 14);
        let flights: Vec<_> = reg.flights().collect();
        assert_eq!(flights.len(), 12);
        let first = &flights[0];
        assert_eq!(first.key(), "desktop.window->deck.stash.card");
        assert_eq!(first.dur_ms, 340.0);
        assert_eq!(first.path, ContractPath::Arc);
        assert_eq!(first.arc, 40.0);
        assert_eq!(first.turn, ContractTurn::Fold);
        assert_eq!(first.turn_at, 0.55);
        let held = flights
            .iter()
            .find(|c| c.key() == "held.card->bar.ws")
            .expect("held card to bar");
        assert_eq!(held.ease, ContractEase::In);
        assert_eq!(held.arc, 30.0);
        assert!(reg.contracts().iter().any(|c| !c.is_flight()));
    }

    #[test]
    fn a_broken_or_duplicate_contract_is_refused_when_written() {
        let mut reg = MotionRegistry::new();
        let base = MotionContract {
            from: "desktop.window",
            to: "deck.stash.card",
            dur_ms: 300.0,
            path: ContractPath::Straight,
            arc: 0.0,
            turn: ContractTurn::None,
            turn_at: 0.5,
            ease: ContractEase::Standard,
            reduced: ContractReduced::Snap,
            props: &["x", "y"],
        };
        reg.define(base.clone()).expect("valid contract");
        assert!(reg.define(base.clone()).unwrap_err().contains("already"));
        let mut unknown = base.clone();
        unknown.to = "nowhere";
        assert!(reg.define(unknown).unwrap_err().contains("unknown"));
        let mut zero = base.clone();
        zero.to = "bar.ws";
        zero.dur_ms = 0.0;
        assert!(reg.define(zero).unwrap_err().contains("dur"));
        let mut bad_turn_at = base.clone();
        bad_turn_at.to = "bar.ws";
        bad_turn_at.turn_at = 1.0;
        assert!(reg.define(bad_turn_at).unwrap_err().contains("turnAt"));
        let mut fade = base.clone();
        fade.to = "bar.ws";
        fade.props = &["opacity"];
        assert!(reg.define(fade).unwrap_err().contains("no fades"));
    }

    #[test]
    fn the_most_specific_contract_wins_and_overrides_refuse_broken_values() {
        let reg = MotionRegistry::defaults();
        let mut overrides = BTreeMap::new();
        assert_eq!(
            reg.resolve("deck.hand.card", "desktop.window", &overrides)
                .unwrap()
                .key(),
            "deck.*->desktop.window"
        );
        assert_eq!(
            reg.resolve("appstack.card", "desktop.window", &overrides)
                .unwrap()
                .key(),
            "appstack.card->desktop.window"
        );
        assert_eq!(
            reg.resolve("held.card", "somewhere.else", &overrides)
                .unwrap()
                .key(),
            "*->*"
        );
        overrides.insert(
            "deck.*->desktop.window".to_owned(),
            MotionOverride {
                dur_ms: Some(420.0),
                path: Some(ContractPath::Arc),
                turn: Some(ContractTurn::Fold),
                ..Default::default()
            },
        );
        let tuned = reg
            .resolve("deck.hand.card", "desktop.window", &overrides)
            .unwrap();
        assert_eq!(tuned.dur_ms, 420.0);
        assert_eq!(tuned.path, ContractPath::Arc);
        assert_eq!(tuned.turn, ContractTurn::Fold);
        assert_eq!(tuned.from, "deck.*");
        // Another key is untouched.
        assert_eq!(
            reg.resolve("appstack.card", "desktop.window", &overrides)
                .unwrap()
                .dur_ms,
            320.0
        );
        // An invalid override is refused whole: the declared contract wins.
        overrides.insert(
            "deck.*->desktop.window".to_owned(),
            MotionOverride {
                dur_ms: Some(0.0),
                ..Default::default()
            },
        );
        let refused = reg
            .resolve("deck.hand.card", "desktop.window", &overrides)
            .unwrap();
        assert_eq!(refused.dur_ms, 320.0);
        assert_eq!(refused.from, "deck.*");
    }

    #[test]
    fn reduced_motion_snaps_or_shortens_without_turn_or_arc() {
        let reg = MotionRegistry::defaults();
        let contract = reg
            .resolve("held.card", "bar.ws", &Default::default())
            .unwrap();
        assert!(
            reduced_contract(&contract).is_none(),
            "snap removes the flight"
        );
        let mut short = contract.clone();
        short.reduced = ContractReduced::Short;
        short.dur_ms = 300.0;
        let reduced = reduced_contract(&short).expect("short keeps a flight");
        assert_eq!(reduced.dur_ms, 100.0);
        assert_eq!(reduced.path, ContractPath::Straight);
        assert_eq!(reduced.turn, ContractTurn::None);
        assert_eq!(reduced.arc, 0.0);
        short.dur_ms = 120.0;
        assert_eq!(reduced_contract(&short).unwrap().dur_ms, 60.0);
    }

    #[test]
    fn a_retile_slides_its_rect_under_the_layout_contract_ease() {
        let reg = MotionRegistry::defaults();
        let contract = reg
            .resolve("desktop.layout", "desktop.layout", &BTreeMap::new())
            .expect("layout contract");
        assert_eq!(contract.ease, ContractEase::Out);
        let from = LayoutRect {
            x: 0.0,
            y: 100.0,
            w: 40.0,
            h: 60.0,
        };
        let to = LayoutRect {
            x: 80.0,
            y: 100.0,
            w: 48.0,
            h: 60.0,
        };
        let retile = Retile { from, to };
        assert_eq!(retile.pose_at(&contract, 0.0), from);
        assert_eq!(retile.pose_at(&contract, 1.0), to);
        // Out at 0.5 is 0.875: x = 70, w = 47.
        let mid = retile.pose_at(&contract, 0.5);
        assert!((mid.x - 70.0).abs() < 1e-3);
        assert!((mid.w - 47.0).abs() < 1e-3);
        assert_eq!(mid.y, 100.0);
        // A linear contract moves proportionally; p is clamped.
        let linear = MotionContract {
            ease: ContractEase::Linear,
            ..contract
        };
        assert!((retile.pose_at(&linear, 0.25).x - 20.0).abs() < 1e-3);
        assert_eq!(retile.pose_at(&linear, 2.0), to);
    }

    #[test]
    fn the_retile_ends_before_the_landing_with_its_margin() {
        assert_eq!(retile_duration(140.0, 320.0), 140.0);
        assert_eq!(retile_duration(400.0, 320.0), 280.0);
        assert_eq!(retile_duration(0.0, 320.0), 0.0);
        assert_eq!(retile_duration(200.0, 30.0), 0.0);
        let reg = MotionRegistry::defaults();
        let landing = reg
            .resolve("desktop.window", "held.card", &Default::default())
            .unwrap();
        let layout = reg
            .resolve("desktop.layout", "desktop.layout", &Default::default())
            .unwrap();
        assert_eq!(retile_duration(layout.dur_ms, landing.dur_ms), 140.0);
    }

    #[test]
    fn overrides_are_validated_against_the_declared_contracts() {
        let mut overrides = BTreeMap::new();
        assert!(overrides_valid(&overrides));
        overrides.insert(
            "desktop.window->deck.stash.card".to_owned(),
            MotionOverride {
                dur_ms: Some(360.0),
                path: Some(ContractPath::Arc),
                turn: Some(ContractTurn::Fold),
                ..Default::default()
            },
        );
        assert!(overrides_valid(&overrides));
        overrides.insert("not-a-contract".to_owned(), MotionOverride::default());
        assert!(!overrides_valid(&overrides));
        overrides.remove("not-a-contract");
        overrides.insert(
            "desktop.window->deck.stash.card".to_owned(),
            MotionOverride {
                dur_ms: Some(0.0),
                ..Default::default()
            },
        );
        assert!(!overrides_valid(&overrides));
    }

    #[test]
    fn a_flight_interpolates_its_rect_along_its_path_and_turn() {
        let reg = MotionRegistry::defaults();
        let straight = MotionContract {
            ease: ContractEase::Standard,
            ..reg
                .resolve("held.card", "deck.hand.card", &BTreeMap::new())
                .unwrap()
        };
        let from = Pose {
            x: 0.0,
            y: 0.0,
            w: 40.0,
            h: 60.0,
            rot: 0.0,
        };
        let to = Pose {
            x: 200.0,
            y: 100.0,
            w: 80.0,
            h: 40.0,
            rot: 0.5,
        };
        let flight = Flight::new(straight.clone(), from, to);
        let a = flight.pose_at(0.0);
        assert_eq!((a.x, a.y, a.w, a.h, a.rot), (0.0, 0.0, 40.0, 60.0, 0.0));
        assert_eq!(a.face, 0);
        assert_eq!(a.turn, 0.0);
        assert!(!a.done);
        assert!(flight.pose_at(1.0).done);
        let mid = flight.pose_at(0.5);
        // Standard ease at 0.5 is 0.5; the centre moves from (20, 30) to
        // (240, 120), so to (130, 75).
        assert!((mid.x + mid.w / 2.0 - 130.0).abs() < 1e-3);
        assert!((mid.y + mid.h / 2.0 - 75.0).abs() < 1e-3);

        // Arc bows perpendicular to the straight line by sin(pi*e) * arc.
        let arc = MotionContract {
            path: ContractPath::Arc,
            arc: 40.0,
            ease: ContractEase::Linear,
            ..straight.clone()
        };
        let bowed = Flight::new(arc, from, to).pose_at(0.5);
        let len = 220.0f32.hypot(90.0);
        assert!((bowed.x + bowed.w / 2.0 - (130.0 - 90.0 / len * 40.0)).abs() < 1e-3);
        assert!((bowed.y + bowed.h / 2.0 - (75.0 + 220.0 / len * 40.0)).abs() < 1e-3);

        // A whole turn flips the face at turnAt; at the end the card lies flat.
        let flipped = MotionContract {
            turn: ContractTurn::FlipY,
            turn_at: 0.45,
            ease: ContractEase::Linear,
            ..straight
        };
        let flight = Flight::new(flipped, from, to);
        assert_eq!(flight.pose_at(0.0).face, 0);
        assert_eq!(flight.pose_at(0.44).face, 0);
        assert_eq!(flight.pose_at(0.46).face, 1);
        assert!(flight.pose_at(1.0).phi == 180.0);
        assert_eq!(flight.pose_at(1.0).face, 1);
        let (face, turn) = face_at(90.0);
        assert_eq!(face, 1);
        assert_eq!(turn, -90.0);
        assert_eq!(ease(ContractEase::In, 0.5), 0.125);
        assert_eq!(ease(ContractEase::Out, 0.5), 0.875);
    }
}
