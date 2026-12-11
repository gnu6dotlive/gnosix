// The shortcuts and the block Gnosix writes in hyprland.conf, as data (review
// v3, from the v2's controls.js). One table drives the lab's keys, Réglages ›
// Contrôles and the signed block; the wm's options and rules come from
// wm/hyprconf.js, never listed twice. Pure.
//
// The drift guard (v2, decision Q2, hybrid):
//  1. one registry of actions, versioned (rev);
//  2. a shell, launch or command bind carries only an id:
//     exec, gnosix-ctl action <id> || <fallback>; a wm bind stays a native dispatcher;
//  3. the block is signed: # gnosix:begin rev=N sha256=H … # gnosix:end; a hand
//     edit breaks the signature, is shown and offered for import, never
//     silently overwritten;
//  4. the binds Hyprland loads are read back and classified:
//     owned · adopted · external · conflict · missing;
//  5. the fallback after || keeps a launch alive when the shell is down.
import { sha256 } from './sha256.js';

export const MOD_BITS = { SHIFT: 1, CAPS: 2, CTRL: 4, ALT: 8, MOD2: 16, MOD3: 32, SUPER: 64, MOD5: 128 };
export const MOD_ORDER = ['SUPER', 'CTRL', 'ALT', 'SHIFT'];
export const STATES = ['owned', 'adopted', 'external', 'conflict', 'missing'];

export const modmask = mods => mods.reduce((m, k) => m | (MOD_BITS[k] || 0), 0);
export const modsOf = mask => MOD_ORDER.filter(k => mask & MOD_BITS[k]);
export const chordKey = (mods, key) => modmask(mods) + ':' + key.toLowerCase();
export const chordLabel = (mods, key) => [...MOD_ORDER.filter(m => mods.includes(m)), key].join(' + ');

// A key of the keyboard (KeyboardEvent.code) as Hyprland names it; null for
// a modifier or a key the table does not bind.
const CODE_NAMES = { Space: 'Space', Escape: 'Escape', Enter: 'Return', Backspace: 'BackSpace', Tab: 'Tab', Backquote: 'grave',
  Comma: 'comma', Period: 'period', Equal: 'equal', Minus: 'minus', Slash: 'slash', Semicolon: 'semicolon',
  ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down', PageUp: 'Page_Up', PageDown: 'Page_Down',
  Home: 'Home', End: 'End', Delete: 'Delete', Insert: 'Insert' };
export function keyName(code) {
  if (typeof code !== 'string') return null;
  let m;
  if ((m = code.match(/^Key([A-Z])$/))) return m[1];
  if ((m = code.match(/^Digit(\d)$/))) return m[1];
  if ((m = code.match(/^F(\d{1,2})$/)) && +m[1] >= 1 && +m[1] <= 12) return code;
  return CODE_NAMES[code] || null;
}
// The chord of a key event. In the lab, Alt stands for Super (the live
// session's compositor keeps Super): Alt and Meta give SUPER, so the lab has
// no ALT of its own.
// The lab's Super (9a, the v2's « Super dans le labo »): Alt, Ctrl+Alt, or
// the latch button only; the Meta key is Super in every mode. The latch
// (the header's « Super » button) holds Super for one chord or one press.
export const LAB_MODS = ['ALT', 'CTRL+ALT', 'LATCH'];
export function superHeld(ev, mode = 'ALT', latch = false) {
  if (latch || ev.metaKey) return true;
  if (mode === 'ALT') return !!ev.altKey;
  if (mode === 'CTRL+ALT') return !!(ev.ctrlKey && ev.altKey);
  return false;
}
// A key event as a chord of the table: the keys that make the lab's Super are
// Super, not themselves (v2 modsFromEvent)
export function chordOfEvent(ev, mode = 'ALT', latch = false) {
  const key = keyName(ev.code);
  if (!key) return null;
  const mods = [];
  // the keys the mode turns into Super: Alt; Ctrl and Alt together; none
  const both = mode === 'CTRL+ALT' && ev.ctrlKey && ev.altKey;
  if (superHeld(ev, mode, latch)) mods.push('SUPER');
  if (ev.ctrlKey && !both) mods.push('CTRL');
  if (ev.altKey && !(mode === 'ALT' || both)) mods.push('ALT');
  if (ev.shiftKey) mods.push('SHIFT');
  return { mods, key };
}

