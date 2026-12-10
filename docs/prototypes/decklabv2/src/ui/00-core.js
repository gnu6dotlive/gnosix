// decklabv2 — UI layer. The files in src/ui are concatenated in name order by
// build.py after the pure modules, inside one block scope: they share their
// top-level names on purpose, and none of them is an ES module.

const GAP = 8, SEP = 1, LABEL_PAD = 12;
// The outputs (monitors) of the lab, see 10b-outputs.js. The code that draws
// runs on one output at a time (OUT): W and H are its size, and $ looks inside
// its root first; a node outside every output (the inspector) is found too.
let W = 1920, H = 1080;
let OUT = null, FOCUSED = null;
const OUTS = [];
const $ = s => {
  if (OUT) { if (OUT.root.matches(s)) return OUT.root; const e = OUT.root.querySelector(s); if (e) return e; }
  const e = document.querySelector(s);
  return e && !e.closest('[data-out]') ? e : null;
};
const $$ = s => [...(OUT ? OUT.root : document).querySelectorAll(s)];
const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const ico = (n, sz, col = 'currentColor', sw = 2) =>
  `<svg width="${sz}" height="${sz}" viewBox="0 0 24 24" fill="none" stroke="${col}" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${ICONS[n] || ICONS['app-window']}"/></svg>`;
const now = () => performance.now();

/* ---------- parameters (the inspector edits these; names follow the scene) ---------- */
const DEFAULTS = {
  lang: 'fr',
  // frame and Bar
  barEdge: 'left', barThick: 44, frame: 10, rounding: 25,
  // BAR-03A, as the shell ships it: the Bar hides and comes out when the cursor
  // reaches its edge, over the windows unless it reserves its space
  barReveal: 'hover', barRevealReserves: false, barHideMs: 450,
  // the Bar's module panels: one envelope whose content changes (B, default),
  // one panel per module (A, the shell today); opened on hover or by a click
  barPanels: 'envelope', barPanelOpen: 'hover', barPanelDwellMs: 180,
  // the dictation bubble's form (DICTATION-UX-02): follows the pointer, on the microphone card, or in a corner
  dictationBubble: 'pointer',
  // material (P1: inflated envelope)
  margin: 6, smooth: 8, pad: 10, shoulder: 24, tint: 'graphite', opacity: .82, blur: 22, edgeLight: .5, heat: false,
  // Deck
  deckEdge: 'auto', hides: false, reserveDeck: false, cardForm: 'playing', cardFace: 'ivory', cardSize: 48,
  composition: 'row', moduleForm: 'tokens', stashForm: 'pile', stashCap: 4, stashBadge: true, stashSpreadHover: true, motion: {}, arc: .6, maxRot: 9, centerLift: 12, magnify: 1.5, reach: 2.5, tempo: 1, tab: 26,
  // card gesture
  holdMs: 180, winHoldMs: 520, slop: 6, breakout: 60, discardDwellMs: 700, tilt: .6, flightMs: 460, flip: true,
  // windows (Hyprland)
  // (the Hyprland options themselves are in 00b-wmopts.js: one table drives them)
  activeA: '#c2c1ff', activeB: '#f5b2e0', gradAngle: 45, inactiveBorder: '#3a3942',
  // focus: the cursor first, the keyboard when the mouse rests
  shellInGraph: true, shellRing: true, cursorScope: 'all', retakePx: 8, fieldHold: true,
  // the Bar's popovers: fuse with the frame's corner when they start near it
  cornerSnap: true, cornerSnapPx: 40,
  // session button: the Gnosix cube, animated open/closed
  logoAnim: 'lid',
  // surfaces: close policy per surface (decision: defaults ++, nothing captures the pointer)
  pol_appstack: 'persist', pol_controls: 'persist', pol_settings: 'persist',
  pol_sheet: 'idle', pol_sheetMs: 3000, pol_tab: 'leave', pol_bar: 'leave', pol_barMs: 400,
  // lab
  labMod: 'ALT', reduced: false,
  // a second output beside the first: off, or its form, and its side
  screen2: 'portrait', screen2Side: 'right', closeOnGrab: true, guides: false, graph: false,
};
const PRESETS = [
  { id: 'current', p: {} },
  { id: 'tiles', p: { cardForm: 'tile', margin: 4, smooth: 0 } },
  { id: 'fan', p: { composition: 'fan', arc: .7, maxRot: 10, centerLift: 14 } },
  { id: 'tarot', p: { cardForm: 'tarot', cardSize: 44, composition: 'fan', arc: .5, maxRot: 6, magnify: 1.35 } },
  { id: 'master', p: { layout: 'master', orientation: 'center', followMouse: 2, dimInactive: true } },
  { id: 'topbar', p: { barEdge: 'top', deckEdge: 'bottom', cardFace: 'dark' } },
];
const STORE = 'decklabv2';
let P;
let storedPrefs = {};
try { storedPrefs = JSON.parse(localStorage.getItem(STORE) || '{}'); } catch (e) {}
P = { ...DEFAULTS, ...storedPrefs };
// Reduced motion follows the OS until the operator sets the toggle.
if (!('reduced' in storedPrefs) && typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches) P.reduced = true;
const saveP = () => { try { localStorage.setItem(STORE, JSON.stringify(P)); } catch (e) {} };
// a key missing from the dictionary shows as itself: the live checks list them
const I18N_MISS = new Set();
const t = (k, vars) => { const s = tr(P.lang, k, vars); if (s === k) I18N_MISS.add(k); return s; };
const hasT = k => tr(P.lang, k) !== k;
const appName = a => a.name[P.lang] || a.name.fr;

