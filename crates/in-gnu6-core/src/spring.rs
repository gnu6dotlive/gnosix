//! Le ressort amorti par sa solution exacte (`src/dynamics/spring-analytic.ts`) :
//! `m·x'' + c·x' + k·(x − cible) = 0`, avancé par sa matrice de transition
//! analytique. Indépendant de la cadence d'image, et une cible interrompue
//! repart de la position et de la vitesse où elle est.

use crate::types::{SpringConfig, SpringState};
use std::fmt;

const CRITICAL_DAMPING_TOLERANCE: f64 = 1e-4;
pub const SPRING_EPSILON: f64 = 0.001;
/// Le plus long pas qu'une avancée prend : une horloge bloquée ne saute pas un mur de temps.
pub const MAX_SPRING_STEP: f64 = 0.064;

/// Une configuration de ressort refusée (raideur ou masse non positive).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpringError;

impl fmt::Display for SpringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a spring needs positive stiffness and mass")
    }
}

impl std::error::Error for SpringError {}

/// Fréquence angulaire propre ω0 et taux d'amortissement ζ.
pub fn canonical(config: &SpringConfig) -> [f64; 2] {
    let w0 = (config.stiffness / config.mass).sqrt();
    let z = config.damping / (2.0 * (config.stiffness * config.mass).sqrt());
    [w0, z]
}

pub fn valid_spring(config: &SpringConfig) -> bool {
    let positive = |x: f64| x.is_finite() && x > 0.0;
    positive(config.stiffness)
        && positive(config.mass)
        && config.damping.is_finite()
        && config.damping >= 0.0
}

/// La matrice de transition exacte sur `dt` secondes, pour une cible constante.
pub fn propagator(config: &SpringConfig, dt: f64) -> [[f64; 2]; 2] {
    let [w0, z] = canonical(config);
    if z < 1.0 - CRITICAL_DAMPING_TOLERANCE {
        let decay = z * w0;
        let wd = w0 * (1.0 - z * z).sqrt();
        let e = (-decay * dt).exp();
        let s = (wd * dt).sin();
        let c = (wd * dt).cos();
        let so = s / wd;
        [
            [e * (c + decay * so), e * so],
            [-e * w0 * w0 * so, e * (c - decay * so)],
        ]
    } else if z > 1.0 + CRITICAL_DAMPING_TOLERANCE {
        let root = (z * z - 1.0).sqrt();
        let sum = z + root;
        let slow = -w0 / sum;
        let fast = -w0 * sum;
        let den = slow - fast;
        let es = (slow * dt).exp();
        let ef = (fast * dt).exp();
        [
            [(-fast * es + slow * ef) / den, (es - ef) / den],
            [
                (slow * fast * (ef - es)) / den,
                (slow * es - fast * ef) / den,
            ],
        ]
    } else {
        let e = (-w0 * dt).exp();
        [
            [e * (1.0 + w0 * dt), e * dt],
            [-e * w0 * w0 * dt, e * (1.0 - w0 * dt)],
        ]
    }
}

/// Un pas vers une cible fixe.
pub fn spring_step(
    config: &SpringConfig,
    state: &SpringState,
    target: f64,
    dt: f64,
) -> SpringState {
    let p = propagator(config, dt);
    let d = state.position - target;
    SpringState {
        position: target + p[0][0] * d + p[0][1] * state.velocity,
        velocity: p[1][0] * d + p[1][1] * state.velocity,
    }
}

/// Un pas vers une cible avançant à vitesse constante (un bord tiré), avec son retard établi.
pub fn spring_step_ramp(
    config: &SpringConfig,
    state: &SpringState,
    target: f64,
    target_velocity: f64,
    dt: f64,
) -> SpringState {
    let [w0, z] = canonical(config);
    let lag = (-2.0 * z * target_velocity) / w0;
    let d = state.position - target - lag;
    let v = state.velocity - target_velocity;
    let p = propagator(config, dt);
    let moved = target + target_velocity * dt;
    SpringState {
        position: moved + lag + p[0][0] * d + p[0][1] * v,
        velocity: target_velocity + p[1][0] * d + p[1][1] * v,
    }
}

/// Posé : la position à ε près de la cible, la vitesse sous ε·ω0.
pub fn spring_settled(
    config: &SpringConfig,
    state: &SpringState,
    target: f64,
    epsilon: f64,
) -> bool {
    let [w0, _] = canonical(config);
    epsilon.is_finite()
        && epsilon >= 0.0
        && (state.position - target).abs() <= epsilon
        && state.velocity.abs() <= epsilon * w0
}

/// Un ressort qui tient son état. `aim` change la cible sans toucher au
/// mouvement ; `advance` l'avance de `dt` (borné à `MAX_SPRING_STEP`) ; une
/// fois posé, il atterrit exactement sur la cible, au repos. Le mouvement
/// réduit atterrit aussitôt. `epsilon` est dans l'unité animée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalyticSpring {
    config: SpringConfig,
    target: f64,
    state: SpringState,
    epsilon: f64,
}

impl AnalyticSpring {
    /// Un ressort à sa valeur initiale par défaut (0) et à l'ε par défaut.
    pub fn new(config: SpringConfig) -> Result<Self, SpringError> {
        Self::with_state(config, 0.0, SPRING_EPSILON)
    }

    pub fn with_state(config: SpringConfig, value: f64, epsilon: f64) -> Result<Self, SpringError> {
        if !valid_spring(&config) {
            return Err(SpringError);
        }
        Ok(Self {
            config,
            target: value,
            state: SpringState {
                position: value,
                velocity: 0.0,
            },
            epsilon,
        })
    }

    pub fn value(&self) -> f64 {
        self.state.position
    }

    pub fn velocity(&self) -> f64 {
        self.state.velocity
    }

    pub fn settled(&self) -> bool {
        self.state.position == self.target && self.state.velocity == 0.0
    }

    pub fn aim(&mut self, target: f64) -> &mut Self {
        self.target = target;
        self
    }

    pub fn snap(&mut self, value: f64) -> &mut Self {
        self.target = value;
        self.state = SpringState {
            position: value,
            velocity: 0.0,
        };
        self
    }

    pub fn advance(&mut self, dt: f64, reduced: bool) -> &mut Self {
        if reduced {
            return self.snap(self.target);
        }
        let step = dt.clamp(0.0, MAX_SPRING_STEP);
        self.state = spring_step(&self.config, &self.state, self.target, step);
        if spring_settled(&self.config, &self.state, self.target, self.epsilon) {
            self.state = SpringState {
                position: self.target,
                velocity: 0.0,
            };
        }
        self
    }
}
