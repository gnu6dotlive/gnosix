// Motion contracts, hardened (review v3 · 01, defects 4, 5, 6, 8).
//
// A contract declares one movement between two places by its two ends: path,
// face change, duration, reduced-motion behaviour. It never fades. v3 changes:
//  - the registry refuses a second contract for the same ends (v2 silently
//    replaced one: a held window dropped in the void flipped instead of folding);
//    settings go through overrides, never through a redefinition;
//  - a held window and a held card are two places (held.window, held.card);
//  - the face is a continuous phase φ (0° = first face up, 180° = second face
//    up, edge-on at 90°): a takeover keeps the rect, φ and the face, and always
//    lands flat;
//  - a flight holds its entity and output ids, never a global: carrying it to
//    another output is a translation of its own state;
//  - a flight starts from the rect as drawn (scale included).
// Pure: no DOM.

export const PLACES = Object.freeze([
  'desktop.window', 'deck.hand.card', 'deck.stash.card', 'deck.module.token',
  'appstack.card', 'bar.ws', 'discard', 'surface.panel', 'held.card', 'held.window',
  // the layout of a workspace: the windows already there, sliding to their new tiles
  'desktop.layout',
  // the Bar's envelope, from one module to the next (Q-32)
  'bar.envelope',
]);
// the layout motions: each has its own row in Mouvements (a duration), not
// a flight's (path, turn)
export const LAYOUT_PLACES = ['desktop.layout', 'bar.envelope'];
export const flightContracts = reg => [...reg.contracts.values()].filter(c => !LAYOUT_PLACES.includes(c.from));
export const TURNS = ['none', 'flipX', 'flipY', 'fold'];
export const PATHS = ['straight', 'arc'];
export const EASES = {
  linear: p => p,
  standard: p => (p < 0.5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2),
  out: p => 1 - Math.pow(1 - p, 3),
  in: p => p * p * p,
};
const BASE = { path: 'straight', arc: 0, turn: 'none', turnAt: 0.5, dur: 300, ease: 'standard', reduced: 'snap', props: ['x', 'y', 'w', 'h', 'rot', 'turn'] };
const ALLOWED_PROPS = new Set(['x', 'y', 'w', 'h', 'rot', 'turn', 'clip', 'scale']);

const placeOk = p => p === '*' || PLACES.includes(p) || (p.endsWith('.*') && PLACES.some(x => x.startsWith(p.slice(0, -1))));
export const contractKey = (from, to) => `${from}->${to}`;

export function checkContract(c) {
  const bad = [];
  if (!c || typeof c !== 'object') return ['not an object'];
  if (!c.from || !c.to) bad.push('needs from and to');
  else { if (!placeOk(c.from)) bad.push(`place "${c.from}" unknown`); if (!placeOk(c.to)) bad.push(`place "${c.to}" unknown`); }
  if (!(c.dur > 0)) bad.push('dur must be > 0');
  if (!TURNS.includes(c.turn)) bad.push(`turn "${c.turn}" unknown`);
  if (!PATHS.includes(c.path)) bad.push(`path "${c.path}" unknown`);
  if (!(c.turnAt > 0 && c.turnAt < 1)) bad.push('turnAt must be in (0, 1)');
  if (!EASES[c.ease]) bad.push(`ease "${c.ease}" unknown`);
  if (!['snap', 'short'].includes(c.reduced)) bad.push(`reduced "${c.reduced}" unknown`);
  for (const p of c.props || []) if (!ALLOWED_PROPS.has(p)) bad.push(`prop "${p}" is not a transition (no fades)`);
  return bad;
}

export const createRegistry = () => ({ contracts: new Map() });

// Declare a contract. A broken one, or a second one for the same ends, throws
// when it is written, not when it plays.
export function defineContract(reg, spec) {
  const c = Object.freeze({ ...BASE, ...spec });
  const bad = checkContract(c);
  const key = contractKey(c.from, c.to);
  if (reg.contracts.has(key)) bad.push('already declared (use overrides to change it)');
  if (bad.length) throw new Error(`motion contract ${key}: ${bad.join('; ')}`);
  reg.contracts.set(key, c);
  return c;
}

const matches = (pattern, place) => pattern === '*' || pattern === place || (pattern.endsWith('.*') && place.startsWith(pattern.slice(0, -1)));
const specificity = p => (p === '*' ? 0 : p.endsWith('.*') ? p.split('.').length : 100);

