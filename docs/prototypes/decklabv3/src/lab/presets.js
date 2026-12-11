// The lab's presets (8s, Q-17): the v2's that still mean something here
// (Gnosix, Master, Bar en haut) and snapshots of v3 settings. A preset is
// the defaults plus its values, applied at once; it keeps the language, the
// reduced motion, « Ne pas déranger » and the user's lists (window rules,
// notification rules, hidden apps, the shortcut table, the outputs).
// Pure: the caller owns prefs, the wm and the scene.

// what a preset or a reset never touches
export const KEPT_PREFS = ['lang', 'dnd', 'notifRules', 'hiddenApps', 'reducedMotion'];
export const REDUCED_MOTION = ['system', 'always'];

export const PRESETS = [
  { id: 'gnosix', name: 'Gnosix', hint: 'les défauts' },
  { id: 'master', name: 'Master', hint: 'la maîtresse au centre', wm: { layout: 'master', orientation: 'center' } },
  { id: 'topbar', name: 'Bar en haut', hint: 'la Bar au bord haut', rail: 'top' },
  { id: 'barAlways', name: 'Bar toujours là', hint: 'la Bar ne se cache pas', prefs: { barReveal: 'always' } },
  { id: 'stashPerApp', name: 'Cache par app', hint: 'une pile par app', prefs: { stashForm: 'perApp' } },
  { id: 'clickPanels', name: 'Panneaux au clic', hint: 'un clic ouvre un panneau de la Bar', prefs: { barPanelOpen: 'click' } },
];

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
    if (ok) out[k] = clone(v);
  }
  return out;
}

// stored sides of the Bar: an output the lab knows, a side it has
export const RAILS = ['left', 'top', 'right'];
export function cleanRails(raw, outputs) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {};
  return Object.fromEntries(Object.entries(raw).filter(([o, r]) => outputs.includes(o) && RAILS.includes(r)));
}
