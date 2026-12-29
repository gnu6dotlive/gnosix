//! La dynamique scalaire d'in.gnu6 (`src/dynamics/math.ts`) : vecteurs,
//! poses admissibles, ressort amorti et intégration semi-implicite.

use crate::types::{Pose2, Vec2, Velocity2};

pub const EPSILON: f64 = 1e-6;

pub fn vec(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    Vec2 {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

pub fn sub(a: Vec2, b: Vec2) -> Vec2 {
    Vec2 {
        x: a.x - b.x,
        y: a.y - b.y,
    }
}

pub fn mul(v: Vec2, scalar: f64) -> Vec2 {
    Vec2 {
        x: v.x * scalar,
        y: v.y * scalar,
    }
}

pub fn magnitude(v: Vec2) -> f64 {
    v.x.hypot(v.y)
}

pub fn distance(a: Vec2, b: Vec2) -> f64 {
    magnitude(sub(a, b))
}

pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

pub fn zero_velocity() -> Velocity2 {
    Velocity2 {
        linear: vec(0.0, 0.0),
        angular: 0.0,
        scale: vec(0.0, 0.0),
    }
}

pub fn valid_pose(pose: &Pose2) -> bool {
    let values = [
        pose.position.x,
        pose.position.y,
        pose.rotation,
        pose.scale.x,
        pose.scale.y,
    ];
    values.iter().all(|value| value.is_finite()) && pose.scale.x > 0.0 && pose.scale.y > 0.0
}

/// Accélération du ressort amorti `m x'' + c x' + k(x − cible) = 0`.
pub fn spring_acceleration(
    position: f64,
    velocity: f64,
    target: f64,
    stiffness: f64,
    damping: f64,
    mass: f64,
) -> f64 {
    let safe_mass = EPSILON.max(mass);
    (-damping * velocity - stiffness * (position - target)) / safe_mass
}

/// Un pas d'Euler semi-implicite : la vitesse d'abord, puis la position.
pub fn integrate_scalar(
    position: f64,
    velocity: f64,
    target: f64,
    dt: f64,
    stiffness: f64,
    damping: f64,
    mass: f64,
) -> (f64, f64) {
    let acceleration = spring_acceleration(position, velocity, target, stiffness, damping, mass);
    let next_velocity = velocity + acceleration * dt;
    (position + next_velocity * dt, next_velocity)
}
