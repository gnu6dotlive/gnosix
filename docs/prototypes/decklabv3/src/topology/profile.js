// The one shape (review v3 · 04, axis 1). Every contributor on a side — the
// Deck's inflated cards, its extrusions, the Bar's popovers — is combined into
// one sampled profile v(u), then regularised by morphology with a disc:
//   closing (dilate, then erode) by the fillet radius fills every notch
//     narrower than a fillet and rounds every concave corner to that radius;
//   opening (erode, then dilate) by the round radius rounds every convex corner.
// A regular profile is one both operations leave unchanged: that is the check.
// Nothing is placed "by hand" between two tiers any more.
//
// MATTER-02 (Q-45): the producer is in.gnu6's matter law, vendored
// (src/vendor/in-gnu6/matter.js): every contributor is one of its pieces (a
// card, a rounded box), sampled and regularised there, with the raw side kept
// under the result (keepRaw) and no bezel (the frame is 0). What stays written
// here is the oracle: the samplers and operators below run the checks
// (regularity, margin, containment), a second writing of the same law.

import { inflatedTop, inflatedSpan, cardDistance } from './material.js';
import { sampleSide, regularize as matterRegularize, pieceSpan } from '../vendor/in-gnu6/matter.js';

// A profile sampled over [u0, u0 + step * (n - 1)]; outside it, v = 0 (the frame).
// Each sample is the highest value over its cell (five probes), so a steep or
// vertical flank between two samples is never missed: the sampled contour lies
// on or outside the true one, never inside it.
export function sample(H, u0, u1, step = 1.5) {
  const n = Math.max(2, Math.ceil((u1 - u0) / step) + 1);
  const v = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    const u = u0 + i * step;
    let h = 0;
    for (const d of [-0.5, -0.25, 0, 0.25, 0.5]) { const x = H(u + d * step); if (x > h) h = x; }
    v[i] = h;
  }
  return { u0, step, v };
}
// Inside the operators the samples extend flat beyond their ends: the padding
// is the frame, and the frame at each stage is whatever the operator made of it
// (an eroded frame lies below 0 before the dilation brings it back).
const at = (p, i) => p.v[i < 0 ? 0 : i >= p.v.length ? p.v.length - 1 : i];
export function valueAt(p, u) {
  const x = (u - p.u0) / p.step, i = Math.floor(x), f = x - i;
  if (i < 0 || i + 1 >= p.v.length) return 0;
  return p.v[i] * (1 - f) + p.v[i + 1] * f;
}

function morph(p, rho, sign) {
  if (!(rho > 0)) return p;
  const K = Math.floor(rho / p.step), n = p.v.length, out = new Float64Array(n);
  const w = []; for (let j = -K; j <= K; j++) { const t = j * p.step; w.push(Math.sqrt(Math.max(0, rho * rho - t * t))); }
  for (let i = 0; i < n; i++) {
    let best = sign > 0 ? -Infinity : Infinity;
    for (let j = -K; j <= K; j++) {
      const x = at(p, i + j) + sign * w[j + K];
      if (sign > 0 ? x > best : x < best) best = x;
    }
    out[i] = best;
  }
  return { u0: p.u0, step: p.step, v: out };
}
export const dilate = (p, rho) => morph(p, rho, +1);
export const erode = (p, rho) => morph(p, rho, -1);
const floor0 = p => ({ ...p, v: p.v.map(x => x > 0 ? x : 0) });
export const close = (p, rho) => floor0(erode(dilate(p, rho), rho));
export const open = (p, rho) => floor0(dilate(erode(p, rho), rho));

// The regular profile: notches and concave corners filled to `fillet`, convex
// corners rounded to `round`. Opening may only shave sampling error off a
// contributor (every inflated card is round with radius r + m >= `round`, and
// so is every block corner), so the result is kept at or above the raw profile:
// the margin then holds exactly at every sample.
export function regularize(p, { fillet, round = fillet }) {
  const o = open(close(p, fillet), round);
  return { ...o, v: o.v.map((x, i) => Math.max(x, p.v[i])) };
}

