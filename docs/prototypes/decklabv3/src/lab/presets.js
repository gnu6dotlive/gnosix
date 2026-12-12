// The lab's presets (8s, Q-17): the v2's that still mean something here
// (Gnosix, Master, Bar en haut) and snapshots of v3 settings. A preset is
// the defaults plus its values, applied at once; it keeps the language, the
// reduced motion, « Ne pas déranger » and the user's lists (window rules,
// notification rules, hidden apps, the shortcut table, the outputs).
// Pure: the caller owns prefs, the wm and the scene.
import { BUBBLE_FORMS, POINTER_GAP } from '../render/dictation.js';
import { SCREEN2_FORMS, SCREEN2_SIDES } from '../topology/outputs.js';
import { LAB_MODS } from '../controls/controls.js';
import { PATHS, TURNS } from '../motion/motion.js';
import { EXTRUDE_STYLES, EXTRUDE_CONTENT } from '../render/extrude.js';
import { SPRINGS } from '../motion/spring.js';

// what a preset or a reset never touches
// (8z: the second screen is the outputs, a monitor plugged in, so it stays)
// (9a: the lab's Super and its drawings are the lab's own instruments, kept too)
export const KEPT_PREFS = ['lang', 'dnd', 'notifRules', 'hiddenApps', 'reducedMotion', 'screen2', 'screen2Side', 'labMod', 'guides', 'heat', 'graph'];
export const REDUCED_MOTION = ['system', 'always'];

export const PRESETS = [
  { id: 'gnosix', name: 'Gnosix', hint: 'les défauts' },
  { id: 'master', name: 'Master', hint: 'la maîtresse au centre, le survol, les inactives voilées', wm: { layout: 'master', orientation: 'center', followMouse: 2, dimInactive: true } },
  { id: 'topbar', name: 'Bar en haut', hint: 'la Bar au bord haut, faces sombres', rail: 'top', prefs: { cardFace: 'dark' } },
  { id: 'barAlways', name: 'Bar toujours là', hint: 'la Bar ne se cache pas', prefs: { barReveal: 'always' } },
  { id: 'stashPerApp', name: 'Cache par app', hint: 'une pile par app', prefs: { stashForm: 'perApp' } },
  { id: 'clickPanels', name: 'Panneaux au clic', hint: 'un clic ouvre un panneau de la Bar', prefs: { barPanelOpen: 'click' } },
  // 8v (V7): the v2's card presets, now that their settings exist
  { id: 'tiles', name: 'Tuiles', hint: 'des cartes carrées', prefs: { cardForm: 'tile' } },
  { id: 'fan', name: 'Éventail', hint: 'la main en éventail', prefs: { composition: 'fan', fanArc: 0.7, fanRot: 10, fanLift: 14 } },
  { id: 'tarot', name: 'Tarot', hint: 'de grandes cartes en éventail', prefs: { cardForm: 'tarot', cardSize: 44, composition: 'fan', fanArc: 0.5, fanRot: 6, magnify: 1.35 } },
];

export const HEX_PREFS = ['borderA', 'borderB', 'borderInactive'];
export const POLICIES = ['outside', 'leave', 'idle', 'persist'];
// the values a setting may take (8v, V8): a stored value outside them is dropped
export const CHOICES = { holeCorner: ['circle', 'continuous'], matterRender: ['webgl', 'svg'], extrudeStyle: EXTRUDE_STYLES, extrudeContent: EXTRUDE_CONTENT, matterSpring: [...Object.keys(SPRINGS), 'regle'], cardForm: ['tile', 'playing', 'tarot'], cardFace: ['ivory', 'dark'], composition: ['row', 'fan'], dictBubble: BUBBLE_FORMS, screen2: SCREEN2_FORMS, screen2Side: SCREEN2_SIDES, labMod: LAB_MODS, matTint: ['graphite', 'slate', 'ivory'], deckEdge: ['auto', 'bottom', 'top', 'left', 'right'], polAppstack: POLICIES, polPanel: POLICIES, polSheet: POLICIES, moduleForm: ['tokens', 'cards', 'menu', 'context'], logoAnim: ['lid', 'spin', 'none'], stashForm: ['pile', 'perApp', 'sleeve', 'spines', 'row'], barPanels: ['envelope', 'perModule'], polTab: ['leave', 'persist'] };
export const RANGES = { matterK: [50, 1500], matterC: [0, 120], matterM: [0.2, 5], cardSize: [36, 72], magnify: [1, 2.2], fanArc: [0, 1], fanRot: [0, 20], fanLift: [0, 30], dictGap: POINTER_GAP, cornerSnapPx: [0, 120], matOpacity: [0.3, 1], matBlur: [0, 48], edgeLight: [0, 1], matLight: [0, 1], matLightAngle: [0, 360], matGrain: [0, 0.12], matGlass: [0, 24], barThick: [40, 72], reach: [1, 5], tempo: [0.4, 2], holdMs: [80, 600], slop: [2, 20], breakout: [20, 160], winHoldMs: [250, 1200], polIdleMs: [500, 8000], borderAngle: [0, 360], tilt: [0, 1.5], flightMs: [150, 1200], frame: [4, 24], tokScale: [0.4, 1], ctxShare: [0.3, 0.9], tabH: [18, 40], deckPad: [4, 24], shapeFillet: [16, 32], shapeRound: [6, 12], shapeMargin: [4, 10], shapeHole: [8, 40] };