// kind: 'dispatch' (native Hyprland), 'shell' (a Gnosix surface), 'launch',
// 'command', 'macro'. The lab's own changes to the v2's table: the keyboard
// resize (resizeactive, Super+Ctrl+arrows) and the workspace steps on
// Super+PageUp/PageDown (Super+Ctrl+arrows is the resize).
export function defaultRegistry() {
  const d = (dispatcher, arg, group) => ({ kind: 'dispatch', dispatcher, arg, group });
  const DIRS = ['l', 'r', 'u', 'd'], ARROW = { l: 'Left', r: 'Right', u: 'Up', d: 'Down' };
  const RESIZE = { l: '-40 0', r: '40 0', u: '0 -40', d: '0 40' };
  return {
    rev: 1,
    actions: {
      'appstack.toggle': { kind: 'shell', group: 'shell' },
      'settings.open': { kind: 'shell', group: 'shell' },
      'session.open': { kind: 'shell', group: 'shell' },
      'notifications.toggle': { kind: 'shell', group: 'shell' },
      'notifications.dnd': { kind: 'shell', group: 'shell' },
      'dictation.toggle': { kind: 'shell', group: 'shell' },
      'deck.focus': { kind: 'shell', group: 'shell' },
      'bar.focus': { kind: 'shell', group: 'shell' },
      'wm.killactive': d('killactive', '', 'windows'),
      'wm.fullscreen': d('fullscreen', '0', 'windows'),
      'wm.maximize': d('fullscreen', '1', 'windows'),
      'wm.togglefloating': d('togglefloating', '', 'windows'),
      'wm.togglesplit': d('togglesplit', '', 'windows'),
      'wm.swapsplit': d('swapsplit', '', 'windows'),
      'wm.pseudo': d('pseudo', '', 'windows'),
      'wm.pin': d('pin', '', 'windows'),
      'wm.center': d('centerwindow', '', 'windows'),
      ...Object.fromEntries(DIRS.map(k => [`wm.resize.${k}`, d('resizeactive', RESIZE[k], 'windows')])),
      ...Object.fromEntries(DIRS.flatMap(k => [[`wm.focus.${k}`, d('movefocus', k, 'focus')], [`wm.move.${k}`, d('movewindow', k, 'focus')]])),
      'wm.cyclenext': d('cyclenext', '', 'focus'),
      'wm.cycleprev': d('cyclenext', 'prev', 'focus'),
      'wm.focuslast': d('focuscurrentorlast', '', 'focus'),
      ...Object.fromEntries(Array.from({ length: 10 }, (_, i) => i + 1).flatMap(n => [
        [`wm.ws.${n}`, d('workspace', String(n), 'workspaces')], [`wm.movetows.${n}`, d('movetoworkspace', String(n), 'workspaces')]])),
      'wm.ws.next': d('workspace', 'e+1', 'workspaces'),
      'wm.ws.prev': d('workspace', 'e-1', 'workspaces'),
      'wm.ws.previous': d('workspace', 'previous', 'workspaces'),
      'wm.special': d('togglespecialworkspace', '', 'workspaces'),
      'wm.movetospecial': d('movetoworkspacesilent', 'special', 'workspaces'),
      'wm.group.toggle': d('togglegroup', '', 'groups'),
      'wm.group.next': d('changegroupactive', 'f', 'groups'),
      'wm.group.prev': d('changegroupactive', 'b', 'groups'),
      'wm.group.out': d('moveoutofgroup', '', 'groups'),
      ...Object.fromEntries(DIRS.map(k => [`wm.group.into.${k}`, d('moveintogroup', k, 'groups')])),
      'wm.master.swap': d('layoutmsg', 'swapwithmaster', 'layout'),
      'wm.master.add': d('layoutmsg', 'addmaster', 'layout'),
      'wm.master.remove': d('layoutmsg', 'removemaster', 'layout'),
      'wm.master.orientation': d('layoutmsg', 'orientationnext', 'layout'),
      'wm.stash': d('movetoworkspacesilent', 'special:stash', 'deck'),
      'deck.drawLast': { kind: 'shell', group: 'deck' },
      'launch.terminal': { kind: 'launch', app: 'terminal', cmd: 'kitty', group: 'apps' },
      'launch.files': { kind: 'launch', app: 'files', cmd: 'skwir', group: 'apps' },
      'launch.browser': { kind: 'launch', app: 'browser', cmd: 'firefox', group: 'apps' },
      'cmd.screenshot': { kind: 'command', cmd: 'grim -g "$(slurp)" ~/Images/capture.png', group: 'commands', name: 'Capture de zone' },
      'cmd.colorpick': { kind: 'command', cmd: 'hyprpicker -a', group: 'commands', name: 'Pipette' },
      // the v2's macros (8o, Q-16): a composed action, played step by step
      'macro.focus-mode': { kind: 'macro', group: 'macros', name: 'Mode focus', icon: 'target', steps: ['wm.ws.3', 'launch.terminal', 'launch.browser', 'notifications.dnd'] },
      'macro.morning': { kind: 'macro', group: 'macros', name: 'Matin', icon: 'sun', steps: ['wm.ws.1', 'launch.browser', 'launch.files'] },
    },
    binds: [
      ['SUPER', 'Space', 'appstack.toggle'], ['SUPER', 'comma', 'settings.open'], ['SUPER', 'Escape', 'session.open'],
      ['SUPER', 'N', 'notifications.toggle'], ['SUPER SHIFT', 'N', 'notifications.dnd'], ['SUPER', 'D', 'dictation.toggle'],
      ['SUPER', 'K', 'deck.focus'], ['SUPER SHIFT', 'B', 'bar.focus'],
      ['SUPER', 'Q', 'wm.killactive'], ['SUPER', 'F', 'wm.fullscreen'], ['SUPER', 'M', 'wm.maximize'],
      ['SUPER', 'V', 'wm.togglefloating'], ['SUPER', 'J', 'wm.togglesplit'], ['SUPER SHIFT', 'J', 'wm.swapsplit'],
      ['SUPER CTRL', 'P', 'wm.pseudo'], ['SUPER', 'Y', 'wm.pin'], ['SUPER CTRL', 'C', 'wm.center'],
      ...DIRS.map(k => ['SUPER CTRL', ARROW[k], `wm.resize.${k}`]),
      ...DIRS.map(k => ['SUPER', ARROW[k], `wm.focus.${k}`]), ...DIRS.map(k => ['SUPER SHIFT', ARROW[k], `wm.move.${k}`]),
      ['SUPER', 'period', 'wm.cyclenext'], ['SUPER SHIFT', 'period', 'wm.cycleprev'], ['SUPER SHIFT', 'BackSpace', 'wm.focuslast'],
      ...Array.from({ length: 10 }, (_, i) => ['SUPER', String((i + 1) % 10), `wm.ws.${i + 1}`]),
      ...Array.from({ length: 10 }, (_, i) => ['SUPER SHIFT', String((i + 1) % 10), `wm.movetows.${i + 1}`]),
      ['SUPER', 'Page_Down', 'wm.ws.next'], ['SUPER', 'Page_Up', 'wm.ws.prev'], ['SUPER', 'BackSpace', 'wm.ws.previous'],
      ['SUPER', 'S', 'wm.special'], ['SUPER SHIFT', 'S', 'wm.movetospecial'],
      ['SUPER', 'G', 'wm.group.toggle'], ['SUPER', 'grave', 'wm.group.next'], ['SUPER SHIFT', 'grave', 'wm.group.prev'], ['SUPER SHIFT', 'G', 'wm.group.out'],
      ...DIRS.map(k => ['SUPER CTRL SHIFT', ARROW[k], `wm.group.into.${k}`]),
      ['SUPER SHIFT', 'Return', 'wm.master.swap'], ['SUPER', 'equal', 'wm.master.add'], ['SUPER', 'minus', 'wm.master.remove'], ['SUPER', 'O', 'wm.master.orientation'],
      ['SUPER', 'Tab', 'wm.stash'], ['SUPER SHIFT', 'Tab', 'deck.drawLast'],
      ['SUPER', 'Return', 'launch.terminal'], ['SUPER', 'E', 'launch.files'], ['SUPER', 'B', 'launch.browser'],
      ['SUPER SHIFT', 'P', 'cmd.screenshot'], ['SUPER SHIFT', 'C', 'cmd.colorpick'],
      ['SUPER', 'F1', 'macro.focus-mode'],
    ].map(([m, key, action]) => ({ mods: m.split(' '), key, action, origin: 'owned' })),
  };
}

