// Springs, sub-stepped so that a late frame never overshoots (the scene's MOTION-STABLE-01).

export const SUBSTEP = 1 / 240;

export class Spring {
  constructor(v = 0) { this.v = v; this.vel = 0; this.t = v; }
  // k: stiffness; z: damping ratio (1 = critical). `snap` skips the motion (reduced motion).
  step(dt, k, z = 0.92, snap = false) {
    if (snap) { this.v = this.t; this.vel = 0; return; }
    const c = 2 * Math.sqrt(k) * z;
    let left = Math.min(Math.max(dt, 0), 0.1);
    while (left > 1e-9) {
      const h = Math.min(left, SUBSTEP);
      const a = (this.t - this.v) * k - this.vel * c;
      this.vel += a * h;
      this.v += this.vel * h;
      left -= h;
    }
  }
  snapTo(v) { this.v = this.t = v; this.vel = 0; }
  settled(eps = 0.01) { return Math.abs(this.t - this.v) < eps && Math.abs(this.vel) < eps * 10; }
}

export const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
export const lerp = (a, b, t) => a + (b - a) * t;
export const ease = t => t * t * (3 - 2 * t);
