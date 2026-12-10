// Hyprland's window options and rules, as data (review v3: one table drives
// the engine, Réglages › Fenêtres and the lines written for hyprland.conf;
// nothing is listed twice). Pure.

// [cfg key, hyprland.conf path, control, Réglages group]
// control: ['seg', [[value, label]…]] | ['switch'] | ['range', min, max, step, unit]
export const WM_OPTIONS = [
  ['layout', 'general:layout', ['seg', [['dwindle', 'Dwindle'], ['master', 'Master']]], 'Disposition'],
  ['gapsIn', 'general:gaps_in', ['range', 0, 20, 1, ' px'], 'Disposition'],
  ['gapsOut', 'general:gaps_out', ['range', 0, 40, 1, ' px'], 'Disposition'],
  ['preserveSplit', 'dwindle:preserve_split', ['switch'], 'Dwindle'],
  ['smartSplit', 'dwindle:smart_split', ['switch'], 'Dwindle'],
  ['forceSplit', 'dwindle:force_split', ['seg', [[0, 'Curseur'], [1, 'Gauche'], [2, 'Droite']]], 'Dwindle'],
  ['mfact', 'master:mfact', ['range', 0.2, 0.8, 0.01, ''], 'Master'],
  ['orientation', 'master:orientation', ['seg', [['left', 'Gauche'], ['top', 'Haut'], ['right', 'Droite'], ['bottom', 'Bas'], ['center', 'Centre']]], 'Master'],
];
export const OPTION_LABELS = {
  layout: 'Disposition', gapsIn: 'Espace entre fenêtres', gapsOut: 'Marge d’écran', preserveSplit: 'Garder le sens des partages',
  smartSplit: 'Partage au plus près du curseur', forceSplit: 'Côté de la nouvelle fenêtre', mfact: 'Part de la fenêtre maîtresse', orientation: 'Place de la maîtresse',
};

// A value read from a control, in the option's own type (a select or a
// radio gives a string; the engine wants a number or a boolean).
export function optionValue(key, raw, defaults) {
  const d = defaults[key];
  if (typeof d === 'number') return +raw;
  if (typeof d === 'boolean') return raw === true || raw === 'true';
  return raw;
}

// A rule: { app, float?, w?, h?, ws? (1–10 or 'special'), silent?, pin?, pseudo? }
export const RULE_SIZE = { min: 200, max: 1600 };
export function ruleErrors(r, apps = null) {
  const e = [];
  if (!r || typeof r.app !== 'string' || !r.app) return ['a rule names an app'];
  if (apps && !apps.includes(r.app)) e.push(`${r.app}: unknown app`);
  for (const k of ['w', 'h']) if (r[k] != null && !(Number.isInteger(r[k]) && r[k] >= RULE_SIZE.min && r[k] <= RULE_SIZE.max)) e.push(`${r.app}: ${k} ${r[k]}`);
  if (r.ws != null && r.ws !== '' && r.ws !== 'special' && !(Number.isInteger(r.ws) && r.ws >= 1 && r.ws <= 10)) e.push(`${r.app}: workspace ${r.ws}`);
  if (r.pin && !r.float) e.push(`${r.app}: pinned but not floating`);
  return e;
}
// one rule per app (a second one would be a silent override)
export function rulesErrors(rules, apps = null) {
  const seen = new Set(), e = [];
  for (const r of rules) { e.push(...ruleErrors(r, apps)); if (seen.has(r.app)) e.push(`${r.app}: two rules`); seen.add(r.app); }
  return e;
}

const conf = v => typeof v === 'boolean' ? (v ? 'true' : 'false') : String(v);
export function optionLines(cfg) {
  return WM_OPTIONS.map(([k, path]) => `${path} = ${conf(cfg[k])}`);
}
export function ruleLines(rules, classOf = a => a) {
  const out = [];
  for (const r of rules) {
    const m = `class:^(${classOf(r.app)})$`;
    if (r.float) out.push(`windowrulev2 = float, ${m}`);
    if (r.float && r.w && r.h) out.push(`windowrulev2 = size ${r.w} ${r.h}, ${m}`);
    if (r.ws != null && r.ws !== '') out.push(`windowrulev2 = workspace ${r.ws === 'special' ? 'special' : r.ws}${r.silent ? ' silent' : ''}, ${m}`);
    if (r.pin) out.push(`windowrulev2 = pin, ${m}`);
    if (r.pseudo) out.push(`windowrulev2 = pseudo, ${m}`);
  }
  return out;
}
export const configLines = (cfg, rules, opts = {}) => [...optionLines(cfg), ...ruleLines(rules, opts.classOf), ...(opts.resizeOnBorder != null ? [`general:resize_on_border = ${conf(opts.resizeOnBorder)}`] : [])];
