// TOPO-01: where the rail (the Bar) sits and what follows from it. A line-for-
// line port of crates/gnos-ux-gpui/src/rail_topology.rs, so the lab and the
// shell compute the same frame, the same rail space and the same relocation
// legs (BAR-01C, BAR-01J). Metrics are passed in, not read from a thread-local.

export const RAIL_WIDTH = 60;         // rail_topology::RAIL_WIDTH
export const BORDER_THICKNESS = 10;   // reference_bar::BORDER_THICKNESS
export const RAIL_SIDES = ['left', 'right', 'top', 'bottom'];
export const DEFAULT_METRICS = Object.freeze({ thickness: RAIL_WIDTH, gapScale: 1, titleWidth: 240 });

export const isHorizontal = side => side === 'top' || side === 'bottom';
export const opposite = side => ({ left: 'right', right: 'left', top: 'bottom', bottom: 'top' })[side];

// The rail's rectangle on a viewport [w, h].
export function railRect(side, [w, h], m = DEFAULT_METRICS) {
  const t = m.thickness;
  switch (side) {
    case 'left': return { x: 0, y: 0, w: t, h };
    case 'right': return { x: w - t, y: 0, w: t, h };
    case 'top': return { x: 0, y: 0, w, h: t };
    default: return { x: 0, y: h - t, w, h: t };
  }
}
export function railContains(side, vp, x, y, m) {
  const r = railRect(side, vp, m);
  return x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
}
export const railLength = (side, [w, h]) => isHorizontal(side) ? w : h;

// Frame insets { left, top, right, bottom }: the rail's thickness on its side,
// the border elsewhere.
export function insets4(side, m = DEFAULT_METRICS, border = BORDER_THICKNESS) {
  const i = { left: border, top: border, right: border, bottom: border };
  i[side] = m.thickness;
  return i;
}
export const insets = (side, m, border) => { const i = insets4(side, m, border); return [i.left, i.right]; };

// A point in rail space [across, along]: rail logic written for a left rail
// runs unchanged on every side.
export function toRail(side, x, y, [w, h]) {
  switch (side) {
    case 'left': return [x, y];
    case 'right': return [w - x, y];
    case 'top': return [y, x];
    default: return [h - y, x];
  }
}
export const mirrorSpan = (side, x, width, vw) => side === 'right' ? vw - x - width : x;

// ---- Relocation (BAR-01C, BAR-01J) ----------------------------------------
// A travel leg of the rail from one side to another. A surface whose place the
// new side changes retracts into its edge over the first part of the leg, stays
// in, and comes out of its new edge over the last part: position only.
export const OUT_END = 0.4;
const ease = t => { t = Math.min(1, Math.max(0, t)); return t * t * (3 - 2 * t); };
const bounded = p => Number.isFinite(p) ? Math.min(1, Math.max(0, p)) : 1;

export class Relocation {
  constructor(from, to, progress, { m = DEFAULT_METRICS, outEnd = OUT_END, startInsets = null, prior = null } = {}) {
    this.from = from; this.to = to; this.progress = bounded(progress);
    this.m = m; this.outEnd = outEnd;
    this.startInsets = startInsets || insets(from, m);
    this.prior = prior;
  }
  // A leg that starts where `prior` was interrupted.
  static rebased(prior, to, progress) {
    return new Relocation(prior.side(), to, progress, { m: prior.m, outEnd: prior.outEnd, startInsets: prior.insets(), prior });
  }
  side() { return this.progress < 0.5 ? this.from : this.to; }
  retraction() { return this.moving(0); }
  moving(start) {
    const p = this.progress, o = this.outEnd, i = 1 - o;
    if (p < o) return start + (1 - start) * ease(p / o);
    if (p < i) return 1;
    return 1 - ease((p - i) / (1 - i));
  }
  clearance() {
    const RAMP = 0.15, p = this.progress;
    const base = ease(Math.min(p, 1 - p) / RAMP);
    if (!this.prior) return base;
    const start = this.prior.clearance();
    return start + (base - start) * ease(p / RAMP);
  }
  insets() {
    const t = ease(this.progress), a = this.startInsets, b = insets(this.to, this.m);
    return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
  }
  // The retraction of a surface whose place is place(side).
  of(place) {
    const start = this.prior ? this.prior.of(place) : 0;
    if (place(this.from) === place(this.to)) return start * (1 - ease(this.progress / this.outEnd));
    return this.moving(start);
  }
}
