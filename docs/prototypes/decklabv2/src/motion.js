// Motion contracts: every movement of an object between two places of the
// shell is declared once, by its two ends, and played by one runtime.
//
//   desktop.window -> deck.stash.card     a window folds into its card
//   deck.stash.card -> desktop.window     the card unfolds into the window
//
// A contract says how the object travels (path), how it changes face (turn),
// how long (dur, or a spring), what is hidden while it flies, what reduced
// motion does, and that it can be interrupted. It never says "fade": a
// state transforms into the next (position, size, rotation, clip), so a
// contract that animates opacity is refused.
//
// Pure: no DOM. The page resolves the rects and draws the faces.

export const PLACES = [
  'desktop.window', 'deck.hand.card', 'deck.stash.card', 'deck.module.token',
  'appstack.card', 'bar.ws', 'discard', 'surface.panel', 'held.card',
];

export const TURNS = ['none', 'flipX', 'flipY', 'fold'];
export const PATHS = ['straight', 'arc'];
export const EASES = {
  linear: p => p,
  standard: p => (p < .5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2),
  out: p => 1 - Math.pow(1 - p, 3),
  in: p => p * p * p,
};

const BASE = {
  path: 'straight', arc: 0, turn: 'none', turnAt: .5, dur: 300, ease: 'standard',
  hideFrom: true,     // the source is hidden from the first frame (one object, never two)
  hideTo: true,       // the target is hidden until the flight lands
  reduced: 'snap',    // 'snap' (no flight) or 'short' (a third of the time, no turn)
  interruptible: true,
  props: ['x', 'y', 'w', 'h', 'rot', 'turn'],
};

// What a contract may animate. Opacity is not a transition here.
const ALLOWED_PROPS = new Set(['x', 'y', 'w', 'h', 'rot', 'turn', 'clip', 'scale']);

export function contractKey(from, to) { return `${from}->${to}`; }

// A place pattern: exact ('deck.stash.card'), or with a trailing star ('deck.*', '*').
function matches(pattern, place) {
  if (pattern === '*' || pattern === place) return true;
  return pattern.endsWith('.*') && place.startsWith(pattern.slice(0, -1));
}
const specificity = p => (p === '*' ? 0 : p.endsWith('.*') ? p.split('.').length : 100);

// Returns the list of problems; empty means the contract holds.
export function checkContract(c) {
  const bad = [];
  if (!c || typeof c !== 'object') return ['not an object'];
  if (!c.from || !c.to) bad.push('needs from and to');
  if (!(c.dur > 0)) bad.push('dur must be > 0');
  if (!TURNS.includes(c.turn)) bad.push(`turn "${c.turn}" unknown`);
  if (!PATHS.includes(c.path)) bad.push(`path "${c.path}" unknown`);
  if (!(c.turnAt > 0 && c.turnAt < 1)) bad.push('turnAt must be in (0, 1)');
  if (!EASES[c.ease]) bad.push(`ease "${c.ease}" unknown`);
  if (!['snap', 'short'].includes(c.reduced)) bad.push(`reduced "${c.reduced}" unknown`);
  for (const p of c.props || []) if (!ALLOWED_PROPS.has(p)) bad.push(`prop "${p}" is not a transition (no fades)`);
  return bad;
}

export function createRegistry() { return { contracts: [] }; }

// Declare (or replace) a contract. Throws if it does not hold: a broken
// contract is caught when it is written, not when it plays.
export function defineContract(reg, spec) {
  const c = { ...BASE, ...spec };
  const bad = checkContract(c);
  if (bad.length) throw new Error(`motion contract ${contractKey(c.from, c.to)}: ${bad.join('; ')}`);
  reg.contracts = reg.contracts.filter(x => !(x.from === c.from && x.to === c.to));
  reg.contracts.push(c);
  return c;
}

// The contract for a move: the most specific match wins (exact beats a star),
// then any per-contract override (the operator's settings) is laid on top.
export function resolveContract(reg, from, to, overrides = {}) {
  let best = null, score = -1;
  for (const c of reg.contracts) {
    if (!matches(c.from, from) || !matches(c.to, to)) continue;
    const s = specificity(c.from) + specificity(c.to);
    if (s > score) { best = c; score = s; }
  }
  if (!best) return null;
  const o = overrides[contractKey(best.from, best.to)] || {};
  const c = { ...best, ...o, from: best.from, to: best.to };
  return checkContract(c).length ? best : c;
}