const clone = v => JSON.parse(JSON.stringify(v));
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// the settings a preset sets: every pref but the kept ones
export function tunables(prefs) {
  return Object.fromEntries(Object.entries(prefs).filter(([k]) => !KEPT_PREFS.includes(k)).map(([k, v]) => [k, clone(v)]));
}

// d = { prefs, wm, rails }: the lab's defaults (rails: output → its side)
export function presetState(id, d) {
  const p = PRESETS.find(x => x.id === id);
  if (!p) return null;
  const rails = Object.fromEntries(Object.entries(d.rails).map(([o, r]) => [o, p.rail || r]));
  return { prefs: { ...tunables(d.prefs), ...clone(p.prefs || {}) }, wm: { ...clone(d.wm), ...clone(p.wm || {}) }, rails };
}

// the preset the current state is, or null; only the outputs switched on count
export function matchPreset(cur, d) {
  for (const p of PRESETS) {
    const s = presetState(p.id, d);
    if (!Object.keys(s.prefs).every(k => same(cur.prefs[k], s.prefs[k]))) continue;
    if (!Object.keys(s.wm).every(k => same(cur.wm[k], s.wm[k]))) continue;
    if (!Object.keys(cur.rails).every(o => cur.rails[o] === s.rails[o])) continue;
    return p.id;
  }
  return null;
}

// a stored set of prefs, cleaned: an unknown key or a value of another type
// than its default is dropped; the language is stored apart
export function cleanPrefs(raw, defaults) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {};
  const out = {};
  for (const [k, v] of Object.entries(raw)) {
    if (k === 'lang' || !(k in defaults)) continue;
    const d = defaults[k];
    const ok = Array.isArray(d) ? Array.isArray(v) && v.every(x => typeof x === 'string')
      : d && typeof d === 'object' ? v && typeof v === 'object' && !Array.isArray(v) && Object.values(v).every(x => typeof x === 'string')
      : typeof v === typeof d && (typeof v !== 'number' || Number.isFinite(v));
    if (k === 'reducedMotion' && !REDUCED_MOTION.includes(v)) continue;
    if (HEX_PREFS.includes(k) && !(typeof v === 'string' && /^#[0-9a-f]{6}$/i.test(v))) continue;
    if (k === 'motion') { const m = cleanMotion(v); if (m) out.motion = m; continue; }
    if (CHOICES[k] && !CHOICES[k].includes(v)) continue;
    if (RANGES[k] && !(v >= RANGES[k][0] && v <= RANGES[k][1])) continue;
    if (ok) out[k] = clone(v);
  }
  return out;
}

// the operator's tuning of the contracts (Mouvements): per key « from->to »,
// a duration (60–1200 ms), a path and a turn the motion system knows
export function cleanMotion(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const out = {};
  for (const [key, o] of Object.entries(v)) {
    if (!/^[\w.*]+->[\w.*]+$/.test(key) || !o || typeof o !== 'object') continue;
    const c = {};
    if (Number.isFinite(o.dur) && o.dur >= 60 && o.dur <= 1200) c.dur = o.dur;
    if (PATHS.includes(o.path)) c.path = o.path;
    if (TURNS.includes(o.turn)) c.turn = o.turn;
    if (Number.isFinite(o.arc) && Math.abs(o.arc) <= 120) c.arc = o.arc;
    if (Object.keys(c).length) out[key] = c;
  }
  return out;
}

// stored sides of the Bar: an output the lab knows, a side it has
export const RAILS = ['left', 'top', 'right'];
export function cleanRails(raw, outputs) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {};
  return Object.fromEntries(Object.entries(raw).filter(([o, r]) => outputs.includes(o) && RAILS.includes(r)));
}