/* ---------- geometry of the frame ---------- */
const OPP = { left: 'right', right: 'left', top: 'bottom', bottom: 'top' };
function deckEdge() {
  let e = P.deckEdge === 'auto' ? 'bottom' : P.deckEdge;
  if (e === P.barEdge) e = OPP[P.barEdge];
  return e;
}
// How far the Bar is out (0 hidden … 1 out). Always out unless shown on hover.
let barShow = new Spring(0);   // one per output
const barOut = () => (P.barReveal === 'hover' ? clamp(barShow.v, 0, 1) : 1);
// forWindows: the area the windows tile in. A Bar shown on hover overlays them
// (nothing reserved) unless it reserves its space, then it reserves at once.
function frameGeo(forWindows = false) {
  const ins = { left: P.frame, top: P.frame, right: P.frame, bottom: P.frame };
  const out = !forWindows ? barOut() : P.barReveal !== 'hover' ? 1 : P.barRevealReserves && barShow.t > .5 ? 1 : 0;
  ins[P.barEdge] = P.frame + (P.barThick - P.frame) * out;
  const R = { x0: ins.left, y0: ins.top, x1: W - ins.right, y1: H - ins.bottom };
  const r = Math.min(P.rounding, (R.x1 - R.x0) / 2, (R.y1 - R.y0) / 2);
  const de = deckEdge();
  return { R, ins, r, de, F: sideFrame(R, de), BF: sideFrame(R, P.barEdge), vert: de === 'left' || de === 'right' };
}
function cardDims() {
  const c = P.cardSize, f = P.cardForm;
  return f === 'tile' ? [c, c] : f === 'playing' ? [c, Math.round(c * 1.4)] : [c, Math.round(c * 1.75)];
}

/* ---------- the desktop's state ---------- */
function newFocus() { return { keyboard: null, pointer: null, by: 'ptr', kbAt: null, lastHover: null }; }
const S = {
  wm: null,
  hand: ['files', 'terminal', 'code', 'firefox', 'joker:macro.focus-mode'],   // armed cards (le jeu: la main)
  handLocal: {},       // screen → keys armed on that screen only (J10)
  screen: 'main',      // the output being drawn: J10's local cards are keyed by it
  armMode: {},         // key → 'join' | 'launch' (decision J1; default join)
  modules: MODULE_CARDS.map(m => m.id),
  reg: defaultRegistry(),
  conf: '',            // the simulated ~/.config/hypr files (user part + gnosix block)
  receipts: [],        // apply receipts
  notifications: [],
  toasts: [],
  mic: false,
  volume: 62, brightness: 80, muted: false, wifi: true, bt: true, dnd: false,
  playing: true,
  locked: false,
  superLatch: false,
  query: '', cat: 'all',
  controlsTab: 'binds',
  settingsTab: 'deck',
  recording: null,     // bind being recorded
  focus: newFocus(),   // the keyboard focus of the output being drawn (one per output)
  termText: {},        // window id → typed text
};
let pointer = null;    // [x, y] on the output being drawn, or null when the cursor is elsewhere
let scale = 1;
