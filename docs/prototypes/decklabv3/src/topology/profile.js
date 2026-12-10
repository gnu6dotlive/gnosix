// The one shape (review v3 · 04, axis 1). Every contributor on a side — the
// Deck's inflated cards, its extrusions, the Bar's popovers — is combined into
// one sampled profile v(u), then regularised by morphology with a disc:
//   closing (dilate, then erode) by the fillet radius fills every notch
//     narrower than a fillet and rounds every concave corner to that radius;
//   opening (erode, then dilate) by the round radius rounds every convex corner.
// A regular profile is one both operations leave unchanged: that is the check.
// Nothing is placed "by hand" between two tiers any more.

import { inflatedTop, inflatedSpan, cardDistance } from './material.js';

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
// contributors: [{ H(u), lo, hi }] in side coordinates; combined by max, then
// regularised. The samples cover the contributors plus two radii each side.
export function sideProfile(contributors, { fillet, round = fillet, step = 1.5, len = Infinity }) {
  const live = contributors.filter(Boolean);
  if (!live.length) return null;
  const pad = 2 * Math.max(fillet, round) + step;
  const u0 = Math.max(0, Math.min(...live.map(c => c.lo)) - pad);
  const u1 = Math.min(len, Math.max(...live.map(c => c.hi)) + pad);
  const raw = sample(u => { let h = 0; for (const c of live) h = Math.max(h, c.H(u)); return h; }, u0, u1, step);
  const v = regularize(raw, { fillet, round });
  return { raw, v, H: u => valueAt(v, u), lo: u0, hi: u1 };
}

// The Deck's cards as one contributor: the highest inflated top over u. No
// smoothing and no feet here: the regularisation makes both.
export function cardsContributor(cards, m) {
  if (!cards.length) return null;
  const spans = cards.map(c => inflatedSpan(c, m));
  return {
    lo: Math.min(...spans.map(s => s[0])), hi: Math.max(...spans.map(s => s[1])),
    H: u => { let h = 0; for (let i = 0; i < cards.length; i++) if (u >= spans[i][0] && u <= spans[i][1]) h = Math.max(h, inflatedTop(cards[i], m, u)); return h; },
  };
}
// A flat-topped extrusion [a, b] reaching `top` (sheet, panel, envelope,
// popover), its top corners rounded by rc. Contract of every contributor: it is
// already round at the shape's `round` radius, with a sampling step to spare
// (rc >= round + step), so neither the regularisation nor the check, which
// see it through the samples, find a corner sharper than `round`.
export function blockContributor({ a, b, top, rc }) {
  const r = Math.max(0, Math.min(rc, (b - a) / 2, top));
  return {
    lo: a, hi: b,
    H: u => {
      const din = Math.min(u - a, b - u);
      if (din < 0) return 0;
      if (din >= r) return top;
      return top - r + Math.sqrt(r * r - (r - din) ** 2);
    },
  };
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