// The most specific contract wins; the operator's overrides (per key) are laid
// on top, and refused whole if they break it.
export function resolveContract(reg, from, to, overrides = {}) {
  let best = null, score = -1;
  for (const c of reg.contracts.values()) {
    if (!matches(c.from, from) || !matches(c.to, to)) continue;
    const s = specificity(c.from) + specificity(c.to);
    if (s > score) { best = c; score = s; }
  }
  if (!best) return null;
  const o = overrides[contractKey(best.from, best.to)];
  if (!o) return best;
  const c = { ...best, ...o, from: best.from, to: best.to };
  return checkContract(c).length ? best : c;
}

export function reducedContract(c) {
  if (c.reduced === 'snap') return null;
  return { ...c, dur: Math.max(60, c.dur / 3), turn: 'none', path: 'straight', arc: 0 };
}

// ---- flights -----------------------------------------------------------------
const mix = (a, b, t) => a + (b - a) * t;
const centre = r => [r.x + r.w / 2, r.y + r.h / 2];

// The rect of an element as drawn: its layout size scaled about its centre
// (defect 8: centring the unscaled size made the flight start off the card).
export function drawnRect(cx, cy, w, h, scale = 1, rot = 0) {
  return { x: cx - w * scale / 2, y: cy - h * scale / 2, w: w * scale, h: h * scale, rot };
}

// The face at phase φ: which face is up and the visible turn angle (−90..90).
export function faceAt(phi) {
  return phi < 90 ? { face: 0, turn: phi } : { face: 1, turn: phi - 180 };
}

// A flight: one object, from a pose to a target that may move (to() is read
// every step). `phi0` is where its face starts, `phi1` where it lands
// (0 or 180, flat). `entity` and `output` are ids: the flight's own references.
export function createFlight(c, { from, to, entity, output, t0 = 0, phi0 = 0, phi1 }) {
  if (phi1 === undefined) phi1 = c.turn === 'none' ? (phi0 < 90 ? 0 : 180) : (phi0 < 90 ? 180 : 0);
  return { c, src: { ...from }, to, entity, output, t0, phi0, phi1, last: { ...from, phi: phi0 } };
}

// The flight's pose at time t: rect, rotation, phase, visible face and turn.
export function stepFlight(F, t) {
  const p = Math.min(1, Math.max(0, (t - F.t0) / F.c.dur));
  const e = EASES[F.c.ease](p);
  const to = (typeof F.to === 'function' ? F.to() : F.to) || F.lastTo || F.src;
  F.lastTo = to;
  const [fx, fy] = centre(F.src), [tx, ty] = centre(to);
  let cx = mix(fx, tx, e), cy = mix(fy, ty, e);
  if (F.c.path === 'arc' && F.c.arc) {
    const dx = tx - fx, dy = ty - fy, len = Math.hypot(dx, dy) || 1, bow = Math.sin(Math.PI * e) * F.c.arc;
    cx += (-dy / len) * bow; cy += (dx / len) * bow;
  }
  const w = mix(F.src.w, to.w, e), h = mix(F.src.h, to.h, e);
  const rot = mix(F.src.rot || 0, to.rot || 0, e);
  // the phase follows the contract's turnAt when it is a whole turn, linearly otherwise
  let phi;
  if (F.phi0 === 0 && F.phi1 === 180) phi = e < F.c.turnAt ? 90 * e / F.c.turnAt : 90 + 90 * (e - F.c.turnAt) / (1 - F.c.turnAt);
  else if (F.phi0 === 180 && F.phi1 === 0) phi = e < 1 - F.c.turnAt ? 180 - 90 * e / (1 - F.c.turnAt) : 90 - 90 * (e - (1 - F.c.turnAt)) / F.c.turnAt;
  else phi = mix(F.phi0, F.phi1, e);
  const { face, turn } = faceAt(phi);
  F.last = { x: cx - w / 2, y: cy - h / 2, w, h, rot, phi, face, turn, p, done: p >= 1 };
  return F.last;
}

