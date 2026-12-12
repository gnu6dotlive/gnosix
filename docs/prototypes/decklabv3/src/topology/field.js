// The hole as a field (10 · M3): the one law that the polygon (holePoints,
// for the clip and the checks) and the WebGL paint both project.
//
// Every side reaches into the frame by its profile: at a point (u, v) of that
// side's frame its term is depth(u) − v, positive in the matter. The two
// largest terms a ≥ b meet in a corner of radius r: q = (a + r, b + r), then
//   f = ‖max(q, 0)‖ₚ + min(q.a, 0) − r,   f < 0 in the hole.
// p = 2 is a circular corner (in.gnu6's combineSides); a larger p a continuous
// one (a Lamé curve). Where one side alone is near, f is that side's term. A
// block flush with a corner needs no case of its own: its depth reaches the
// end of its side and the corner forms below it.
//
// The profiles are given side by side in one format, the one in.gnu6 uses
// ({ u0, u1, step, points }, depth 0 outside [u0, u1]): the paint does not
// know which engine made them. Pure: no DOM.

import { sideFrame, toSide } from './material.js';

export const SIDES = Object.freeze(['top', 'right', 'bottom', 'left']);
export const CORNERS = Object.freeze({ circle: 2, continuous: 4 });

// a profile of profile.js ({ v: { u0, step, v } }) in the shared format
export function shared(P) {
  if (!P) return null;
  const { u0, step, v } = P.v;
  return { u0, u1: u0 + step * (v.length - 1), step, points: Array.from(v) };
}

// depth of a shared profile at u: linear between samples, 0 outside
export function depthOf(S, u) {
  if (!S) return 0;
  const x = (u - S.u0) / S.step, i = Math.floor(x);
  if (i < 0 || i + 1 >= S.points.length) return 0;
  const f = x - i;
  return S.points[i] * (1 - f) + S.points[i + 1] * f;
}

// the corner between the two largest terms
export function join(a, b, r, p = 2) {
  const qa = a + r, qb = b + r, x = Math.max(qa, 0), y = Math.max(qb, 0);
  const n = p === 2 ? Math.hypot(x, y) : (x ** p + y ** p) ** (1 / p);
  return n + Math.min(qa, 0) - r;
}

// the field at a screen point; `sides`: { top?, right?, bottom?, left? } shared profiles
export function holeField(R, r, sides, x, y, p = 2) {
  r = Math.max(0, Math.min(r, (R.x1 - R.x0) / 2, (R.y1 - R.y0) / 2));
  let a = -Infinity, b = -Infinity;
  for (const name of SIDES) {
    const [u, v] = toSide(sideFrame(R, name), x, y), t = depthOf(sides[name], u) - v;
    if (t > a) { b = a; a = t; } else if (t > b) b = t;
  }
  return join(a, b, r, p);
}