// The table's groups, in order, and every action's French label (the lab
// translates it through tr(); a pattern keeps the label of a family whole).
export const GROUPS = [['shell', 'Shell'], ['windows', 'Fenêtres'], ['focus', 'Focus et déplacement'], ['workspaces', 'Espaces de travail'],
  ['groups', 'Groupes'], ['layout', 'Disposition Master'], ['deck', 'Deck'], ['apps', 'Applications'], ['commands', 'Commandes'], ['macros', 'Macros'], ['adopted', 'Adoptés de hyprland.conf']];
const LABELS = {
  'appstack.toggle': 'Ouvrir l’AppStack', 'settings.open': 'Ouvrir les Réglages', 'session.open': 'Menu de session',
  'notifications.toggle': 'Notifications', 'notifications.dnd': 'Ne pas déranger', 'dictation.toggle': 'Dictée',
  'deck.focus': 'Aller au Deck', 'bar.focus': 'Aller à la Bar',
  'wm.killactive': 'Fermer la fenêtre', 'wm.fullscreen': 'Plein écran', 'wm.maximize': 'Agrandir',
  'wm.togglefloating': 'Flottante ou en mosaïque', 'wm.togglesplit': 'Changer le sens du partage', 'wm.swapsplit': 'Échanger les deux côtés',
  'wm.pseudo': 'Pseudo-mosaïque', 'wm.pin': 'Épingler la fenêtre', 'wm.center': 'Centrer la fenêtre',
  'wm.cyclenext': 'Fenêtre suivante', 'wm.cycleprev': 'Fenêtre précédente', 'wm.focuslast': 'Dernière fenêtre',
  'wm.ws.next': 'Espace suivant', 'wm.ws.prev': 'Espace précédent', 'wm.ws.previous': 'Espace d’avant',
  'wm.special': 'Espace spécial', 'wm.movetospecial': 'Envoyer à l’espace spécial',
  'wm.group.toggle': 'Grouper ou défaire', 'wm.group.next': 'Onglet suivant', 'wm.group.prev': 'Onglet précédent', 'wm.group.out': 'Sortir du groupe',
  'wm.master.swap': 'Échanger avec la maîtresse', 'wm.master.add': 'Une maîtresse de plus', 'wm.master.remove': 'Une maîtresse de moins',
  'wm.master.orientation': 'Tourner la maîtresse', 'wm.stash': 'Ranger dans la cache', 'deck.drawLast': 'Ressortir la dernière rangée',
  'cmd.screenshot': 'Capture de zone', 'cmd.colorpick': 'Pipette',
};
const DIR = { l: 'à gauche', r: 'à droite', u: 'en haut', d: 'en bas' };
// appName: the lab's own app names (seed.js), passed in to keep this pure
export function actionLabel(reg, id, appName = a => a) {
  const a = reg.actions[id];
  if (!a) return id;
  if (a.kind === 'adopted') return `${a.dispatcher} ${a.arg}`.trim();
  // a command or a macro is named by its user (the defaults are French, translated)
  if ((a.kind === 'command' || a.kind === 'macro') && a.name) return a.kind === 'macro' ? `★ ${a.name}` : a.name;
  if (LABELS[id]) return LABELS[id];
  let m;
  if ((m = id.match(/^wm\.ws\.(\d+)$/))) return `Aller à l’espace ${m[1]}`;
  if ((m = id.match(/^wm\.movetows\.(\d+)$/))) return `Envoyer à l’espace ${m[1]}`;
  if ((m = id.match(/^wm\.(focus|move|resize)\.([lrud])$/))) return `${{ focus: 'Focus', move: 'Déplacer', resize: 'Bord' }[m[1]]} ${DIR[m[2]]}`;
  if ((m = id.match(/^wm\.group\.into\.([lrud])$/))) return `Entrer dans le groupe ${DIR[m[1]]}`;
  if (a.kind === 'launch') return `Lancer ${appName(a.app)}`;
  return id;
}

