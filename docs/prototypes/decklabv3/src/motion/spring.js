// The matter's spring (10 · M1, Q-38, Q-39): an exact port of the shell's
// own, GPUI's `SpringConfig` (vendor/gpui-pre-0.3.5/src/spring.rs), so the
// lab's settings are the shell's settings, number for number.
//
// A damped harmonic oscillator m·x'' + c·x' + k·(x − target) = 0, advanced by
// its analytic state-transition matrix: independent of the frame rate, and a
// new target keeps the position and the velocity (an interrupted extrusion
// goes on from where it is, at the speed it had). Reduced motion: the target
// at once, at rest. Pure: no DOM.

const CRITICAL_DAMPING_TOLERANCE = 1e-4;
export const SPRING_EPSILON = 0.001;

// named springs, in the shell's units (stiffness k, damping c, mass m); every
// one is also three plain settings (Q-40: the extrusion's style is tunable)
export const SPRINGS = Object.freeze({
  net: Object.freeze({ stiffness: 600, damping: 49, mass: 1 }),     // critical: lands without overshoot
  souple: Object.freeze({ stiffness: 380, damping: 31.2, mass: 1 }), // ζ 0.8: a breath past the mark
  vif: Object.freeze({ stiffness: 900, damping: 42, mass: 1 }),      // ζ 0.7: quick, a small rebound
  lourd: Object.freeze({ stiffness: 500, damping: 63.2, mass: 2 }),  // ζ 1, twice the mass: slow and full
});

// (ω0, ζ): natural angular frequency and damping ratio
export function canonical({ stiffness, damping, mass }) {
  return [Math.sqrt(stiffness / mass), damping / (2 * Math.sqrt(stiffness * mass))];
}

// the exact transition matrix for a constant target over dt seconds
export function propagator(config, dt) {
  const [w0, z] = canonical(config);
  if (z < 1 - CRITICAL_DAMPING_TOLERANCE) {
    const decay = z * w0, wd = w0 * Math.sqrt(1 - z * z), e = Math.exp(-decay * dt);
    const s = Math.sin(wd * dt), c = Math.cos(wd * dt), so = s / wd;
    return [[e * (c + decay * so), e * so], [-e * w0 * w0 * so, e * (c - decay * so)]];
  }
  if (z > 1 + CRITICAL_DAMPING_TOLERANCE) {
    const root = Math.sqrt(z * z - 1), sum = z + root, slow = -w0 / sum, fast = -w0 * sum, den = slow - fast;
    const es = Math.exp(slow * dt), ef = Math.exp(fast * dt);
    return [[(-fast * es + slow * ef) / den, (es - ef) / den], [slow * fast * (ef - es) / den, (slow * es - fast * ef) / den]];
  }
  const e = Math.exp(-w0 * dt);
  return [[e * (1 + w0 * dt), e * dt], [-e * w0 * w0 * dt, e * (1 - w0 * dt)]];
}

// one step toward a fixed target: the shell's `step`
export function step(config, state, target, dt) {
  const P = propagator(config, dt), d = state.position - target;
  return { position: target + P[0][0] * d + P[0][1] * state.velocity, velocity: P[1][0] * d + P[1][1] * state.velocity };
}

// one step toward a target moving at a constant speed (a dragged edge): the
// shell's `step_ramp`, with its steady-state lag
export function stepRamp(config, state, target, targetVelocity, dt) {
  const [w0, z] = canonical(config), lag = -2 * z * targetVelocity / w0;
  const d = state.position - target - lag, v = state.velocity - targetVelocity, P = propagator(config, dt), t = target + targetVelocity * dt;
  return { position: t + lag + P[0][0] * d + P[0][1] * v, velocity: targetVelocity + P[1][0] * d + P[1][1] * v };
}

// settled: the position within ε of the target and the speed within ε·ω0
export function isSettled(config, state, target, epsilon = SPRING_EPSILON) {
  const [w0] = canonical(config);
  return Number.isFinite(epsilon) && epsilon >= 0 && Math.abs(state.position - target) <= epsilon && Math.abs(state.velocity) <= epsilon * w0;
}

// A spring that holds its state: `to` changes the target and keeps the motion;
// `advance` moves it by dt seconds (clamped, so a stalled tab does not jump
// through a wall of time); reduced motion lands at once. `epsilon` is in the
// animated unit (px for a depth, 0–1 for a progress).
export function createSpring(config, value = 0, { epsilon = SPRING_EPSILON } = {}) {
  const sp = {
    config, target: value, state: { position: value, velocity: 0 }, epsilon,
    get value() { return sp.state.position; },
    get velocity() { return sp.state.velocity; },
    to(target) { sp.target = target; return sp; },
    snap(value) { sp.target = value; sp.state = { position: value, velocity: 0 }; return sp; },
    advance(dt, reduced = false) {
      if (reduced) return sp.snap(sp.target);
      sp.state = step(sp.config, sp.state, sp.target, Math.min(Math.max(dt, 0), 0.064));
      if (isSettled(sp.config, sp.state, sp.target, sp.epsilon)) sp.state = { position: sp.target, velocity: 0 };
      return sp;
    },
    get settled() { return sp.state.position === sp.target && sp.state.velocity === 0; },
  };
  return sp;
}

// a spring setting, from its name or three numbers, always valid
export function springConfig(p) {
  if (typeof p === 'string') return SPRINGS[p] || SPRINGS.net;
  const ok = x => Number.isFinite(x) && x > 0;
  return p && ok(p.stiffness) && ok(p.mass) && Number.isFinite(p.damping) && p.damping >= 0 ? { stiffness: p.stiffness, damping: p.damping, mass: p.mass } : SPRINGS.net;
}
