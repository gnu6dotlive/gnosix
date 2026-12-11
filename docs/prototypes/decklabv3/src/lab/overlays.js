// The lab's drawings over an output (9a, the v2's 09-frame.js guidesFrame):
// geometry guides, the margin's heat, the focus graph. Pure: they draw the
// numbers the view and the live checks already have (the frame, the work
// area, the cards, the one profile, the keyboard model), never their own.
import { cardDistance, inflatedSpan, toScreen } from '../topology/material.js';

export const DRAWINGS = ['guides', 'heat', 'graph'];
const f1 = x => x.toFixed(1);

// A card's outline inflated by the margin m: n points at distance m from the
// card (a bisection along each ray from its centre), in side coordinates.
export function inflatedOutline(card, m, n = 32) {
  const pts = [];
  for (let i = 0; i < n; i++) {
    const an = i / n * Math.PI * 2, ca = Math.cos(an), sa = Math.sin(an);
    let lo = 0, hi = card.a + card.b + 2 * m;
    for (let it = 0; it < 24; it++) { const mid = (lo + hi) / 2; if (cardDistance(card, card.u + ca * mid, card.v + sa * mid) < m) lo = mid; else hi = mid; }
    pts.push([card.u + ca * lo, card.v + sa * lo]);
  }
  return pts;
}

// The heat of the margin: the contour over the cards, each point sorted by
// its distance to the nearest card against m (bad: under it, as the check
// measures, eps 0.75; near: within 6 px over it; ok). worst is the shortest.
export function heatPoints(H, cards, m, step = 3, eps = 0.75) {
  if (!cards.length) return { points: [], worst: null };
  const spans = cards.map(c => inflatedSpan(c, m));
  const lo = Math.min(...spans.map(s => s[0])), hi = Math.max(...spans.map(s => s[1]));
  const points = [];
  let worst = Infinity;
  for (let u = lo; u <= hi; u += step) {
    const v = H(u);
    let d = Infinity;
    for (const c of cards) d = Math.min(d, cardDistance(c, u, v));
    if (!Number.isFinite(d)) continue;
    worst = Math.min(worst, d);
    points.push({ u, v, d, cls: d < m - eps ? 'bad' : d < m + 6 ? 'near' : 'ok' });
  }
  return { points, worst: Number.isFinite(worst) ? worst : null };
}

// guides: the frame inside its reservations (R), the windows' work area,
// each card's margin outline (F: the Deck side's frame, to the screen)
export function guidesSVG({ R, area, cards = [], F, m }) {
  let s = `<rect class="g-frame" x="${R.x0}" y="${R.y0}" width="${R.x1 - R.x0}" height="${R.y1 - R.y0}"/>`;
  if (area) s += `<rect class="g-area" x="${area.x}" y="${area.y}" width="${area.w}" height="${area.h}"/>`;
  if (F) for (const c of cards) s += `<polygon class="g-card" points="${inflatedOutline(c, m).map(([u, v]) => toScreen(F, u, v).map(f1).join(',')).join(' ')}"/>`;
  return s;
}

// heat: the points, and the shortest distance written in the frame's corner
export function heatSVG({ H, cards = [], F, m, R, label }) {
  if (!H || !F) return '';
  const { points, worst } = heatPoints(H, cards, m);
  let s = points.map(p => { const [x, y] = toScreen(F, p.u, p.v); return `<circle class="h-${p.cls}" cx="${f1(x)}" cy="${f1(y)}" r="2.2"/>`; }).join('');
  // the shortest margin, written just outside where the contour starts (by
  // the Deck, not over a window's title); in the frame's corner without one
  if (worst != null) {
    const p0 = points[0], [x, y] = p0 ? toScreen(F, p0.u, p0.v + 24) : [R.x0 + 30, R.y0 + 40];
    s += `<text x="${f1(x)}" y="${f1(y)}">${label(worst.toFixed(2), m)}</text>`;
  }
  return s;
}

// the focus graph: every place the keyboard can go here, faint; from the
// one that has it, an arrow to where each arrow key leads
export const ARROWS = { ArrowLeft: '←', ArrowRight: '→', ArrowUp: '↑', ArrowDown: '↓' };
export function graphSVG({ nodes = [], from, to = {} }) {
  let s = nodes.map(r => `<rect class="f-node" x="${f1(r.x)}" y="${f1(r.y)}" width="${f1(r.w)}" height="${f1(r.h)}"/>`).join('');
  if (!from) return s;
  s += `<rect class="f-from" x="${f1(from.x)}" y="${f1(from.y)}" width="${f1(from.w)}" height="${f1(from.h)}"/>`;
  const c0 = [from.x + from.w / 2, from.y + from.h / 2];
  for (const [k, r] of Object.entries(to)) {
    const c1 = [r.x + r.w / 2, r.y + r.h / 2], L = Math.hypot(c1[0] - c0[0], c1[1] - c0[1]);
    if (L < 1) continue;
    const ux = (c1[0] - c0[0]) / L, uy = (c1[1] - c0[1]) / L, tip = [c1[0] - ux * 4, c1[1] - uy * 4];
    // the head: a triangle drawn, not a marker (one id per document)
    const hb = [tip[0] - ux * 10, tip[1] - uy * 10], hp = [-uy * 5, ux * 5];
    s += `<line class="f-edge" x1="${f1(c0[0])}" y1="${f1(c0[1])}" x2="${f1(hb[0])}" y2="${f1(hb[1])}"/>`
      + `<path class="f-head" d="M${f1(tip[0])} ${f1(tip[1])} L${f1(hb[0] + hp[0])} ${f1(hb[1] + hp[1])} L${f1(hb[0] - hp[0])} ${f1(hb[1] - hp[1])} Z"/>`
      + `<text class="f-key" x="${f1((c0[0] + c1[0]) / 2 + 6)}" y="${f1((c0[1] + c1[1]) / 2 - 6)}">${ARROWS[k] || k}</text>`;
  }
  return s;
}