// The registry as data: checked whole before it is used (a stored one that
// does not check is dropped). Two binds on one chord are refused: the second
// would be a silent override.
export function registryErrors(reg) {
  const e = [];
  if (!reg || typeof reg !== 'object') return ['no registry'];
  if (!Number.isInteger(reg.rev) || reg.rev < 1) e.push(`rev ${reg.rev}`);
  if (!reg.actions || typeof reg.actions !== 'object') return [...e, 'no actions'];
  if (!Array.isArray(reg.binds)) return [...e, 'no binds'];
  const seen = new Set();
  for (const b of reg.binds) {
    if (!b || !Array.isArray(b.mods) || !b.mods.every(m => m in MOD_BITS) || typeof b.key !== 'string' || !b.key) { e.push(`a bind is malformed: ${JSON.stringify(b)}`); continue; }
    if (!reg.actions[b.action]) e.push(`${b.action}: unknown action`);
    if (b.origin === 'adopted' && !(b.raw && typeof b.raw.dispatcher === 'string')) e.push(`${b.action}: adopted without its line`);
    const k = chordKey(b.mods, b.key);
    if (seen.has(k)) e.push(`${chordLabel(b.mods, b.key)}: two binds`);
    seen.add(k);
  }
  // a macro's steps are known actions, never a macro (its line stays one exec, 8o O2)
  for (const [id, a] of Object.entries(reg.actions)) {
    if (a?.kind === 'command' && typeof a.cmd !== 'string') e.push(`${id}: a command without its line`);
    if (a?.kind !== 'macro') continue;
    if (typeof a.name !== 'string' || !Array.isArray(a.steps)) { e.push(`${id}: a malformed macro`); continue; }
    for (const st of a.steps) {
      if (!reg.actions[st]) e.push(`${id}: unknown step ${st}`);
      else if (reg.actions[st].kind === 'macro') e.push(`${id}: a macro in a macro (${st})`);
    }
  }
  return e;
}
export const bindFor = (reg, mods, key) => reg.binds.find(b => chordKey(b.mods, b.key) === chordKey(mods, key));