// ---- one side, from its contributors ---------------------------------------
// contributors: in.gnu6 matter pieces in side coordinates, or arrays of them
// (cardsContributor gives one per card); combined by max and regularised by the
// vendored law. The samples cover the contributors plus two radii each side.
export function sideProfile(contributors, { fillet, round = fillet, len = Infinity }) {
  const live = contributors.flat().filter(Boolean);
  if (!live.length) return null;
  const spans = live.map(c => pieceSpan(c, 0));
  const pad = 2 * Math.max(fillet, round) + 1.5;
  const u0 = Math.max(0, Math.min(...spans.map(s => s[0])) - pad);
  const u1 = Math.min(len, Math.max(...spans.map(s => s[1])) + pad);
  if (!(u1 > u0)) return null;
  const side = sampleSide(live, { u0, u1 }, 0, 1.5, 0);
  const raw = { u0, step: side.step, v: Float64Array.from(side.points) };
  const v = { u0, step: side.step, v: Float64Array.from(matterRegularize(side.points, { fillet, round, step: side.step, keepRaw: true })) };
  return { raw, v, H: u => valueAt(v, u), lo: u0, hi: u1 };
}

// The Deck's cards, one matter card each, inflated by the margin m here (a
// card inflated by m is the card { a + m, b + m, r + m }: the same inner
// rectangle, a disc m wider), so every piece reaches the side with no margin
// left to add. No smoothing and no feet: the regularisation makes both.
export function cardsContributor(cards, m) {
  if (!cards.length) return null;
  return cards.map(c => ({ kind: 'card', u: c.u, v: c.v, a: c.a + m, b: c.b + m, r: Math.min(c.r, c.a, c.b) + m, th: c.th }));
}
// A flat-topped extrusion [a, b] reaching `top` (sheet, panel, envelope,
// popover), its top corners rounded by rc: a rounded matter box. Contract of
// every contributor: it is already round at the shape's `round` radius, with a
// sampling step to spare (rc >= round + step), so neither the regularisation
// nor the check, which see it through the samples, find a corner sharper than
// `round`.
export function blockContributor({ a, b, top, rc }) {
  return { u0: a, u1: b, edge: top, round: Math.max(0, rc) };
}
// A band of depth d along the whole side [0, len] (the Bar's thickness): a
// square matter box.
export function bandContributor(len, d) {
  return { u0: 0, u1: len, edge: d };
}

// ---- checks -----------------------------------------------------------------
// Regular: closing and opening leave the profile unchanged, within one sample
// step (a corner exactly at the radius deviates by about a pixel when sampled;
// a sharp corner by r(√2 − 1), 3.3 px at r = 8). A
// failure names where: a notch (closing raised it) or a spike (opening cut it).
export function regularityErrors(p, { fillet, round = fillet, eps = p.step }) {
  const c = close(p, fillet), o = open(p, round);
  const worst = (diff, what) => {
    let best = -1, d = eps;
    for (let i = 0; i < p.v.length; i++) { const x = diff(i); if (x > d) { d = x; best = i; } }
    return best < 0 ? [] : [`${what} at u=${(p.u0 + best * p.step).toFixed(1)} (${d.toFixed(1)} px)`];
  };
  return [
    ...worst(i => c.v[i] - p.v[i], 'notch or sharp concave corner'),
    ...worst(i => p.v[i] - o.v[i], 'spike or sharp convex corner'),
  ];
}

// Margin: the contour stays at least m above every card. The tolerance grows
// with the card's slope at u: between two samples a steep flank is linear.
export function marginErrors(p, cards, m, eps = 0.75) {
  const errors = [];
  for (const card of cards) {
    const [a, b] = inflatedSpan(card, m);
    for (let u = a; u <= b; u += p.step / 2) {
      const need = inflatedTop(card, m, u);
      const slope = Math.abs(inflatedTop(card, m, u + p.step) - inflatedTop(card, m, u - p.step));
      if (!(need > -Infinity) || valueAt(p, u) >= need - eps - (Number.isFinite(slope) ? slope : 0)) continue;
      // at the very ends of a card its flank is vertical: there the margin is
      // the true distance from the contour to the card, not a vertical gap
      if (Math.min(u - a, b - u) < p.step && cardDistance(card, u, valueAt(p, u)) >= m - eps) continue;
      errors.push(`margin broken over a card at u=${u.toFixed(1)}`);
      break;
    }
  }
  return errors;
}

// Containment: a content box { a, b, top } (side coordinates) lies under the
// contour with `pad` to spare.
export function containErrors(p, box, pad = 0, eps = 0.75) {
  for (let u = box.a; u <= box.b; u += p.step)
    if (valueAt(p, u) < box.top + pad - eps) return [`content pokes out at u=${u.toFixed(1)}`];
  return [];
}
