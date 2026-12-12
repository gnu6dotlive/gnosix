// in.gnu6 src/dynamics/spring-analytic.ts at 3a08e8a71c893022ea89902c443f00aeea805bd8, types stripped, imports to siblings. Do not edit: re-vendor (tools/vendor-in-gnu6.mjs).
/**
 * The damped spring by its exact solution: m·x'' + c·x' + k·(x − target) = 0,
 * advanced by its analytic state-transition matrix.
 *
 * Independent of the frame rate (two half steps are one whole step), and a new
 * target keeps the position and the velocity: an interrupted motion goes on
 * from where it is, at the speed it had. This is the spring of the native shell
 * (GPUI's `SpringConfig`, Apache-2.0, vendored in gnosix as
 * `vendor/gpui-pre-0.3.5/src/spring.rs`), re-implemented from its equations so
 * that the web and the native shell move by the same law. Receipt:
 * `docs/provenance/donor-decklab-extrusion-20261211.md`.
 *
 * `integrateScalar` (semi-implicit, frame-rate dependent) stays where it is used.
 */

const CRITICAL_DAMPING_TOLERANCE = 1e-4;
export const SPRING_EPSILON = 0.001;
/** The longest step a single advance takes: a stalled clock does not jump through a wall of time. */
export const MAX_SPRING_STEP = 0.064;

                               
                    
                  
               
 

                              
                   
                   
 

/** Natural angular frequency ω0 and damping ratio ζ. */
export function canonical({ stiffness, damping, mass }              )                   {
  return [Math.sqrt(stiffness / mass), damping / (2 * Math.sqrt(stiffness * mass))];
}

export function validSpring(config              )          {
  const positive = (x        ) => Number.isFinite(x) && x > 0;
  return (
    positive(config.stiffness) &&
    positive(config.mass) &&
    Number.isFinite(config.damping) &&
    config.damping >= 0
  );
}

/** The exact transition matrix over `dt` seconds, for a constant target. */
export function propagator(config              , dt        )                                       {
  const [w0, z] = canonical(config);
  if (z < 1 - CRITICAL_DAMPING_TOLERANCE) {
    const decay = z * w0;
    const wd = w0 * Math.sqrt(1 - z * z);
    const e = Math.exp(-decay * dt);
    const s = Math.sin(wd * dt);
    const c = Math.cos(wd * dt);
    const so = s / wd;
    return [
      [e * (c + decay * so), e * so],
      [-e * w0 * w0 * so, e * (c - decay * so)],
    ];
  }
  if (z > 1 + CRITICAL_DAMPING_TOLERANCE) {
    const root = Math.sqrt(z * z - 1);
    const sum = z + root;
    const slow = -w0 / sum;
    const fast = -w0 * sum;
    const den = slow - fast;
    const es = Math.exp(slow * dt);
    const ef = Math.exp(fast * dt);
    return [
      [(-fast * es + slow * ef) / den, (es - ef) / den],
      [(slow * fast * (ef - es)) / den, (slow * es - fast * ef) / den],
    ];
  }
  const e = Math.exp(-w0 * dt);
  return [
    [e * (1 + w0 * dt), e * dt],
    [-e * w0 * w0 * dt, e * (1 - w0 * dt)],
  ];
}

/** One step toward a fixed target. */
export function springStep(
  config              ,
  state             ,
  target        ,
  dt        ,
)              {
  const p = propagator(config, dt);
  const d = state.position - target;
  return {
    position: target + p[0][0] * d + p[0][1] * state.velocity,
    velocity: p[1][0] * d + p[1][1] * state.velocity,
  };
}

/** One step toward a target moving at a constant speed (a dragged edge), with its steady lag. */
export function springStepRamp(
  config              ,
  state             ,
  target        ,
  targetVelocity        ,
  dt        ,
)              {
  const [w0, z] = canonical(config);
  const lag = (-2 * z * targetVelocity) / w0;
  const d = state.position - target - lag;
  const v = state.velocity - targetVelocity;
  const p = propagator(config, dt);
  const moved = target + targetVelocity * dt;
  return {
    position: moved + lag + p[0][0] * d + p[0][1] * v,
    velocity: targetVelocity + p[1][0] * d + p[1][1] * v,
  };
}

/** Settled: the position within ε of the target, the speed within ε·ω0. */
export function springSettled(
  config              ,
  state             ,
  target        ,
  epsilon = SPRING_EPSILON,
)          {
  const [w0] = canonical(config);
  return (
    Number.isFinite(epsilon) &&
    epsilon >= 0 &&
    Math.abs(state.position - target) <= epsilon &&
    Math.abs(state.velocity) <= epsilon * w0
  );
}

/**
 * A spring that holds its state. `aim` changes the target and keeps the motion;
 * `advance` moves it by `dt` seconds (clamped to MAX_SPRING_STEP); once settled it
 * lands exactly on the target, at rest. Reduced motion lands at once.
 * `epsilon` is in the animated unit.
 */
export class AnalyticSpring {
  config              ;
  target        ;
  state             ;
           epsilon        ;

  constructor(config              , value = 0, epsilon = SPRING_EPSILON) {
    if (!validSpring(config)) throw new RangeError("a spring needs positive stiffness and mass");
    this.config = config;
    this.target = value;
    this.state = { position: value, velocity: 0 };
    this.epsilon = epsilon;
  }

  get value()         {
    return this.state.position;
  }

  get velocity()         {
    return this.state.velocity;
  }

  get settled()          {
    return this.state.position === this.target && this.state.velocity === 0;
  }

  aim(target        )       {
    this.target = target;
    return this;
  }

  snap(value        )       {
    this.target = value;
    this.state = { position: value, velocity: 0 };
    return this;
  }

  advance(dt        , reduced = false)       {
    if (reduced) return this.snap(this.target);
    const step = Math.min(Math.max(dt, 0), MAX_SPRING_STEP);
    this.state = springStep(this.config, this.state, this.target, step);
    if (springSettled(this.config, this.state, this.target, this.epsilon))
      this.state = { position: this.target, velocity: 0 };
    return this;
  }
}