// The Hyprland line for one bind.
export function bindLine(reg, b) {
  const a = reg.actions[b.action];
  const mods = MOD_ORDER.filter(m => b.mods.includes(m)).join(' ');
  if (b.origin === 'adopted' && b.raw) return `bind = ${mods}, ${b.key}, ${b.raw.dispatcher}, ${b.raw.arg}`.trimEnd();
  if (!a) return `# unknown action ${b.action}`;
  if (a.kind === 'dispatch') return `bind = ${mods}, ${b.key}, ${a.dispatcher}${a.arg ? ', ' + a.arg : ','}`;
  const fallback = a.kind === 'launch' || a.kind === 'command' ? ` || ${oneLine(a.cmd)}` : '';
  return `bind = ${mods}, ${b.key}, exec, gnosix-ctl action ${b.action}${fallback}`;
}
// a command is one line of hyprland.conf: a newline would break the block
export const oneLine = cmd => String(cmd ?? '').replace(/[\r\n]+/g, ' ').trim();
// what `hyprctl binds -j` reports for it
export function liveBind(reg, b) {
  const m = bindLine(reg, b).match(/^bind = [^,]*, [^,]+, ([^,]+),?\s?(.*)$/);
  return { modmask: modmask(b.mods), key: b.key, dispatcher: m ? m[1] : '', arg: m ? m[2] : '' };
}

