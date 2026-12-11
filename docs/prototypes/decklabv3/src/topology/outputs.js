// Outputs and reservations (TOPO-01). An output is a value, passed to whatever
// works on it: no per-output globals swapped in and out (review v3 · 01, the
// root of eight defects). Reservations are declared by entities and resolved
// per output into the frame's insets and the windows' work area.

import { DEFAULT_METRICS, BORDER_THICKNESS, opposite } from './rail.js';

export function createOutput({ id, desc = id, rect, scale = 1, rail = 'left', metrics = DEFAULT_METRICS, ws = 1 }) {
  return { id, desc, rect: { ...rect }, scale, rail, metrics: { ...metrics }, ws: { active: ws, previous: ws, special: false } };
}

// The second screen (8z, the v2's): none, or a portrait, landscape or QHD
// monitor, right or left of the main one, 48 px apart, centres level.
export const SCREEN2 = { portrait: [1080, 1920], landscape: [1920, 1080], qhd: [2560, 1440] };
export const SCREEN2_FORMS = ['off', 'portrait', 'landscape', 'qhd'];
export const SCREEN2_SIDES = ['right', 'left'];
export const OUT_GAP = 48;
export const SCREEN2_DESC = { portrait: 'Moniteur portrait', landscape: 'Moniteur paysage', qhd: 'Moniteur QHD' };
// the second output's rectangle beside a main one, or null when it is off
export function secondRect(form, side, main = { x: 0, y: 0, w: 1920, h: 1080 }) {
  const d = SCREEN2[form];
  if (!d) return null;
  const [w, h] = d;
  return { x: side === 'left' ? main.x - w - OUT_GAP : main.x + main.w + OUT_GAP, y: main.y + Math.round((main.h - h) / 2), w, h };
}

// What an entity reserves on its output: { edge, thickness } or null.
//   bar  — the rail's thickness on the rail's side, when it reserves (always
//          shown, or barRevealReserves); a hover Bar overlays the windows.
//   deck — its band on its edge, only when it reserves; by default it covers
//          the windows (occlusion), as in the shell.
//   any  — an explicit { reserves: { edge, thickness } }.
export function reservationOf(e, output) {
  if (!e.reserves) return null;
  if (e.kind === 'bar') return { edge: output.rail, thickness: output.metrics.thickness };
  if (typeof e.reserves === 'object') return { edge: e.reserves.edge, thickness: e.reserves.thickness };
  return null;
}

// The frame of one output: insets (border plus every reservation on each edge),
// the work area the windows tile in, and where an edge drawer goes.
// (the frame's thickness is the output's, metrics.border, a setting; the
// shell's BORDER_THICKNESS by default)
export function resolveFrame(output, entities, border = output.metrics?.border ?? BORDER_THICKNESS) {
  const ins = { left: border, top: border, right: border, bottom: border };
  const reservations = [];
  for (const e of Object.values(entities)) {
    if (e.output !== output.id) continue;
    const r = reservationOf(e, output);
    if (!r) continue;
    reservations.push({ id: e.id, ...r });
    // the first reservation on an edge replaces its border; more add up
    ins[r.edge] = (ins[r.edge] === border ? 0 : ins[r.edge]) + r.thickness;
  }
  const { x, y, w, h } = output.rect;
  const workArea = { x: x + ins.left, y: y + ins.top, w: Math.max(1, w - ins.left - ins.right), h: Math.max(1, h - ins.top - ins.bottom) };
  return {
    output: output.id, insets: ins, workArea, reservations,
    // a drawer whose edge the rail takes moves to the opposite edge
    drawerEdge: edge => edge === output.rail ? opposite(edge) : edge,
  };
}