// A new flight for the same object takes over from where the old one is: its
// rect, its rotation and its face phase. It lands flat on the face its target
// shows (`landFace`: 0 the first face, 1 the second).
export function takeover(old, c, { to, t, landFace }) {
  const at = old.last;
  return createFlight(c, {
    from: { x: at.x, y: at.y, w: at.w, h: at.h, rot: at.rot }, to,
    entity: old.entity, output: old.output, t0: t,
    phi0: at.phi ?? old.phi0, phi1: landFace === undefined ? undefined : landFace ? 180 : 0,
  });
}

// Carry a flight to another output: its own pose and target move by the
// outputs' offset (dx, dy); no global is read.
export function carryFlight(F, output, dx, dy) {
  const shift = r => r && { ...r, x: r.x - dx, y: r.y - dy };
  const to = F.to;
  return {
    ...F, output,
    src: shift(F.src), last: shift(F.last), lastTo: shift(F.lastTo),
    to: typeof to === 'function' ? () => shift(to()) : shift(to),
  };
}

// The shell's default contracts.
export function defaultContracts(reg = createRegistry()) {
  defineContract(reg, { from: 'desktop.window', to: 'deck.stash.card', turn: 'fold', turnAt: 0.55, dur: 340, path: 'arc', arc: 40 });
  defineContract(reg, { from: 'deck.stash.card', to: 'desktop.window', turn: 'fold', turnAt: 0.45, dur: 340, path: 'arc', arc: -40 });
  defineContract(reg, { from: 'desktop.window', to: 'held.window', turn: 'fold', turnAt: 0.5, dur: 260, ease: 'out' });
  defineContract(reg, { from: 'desktop.window', to: 'held.card', turn: 'fold', turnAt: 0.5, dur: 260, ease: 'out' });
  defineContract(reg, { from: 'held.window', to: 'desktop.window', turn: 'fold', turnAt: 0.5, dur: 300 });
  defineContract(reg, { from: 'held.window', to: 'deck.stash.card', dur: 260, ease: 'out', props: ['x', 'y', 'w', 'h', 'rot'] });
  defineContract(reg, { from: 'deck.*', to: 'desktop.window', turn: 'flipY', turnAt: 0.45, dur: 320 });
  defineContract(reg, { from: 'appstack.card', to: 'desktop.window', turn: 'flipY', turnAt: 0.45, dur: 320 });
  defineContract(reg, { from: 'held.card', to: 'desktop.window', turn: 'flipY', turnAt: 0.45, dur: 300 });
  defineContract(reg, { from: 'held.card', to: 'bar.ws', dur: 260, path: 'arc', arc: 30, ease: 'in', props: ['x', 'y', 'w', 'h', 'rot'] });
  defineContract(reg, { from: 'held.card', to: 'deck.*', dur: 240, ease: 'out', props: ['x', 'y', 'w', 'h', 'rot'] });
  // a layout motion, not an object's flight (Q-09 A, tranche 8m): when a card
  // launches, the windows already on the workspace slide to their new tiles,
  // and have arrived before the card lands
  defineContract(reg, { from: 'desktop.layout', to: 'desktop.layout', dur: 140, ease: 'out', props: ['x', 'y', 'w', 'h'] });
  // the envelope gliding from one module to the next (Q-32): its frame, place
  // and size, and its content passing on a strip, at one tempo
  defineContract(reg, { from: 'bar.envelope', to: 'bar.envelope', dur: 140, ease: 'out', props: ['x', 'y', 'w', 'h'] });
  defineContract(reg, { from: '*', to: '*', dur: 260, props: ['x', 'y', 'w', 'h', 'rot'] });
  return reg;
}

// ---- the layout motion (tranche 8m) ----
// How long the retile of a launch lasts: the setting (or the contract's), never
// longer than the landing's flight less a margin, so the windows already there
// are in place before the card touches down. 0 is a jump.
export const RETILE_MARGIN = 40;
export function retileDuration(layout, landing, ms = layout.dur) {
  return Math.max(0, Math.min(ms, landing.dur - RETILE_MARGIN));
}
// A window's rect, elapsed ms into a retile from `from` to `to`.
export function retileRect(from, to, c, dur, elapsed) {
  if (!from || !(dur > 0) || elapsed >= dur) return to;
  const e = EASES[c.ease](Math.max(0, elapsed) / dur), mix = (a, b) => a + (b - a) * e;
  return { ...to, x: mix(from.x, to.x), y: mix(from.y, to.y), w: mix(from.w, to.w), h: mix(from.h, to.h) };
}