// The block: the wm's options and rules first (config: lines, from
// hyprconf.configLines), then the binds.
export const blockBody = (reg, config = []) => [...config, ...reg.binds.map(b => bindLine(reg, b))].join('\n');
export function signedBlock(reg, config = []) {
  const body = blockBody(reg, config);
  return `# gnosix:begin rev=${reg.rev} sha256=${sha256(body)}\n${body}\n# gnosix:end`;
}
const BLOCK = /^# gnosix:begin rev=(\d+) sha256=([0-9a-f]{64})\n([\s\S]*?)\n?# gnosix:end$/m;
const ANY_BLOCK = /^# gnosix:begin[\s\S]*?^# gnosix:end$/m;
// the block in a config file, and whether its signature holds
export function readBlock(conf) {
  const m = conf.match(BLOCK);
  if (!m) return { found: false };
  return { found: true, rev: +m[1], sig: m[2], body: m[3], intact: sha256(m[3]) === m[2] };
}
// the lines changed by hand inside the block: what is there now against what
// Gnosix would write
export function handEdits(reg, conf, config = []) {
  const blk = readBlock(conf);
  if (!blk.found || blk.intact) return [];
  const want = blockBody(reg, config).split('\n'), have = blk.body.split('\n');
  const W = new Set(want), H = new Set(have);
  return [...have.filter(l => !W.has(l)).map(line => ({ change: 'added', line })), ...want.filter(l => !H.has(l)).map(line => ({ change: 'removed', line }))];
}
export function writeBlock(reg, conf, config = []) {
  const blk = signedBlock(reg, config);
  if (ANY_BLOCK.test(conf)) return conf.replace(ANY_BLOCK, blk);
  return conf.replace(/\s*$/, '\n\n') + blk + '\n';
}
// Write the block again if it changed; never over a hand edit. The rev moves
// only when the body does.
export function syncBlock(reg, conf, config = []) {
  const blk = readBlock(conf);
  if (blk.found && !blk.intact) return { conf, written: false, blocked: true };
  if (blk.found && blk.body === blockBody(reg, config)) return { conf, written: false, blocked: false };
  if (blk.found) reg.rev = Math.max(reg.rev, blk.rev) + 1;
  return { conf: writeBlock(reg, conf, config), written: true, blocked: false };
}
// A receipt (9b, the v2's « Reçus », 04-panels.js applyControls): what a
// write of the block left, read back from the file: its revision, the table's
// shortcuts, the shortcuts Hyprland would not run as the table says
// (conflicts and missing ones), and why it was written. The last six are kept.
export const RECEIPTS_KEPT = 6;
export function receiptOf(reg, conf, why, at) {
  const rows = classify(reg, parseBinds(conf));
  return { at, rev: readBlock(conf).rev ?? reg.rev, n: reg.binds.length, bad: rows.filter(r => r.state === 'conflict' || r.state === 'missing').length, why };
}
export const addReceipt = (list, r) => [r, ...list].slice(0, RECEIPTS_KEPT);
// Sign the block as it is now (the user's edits become the reference).
export const resign = conf => conf.replace(/^# gnosix:begin rev=(\d+) sha256=[0-9a-f]+$/m, (m, r) => `# gnosix:begin rev=${r} sha256=${sha256(readBlock(conf).body ?? '')}`);

// The binds a whole config declares (what Hyprland would load), in order.
export function parseBinds(conf) {
  const out = [];
  for (const raw of conf.split('\n')) {
    const m = raw.match(/^\s*bind[a-z]*\s*=\s*([^,]*),\s*([^,]+),\s*([^,]+)(?:,\s*(.*))?$/);
    if (!m) continue;
    const mods = m[1].trim().toUpperCase().split(/[\s_]+/).filter(Boolean);
    out.push({ modmask: modmask(mods), key: m[2].trim(), dispatcher: m[3].trim(), arg: (m[4] || '').trim() });
  }
  return out;
}

// The live binds against the registry.
export function classify(reg, live) {
  const want = new Map(reg.binds.map(b => [chordKey(b.mods, b.key), b]));
  const rows = [], seen = new Set();
  for (const l of live) {
    const k = l.modmask + ':' + l.key.toLowerCase(), b = want.get(k);
    if (!b) { rows.push({ state: 'external', chord: k, live: l }); continue; }
    seen.add(k);
    const exp = liveBind(reg, b);
    const same = exp.dispatcher === l.dispatcher && exp.arg === l.arg;
    rows.push({ state: same ? (b.origin === 'adopted' ? 'adopted' : 'owned') : 'conflict', chord: k, live: l, bind: b });
  }
  for (const [k, b] of want) if (!seen.has(k)) rows.push({ state: 'missing', chord: k, bind: b });
  return rows;
}

// The two answers to a drift row. Adopt: the user's line becomes a bind of
// the table (Gnosix writes it, as it is). Release: Gnosix drops its own bind
// on that chord and leaves it to the user's file.
export function adopt(reg, row) {
  const mods = modsOf(row.live.modmask);
  const id = `adopted.${[...mods, row.live.key].join('-').toLowerCase()}`;
  reg.actions[id] = { kind: 'adopted', group: 'adopted', dispatcher: row.live.dispatcher, arg: row.live.arg };
  reg.binds = reg.binds.filter(b => chordKey(b.mods, b.key) !== row.chord);
  reg.binds.push({ mods, key: row.live.key, action: id, origin: 'adopted', raw: { dispatcher: row.live.dispatcher, arg: row.live.arg } });
  return id;
}
export function release(reg, row) {
  reg.binds = reg.binds.filter(b => chordKey(b.mods, b.key) !== row.chord);
  // an adopted action that no bind calls any more goes with it
  for (const [id, a] of Object.entries(reg.actions)) if (a.kind === 'adopted' && !reg.binds.some(b => b.action === id)) delete reg.actions[id];
}

// The rows the user is asked about: a line of their file on a chord the
// table does not hold, a line that differs from the table's, a bind not loaded.
export const driftRows = (reg, conf) => classify(reg, parseBinds(conf)).filter(r => r.state === 'external' || r.state === 'conflict' || r.state === 'missing');

// Import a hand edit of the block: a bind line added by hand is adopted, a
// bind line removed by hand is released (unless the same chord was re-added),
// an option line added by hand is returned for the wm to take
// (hyprconf.optionFromLine); any other line is counted as not taken.
export function importEdits(reg, conf, config = []) {
  const edits = handEdits(reg, conf, config), options = [];
  const chordOf = line => { const p = parseBinds(line)[0]; return p && { chord: p.modmask + ':' + p.key.toLowerCase(), live: p }; };
  const added = new Set(edits.filter(e => e.change === 'added').map(e => chordOf(e.line)?.chord).filter(Boolean));
  let adopted = 0, released = 0, ignored = 0;
  for (const e of edits) {
    const b = chordOf(e.line);
    if (b && e.change === 'added') { adopt(reg, b); adopted++; }
    else if (b && !added.has(b.chord)) { release(reg, b); released++; }
    else if (!b && e.change === 'added' && /^[a-z_]+:[a-z_]+ = /.test(e.line)) options.push(e.line);
    else if (!b && e.change === 'added') ignored++;
  }
  return { options, adopted, released, ignored };
}

// The chords already taken (to answer while a new shortcut is recorded).
export function conflictsFor(reg, live, mods, key, except = null) {
  const k = chordKey(mods, key);
  const mine = reg.binds.filter(b => b !== except && chordKey(b.mods, b.key) === k).map(b => ({ by: 'gnosix', action: b.action }));
  // the user's lines on that chord: every live line no bind of the table writes
  const ours = new Set(reg.binds.map(b => { const l = liveBind(reg, b); return `${l.modmask}:${l.key.toLowerCase()}:${l.dispatcher}:${l.arg}`; }));
  const theirs = live.filter(l => l.modmask + ':' + l.key.toLowerCase() === k && !ours.has(`${l.modmask}:${l.key.toLowerCase()}:${l.dispatcher}:${l.arg}`))
    .map(l => ({ by: 'hyprland', action: `${l.dispatcher} ${l.arg}`.trim() }));
  return [...mine, ...theirs];
}

// The user's own hyprland.conf around the block, for the lab.
export const USER_CONF = `# ~/.config/hypr/hyprland.conf (extrait)
monitor = DP-1, 1920x1080@144, 0x0, 1
input {
    kb_layout = fr
    follow_mouse = 1
}
bind = SUPER, Return, exec, foot
bind = SUPER, P, exec, wlogout
bind = SUPER ALT, R, exec, hyprctl reload
source = ~/.config/hypr/gnosix.conf
`;