// What reduced motion leaves of a contract: null (snap) or a short, flat one.
export function reducedContract(c) {
  if (c.reduced === 'snap') return null;
  return { ...c, dur: Math.max(60, c.dur / 3), turn: 'none', path: 'straight', arc: 0 };
}

const mix = (a, b, t) => a + (b - a) * t;
const centre = r => [r.x + r.w / 2, r.y + r.h / 2];

// The flight at progress p in [0, 1]: the rect, the rotation, the turn angle
// and which face shows. Pure, so continuity is testable: the rect starts on
// `from` and ends on `to`, and the face changes only edge-on (turn = 90°),
// where neither face is visible — the swap is never seen.
export function flightAt(c, p, from, to) {
  p = Math.min(1, Math.max(0, p));
  const e = EASES[c.ease](p);
  const [fx, fy] = centre(from), [tx, ty] = centre(to);
  let cx = mix(fx, tx, e), cy = mix(fy, ty, e);
  if (c.path === 'arc' && c.arc) {
    // a bow perpendicular to the chord, highest at the middle
    const dx = tx - fx, dy = ty - fy, len = Math.hypot(dx, dy) || 1, bow = Math.sin(Math.PI * e) * c.arc;
    cx += (-dy / len) * bow; cy += (dx / len) * bow;
  }
  const w = mix(from.w, to.w, e), h = mix(from.h, to.h, e);
  const rot = mix(from.rot || 0, to.rot || 0, e);
  // without a turn the object keeps one face: a swap would be seen
  let turn = 0, face = 'from';
  if (c.turn !== 'none') {
    // 0° → 90° over [0, turnAt], then -90° → 0° over [turnAt, 1]: edge-on at the swap
    face = e < c.turnAt ? 'from' : 'to';
    turn = e < c.turnAt ? 90 * (e / c.turnAt) : -90 * (1 - (e - c.turnAt) / (1 - c.turnAt));
  }
  return { x: cx - w / 2, y: cy - h / 2, w, h, rot, turn: turn || 0, face, e };
}

// Interrupting a flight sends it back from where it is: the reverse flight
// starts at the current rect, so there is no jump, and takes the time that
// was already spent.
export function reverseFlight(c, p, from, to) {
  const at = flightAt(c, p, from, to);
  const back = { ...c, from: c.to, to: c.from, turnAt: 1 - c.turnAt, dur: Math.max(60, c.dur * p) };
  return { contract: back, from: { x: at.x, y: at.y, w: at.w, h: at.h, rot: at.rot }, to: { ...from } };
}

// The shell's default contracts. Every one can be overridden per key from the
// settings (duration, path, turn), and replaced or extended by a module.
export function defaultContracts(reg = createRegistry()) {
  defineContract(reg, { from: 'desktop.window', to: 'deck.stash.card', turn: 'fold', turnAt: .55, dur: 340, path: 'arc', arc: 40, ease: 'standard' });
  defineContract(reg, { from: 'deck.stash.card', to: 'desktop.window', turn: 'fold', turnAt: .45, dur: 340, path: 'arc', arc: -40, ease: 'standard' });
  defineContract(reg, { from: 'desktop.window', to: 'held.card', turn: 'fold', turnAt: .5, dur: 260, ease: 'out' });
  defineContract(reg, { from: 'held.card', to: 'desktop.window', turn: 'fold', turnAt: .5, dur: 300, ease: 'standard' });
  defineContract(reg, { from: 'deck.*', to: 'desktop.window', turn: 'flipY', turnAt: .45, dur: 320, ease: 'standard' });
  defineContract(reg, { from: 'appstack.card', to: 'desktop.window', turn: 'flipY', turnAt: .45, dur: 320 });
  defineContract(reg, { from: 'held.card', to: 'desktop.window', turn: 'flipY', turnAt: .45, dur: 300 });
  defineContract(reg, { from: 'held.card', to: 'bar.ws', dur: 260, path: 'arc', arc: 30, ease: 'in', props: ['x', 'y', 'w', 'h', 'rot'] });
  defineContract(reg, { from: 'held.card', to: 'deck.*', dur: 240, ease: 'out', props: ['x', 'y', 'w', 'h', 'rot'] });
  defineContract(reg, { from: '*', to: '*', dur: 260, ease: 'standard', props: ['x', 'y', 'w', 'h', 'rot'] });
  return reg;
}
