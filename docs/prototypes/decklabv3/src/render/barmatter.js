// 10 · M4: the Bar beyond the v2 (Q-40). Four tracks, each a setting, all of
// them matter of the rail's side, never a surface of their own:
//   bumps   — the module hovered or open swells the matter; its panel is born
//             out of the bump (the envelope's extrusion starts from it);
//   direct  — a drag along the status module sets the volume (Shift: the
//             brightness); the OSD is the module grown, a gauge in its bump;
//   buds    — the status module unfolds into its parts as buds of matter; the
//             panel gathers them, and divides into them when it closes;
//   drops   — the tray's apps hang as drops; a toast that leaves falls as a
//             drop into the notifications module, which swells as it takes it.
// Pure: no DOM. The view measures the modules and paints the faces.

import { blockContributor } from '../topology/profile.js';

export const BUMP = 12;
export const OSD_DEPTH = 46;
export const DROP = 14;
export const PULSE = 10;
export const PULSE_MS = 420;
export const BUD = 34;
export const BUD_GAP = 54;
export const BUD_DEPTH = 44;
// the status module's parts, as buds: [key, icon name, what it says]
export const BUD_PARTS = ['wifi', 'bt', 'sound', 'power'];

// how deep each module's bump wants to be. `feet`: [{ id, kind, module }];
// `on`: { bumps, direct, drops }; `hover`: the entity under the pointer;
// `open`: the entity whose panel is open; `osd`: the status module grows;
// `pulse`: { id: since } arrivals of a drop; `now` in ms.
export function bumpTargets(feet, { on = {}, hover = null, open = null, osd = null, pulse = {}, now = 0 } = {}) {
  const out = new Map();
  for (const f of feet) {
    let t = 0, round = false;
    if (on.bumps && (f.id === hover || f.id === open)) t = BUMP;
    if (on.drops && f.kind === 'trayitem') { t = Math.max(t, DROP); round = true; }
    const since = pulse[f.id];
    if (since != null && now - since < PULSE_MS) t = Math.max(t, BUMP + PULSE);
    if (osd && f.id === osd) t = OSD_DEPTH;
    out.set(f.id, { depth: t, round });
  }
  return out;
}

// a bump as matter: the module's span with a shoulder, `depth` past the band;
// a drop is round (its corners the half of its width)
export function bumpContributor({ u, half }, d, depth, round = false) {
  const w = round ? Math.max(12, half * 0.7) : half + 4;
  const rc = round ? Math.min(w, depth) : 10;
  return blockContributor({ a: u - w, b: u + w, top: d + depth, rc: Math.max(rc, 10) });
}

// where the buds stand: side by side around the module's centre, BUD_GAP
// apart (wide enough for the regularisation to leave each its own round),
// kept on the side with a corner and a fillet to spare
export function budSpots(u, len, { n = BUD_PARTS.length, size = BUD, gap = BUD_GAP, corner = 18, shoulder = 24 } = {}) {
  const span = n * size + (n - 1) * gap, lo = corner + shoulder, hi = len - corner - shoulder;
  let a = u - span / 2;
  if (a + span > hi) a = hi - span;
  if (a < lo) a = lo;
  return Array.from({ length: n }, (_, i) => { const c = a + size / 2 + i * (size + gap); return { a: c - size / 2, b: c + size / 2, depth: BUD_DEPTH }; });
}

// a drag along the module: px of travel to a level, clamped
export function dialLevel(start, travel, { perPx = 0.5, min = 0, max = 100 } = {}) {
  return Math.max(min, Math.min(max, Math.round(start + travel * perPx)));
}
// which way a drag goes once past the slop: along the rail (the dial) or
// across it (the module is carried)
export function dragAxis(dAlong, dAcross) {
  return Math.abs(dAlong) >= Math.abs(dAcross) ? 'along' : 'across';
}

// a drop on its way: first gathered where it was, round, then carried to the
// module that takes it
export function dropStages(from, to) {
  const mid = (from.a + from.b) / 2, w = Math.min(DROP, (from.b - from.a) / 2);
  return [{ a: mid - w, b: mid + w, depth: 2 * w }, { a: to.u - 10, b: to.u + 10, depth: 0 }];
}
