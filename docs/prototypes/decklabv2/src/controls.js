// The control manager's model: one registry of actions, the shortcuts that call
// them, the macros (jokers) that chain them, and the Hyprland block Gnosix writes.
//
// Drift guard (decision Q2, hybrid):
//  1. One action registry, versioned in the profile (rev).
//  2. Hyprland binds carry only an id: exec, gnosix-ctl action <id> || <fallback>.
//     Window-manager actions stay native dispatchers, owned by Gnosix.
//  3. The generated block is signed: # gnosix:begin rev=N sha256=H … # gnosix:end.
//     A hand edit breaks the signature: it is shown and offered for import, never
//     silently overwritten.
//  4. Gnosix reads back `hyprctl binds -j` and classifies every live bind:
//     owned · adopted · external · conflict · missing.
//  5. Apply = hyprctl keyword bind (hot) + file write (persistent) + read-back + receipt.
//  6. The fallback after || keeps launch and command shortcuts alive when the shell is down.

import { sha256 } from './sha256.js';

export const MOD_BITS = { SHIFT: 1, CAPS: 2, CTRL: 4, ALT: 8, MOD2: 16, MOD3: 32, SUPER: 64, MOD5: 128 };
const MOD_ORDER = ['SUPER', 'CTRL', 'ALT', 'SHIFT'];

export function modmask(mods) { return mods.reduce((m, k) => m | (MOD_BITS[k] || 0), 0); }
export function modsOf(mask) { return MOD_ORDER.filter(k => mask & MOD_BITS[k]); }
export function chordKey(mods, key) { return modmask(mods) + ':' + key.toLowerCase(); }
export function chordLabel(mods, key) { return [...MOD_ORDER.filter(m => mods.includes(m)), key].join(' + '); }

// kind: 'dispatch' (native Hyprland), 'shell' (Gnosix surface action), 'launch',
// 'command' (shell action), 'macro'.
export function defaultRegistry() {
  return {
    rev: 1,
    actions: {
      'appstack.toggle': { kind: 'shell', group: 'shell' },
      'controls.open': { kind: 'shell', group: 'shell' },
      'settings.open': { kind: 'shell', group: 'shell' },
      'session.open': { kind: 'shell', group: 'shell' },
      'notifications.toggle': { kind: 'shell', group: 'shell' },
      'dictation.toggle': { kind: 'shell', group: 'shell' },
      'deck.focus': { kind: 'shell', group: 'shell' },
      'bar.focus': { kind: 'shell', group: 'shell' },
      'wm.killactive': { kind: 'dispatch', dispatcher: 'killactive', arg: '', group: 'windows' },
      'wm.fullscreen': { kind: 'dispatch', dispatcher: 'fullscreen', arg: '0', group: 'windows' },
      'wm.maximize': { kind: 'dispatch', dispatcher: 'fullscreen', arg: '1', group: 'windows' },
      'wm.togglefloating': { kind: 'dispatch', dispatcher: 'togglefloating', arg: '', group: 'windows' },
      'wm.togglesplit': { kind: 'dispatch', dispatcher: 'togglesplit', arg: '', group: 'windows' },
      'wm.layout': { kind: 'shell', group: 'windows' },
      'wm.special': { kind: 'dispatch', dispatcher: 'togglespecialworkspace', arg: '', group: 'workspaces' },
      'wm.movetospecial': { kind: 'dispatch', dispatcher: 'movetoworkspacesilent', arg: 'special', group: 'workspaces' },
      ...Object.fromEntries(['l', 'r', 'u', 'd'].flatMap(d => [
        [`wm.focus.${d}`, { kind: 'dispatch', dispatcher: 'movefocus', arg: d, group: 'focus' }],
        [`wm.move.${d}`, { kind: 'dispatch', dispatcher: 'movewindow', arg: d, group: 'focus' }],
      ])),
      ...Object.fromEntries(Array.from({ length: 10 }, (_, i) => i + 1).flatMap(n => [
        [`wm.ws.${n}`, { kind: 'dispatch', dispatcher: 'workspace', arg: String(n), group: 'workspaces' }],
        [`wm.movetows.${n}`, { kind: 'dispatch', dispatcher: 'movetoworkspace', arg: String(n), group: 'workspaces' }],
      ])),
      'wm.pseudo': { kind: 'dispatch', dispatcher: 'pseudo', arg: '', group: 'windows' },
      'wm.pin': { kind: 'dispatch', dispatcher: 'pin', arg: '', group: 'windows' },
      'wm.center': { kind: 'dispatch', dispatcher: 'centerwindow', arg: '', group: 'windows' },
      'wm.swapsplit': { kind: 'dispatch', dispatcher: 'swapsplit', arg: '', group: 'windows' },
      'wm.grow': { kind: 'dispatch', dispatcher: 'resizeactive', arg: '40 0', group: 'windows' },
      'wm.shrink': { kind: 'dispatch', dispatcher: 'resizeactive', arg: '-40 0', group: 'windows' },
      'wm.cyclenext': { kind: 'dispatch', dispatcher: 'cyclenext', arg: '', group: 'focus' },
      'wm.cycleprev': { kind: 'dispatch', dispatcher: 'cyclenext', arg: 'prev', group: 'focus' },
      'wm.focuslast': { kind: 'dispatch', dispatcher: 'focuscurrentorlast', arg: '', group: 'focus' },
      'wm.ws.next': { kind: 'dispatch', dispatcher: 'workspace', arg: 'e+1', group: 'workspaces' },
      'wm.ws.prev': { kind: 'dispatch', dispatcher: 'workspace', arg: 'e-1', group: 'workspaces' },
      'wm.ws.previous': { kind: 'dispatch', dispatcher: 'workspace', arg: 'previous', group: 'workspaces' },
      'wm.group.toggle': { kind: 'dispatch', dispatcher: 'togglegroup', arg: '', group: 'groups' },
      'wm.stash': { kind: 'dispatch', dispatcher: 'movetoworkspacesilent', arg: 'special:stash', group: 'deck' },
      'deck.drawLast': { kind: 'shell', group: 'deck' },
      'wm.group.next': { kind: 'dispatch', dispatcher: 'changegroupactive', arg: 'f', group: 'groups' },
      'wm.group.prev': { kind: 'dispatch', dispatcher: 'changegroupactive', arg: 'b', group: 'groups' },
      'wm.group.out': { kind: 'dispatch', dispatcher: 'moveoutofgroup', arg: '', group: 'groups' },
      ...Object.fromEntries(['l', 'r', 'u', 'd'].map(d => [`wm.group.into.${d}`, { kind: 'dispatch', dispatcher: 'moveintogroup', arg: d, group: 'groups' }])),
      'wm.master.swap': { kind: 'dispatch', dispatcher: 'layoutmsg', arg: 'swapwithmaster', group: 'layout' },
      'wm.master.add': { kind: 'dispatch', dispatcher: 'layoutmsg', arg: 'addmaster', group: 'layout' },
      'wm.master.remove': { kind: 'dispatch', dispatcher: 'layoutmsg', arg: 'removemaster', group: 'layout' },
      'wm.master.orientation': { kind: 'dispatch', dispatcher: 'layoutmsg', arg: 'orientationnext', group: 'layout' },
      'wm.master.roll': { kind: 'dispatch', dispatcher: 'layoutmsg', arg: 'rollnext', group: 'layout' },
      'launch.terminal': { kind: 'launch', app: 'terminal', cmd: 'kitty', group: 'apps' },
      'launch.files': { kind: 'launch', app: 'files', cmd: 'skwir', group: 'apps' },
      'launch.browser': { kind: 'launch', app: 'firefox', cmd: 'firefox', group: 'apps' },
      'cmd.screenshot': { kind: 'command', cmd: 'grim -g "$(slurp)" ~/Images/capture.png', group: 'commands', name: 'Capture de zone' },
      'cmd.colorpick': { kind: 'command', cmd: 'hyprpicker -a', group: 'commands', name: 'Pipette' },
      'macro.focus-mode': { kind: 'macro', group: 'macros', name: 'Mode focus', icon: 'target',
        steps: ['wm.ws.3', 'launch.terminal', 'launch.browser', 'notifications.dnd'] },
      'macro.morning': { kind: 'macro', group: 'macros', name: 'Matin', icon: 'sun',
        steps: ['wm.ws.1', 'launch.browser', 'launch.files'] },
      'notifications.dnd': { kind: 'shell', group: 'shell' },
    },
    binds: [
      ['SUPER', 'Space', 'appstack.toggle'], ['SUPER', 'C', 'controls.open'], ['SUPER', 'comma', 'settings.open'],
      ['SUPER', 'Escape', 'session.open'], ['SUPER', 'N', 'notifications.toggle'], ['SUPER', 'D', 'dictation.toggle'],
      ['SUPER', 'K', 'deck.focus'], ['SUPER ALT', 'B', 'bar.focus'],
      ['SUPER', 'Q', 'wm.killactive'], ['SUPER', 'F', 'wm.fullscreen'], ['SUPER', 'M', 'wm.maximize'],
      ['SUPER', 'V', 'wm.togglefloating'], ['SUPER', 'J', 'wm.togglesplit'], ['SUPER', 'L', 'wm.layout'],
      ['SUPER', 'S', 'wm.special'], ['SUPER SHIFT', 'S', 'wm.movetospecial'],
      ['SUPER', 'Left', 'wm.focus.l'], ['SUPER', 'Right', 'wm.focus.r'], ['SUPER', 'Up', 'wm.focus.u'], ['SUPER', 'Down', 'wm.focus.d'],
      ['SUPER SHIFT', 'Left', 'wm.move.l'], ['SUPER SHIFT', 'Right', 'wm.move.r'], ['SUPER SHIFT', 'Up', 'wm.move.u'], ['SUPER SHIFT', 'Down', 'wm.move.d'],
      ...Array.from({ length: 10 }, (_, i) => ['SUPER', String((i + 1) % 10), `wm.ws.${i + 1}`]),
      ...Array.from({ length: 10 }, (_, i) => ['SUPER SHIFT', String((i + 1) % 10), `wm.movetows.${i + 1}`]),
      ['SUPER CTRL', 'P', 'wm.pseudo'], ['SUPER', 'Y', 'wm.pin'], ['SUPER CTRL', 'C', 'wm.center'], ['SUPER SHIFT', 'J', 'wm.swapsplit'],
      ['SUPER SHIFT', 'equal', 'wm.grow'], ['SUPER SHIFT', 'minus', 'wm.shrink'],
      ['SUPER', 'period', 'wm.cyclenext'], ['SUPER SHIFT', 'period', 'wm.cycleprev'], ['SUPER SHIFT', 'BackSpace', 'wm.focuslast'],
      ['SUPER CTRL', 'Right', 'wm.ws.next'], ['SUPER CTRL', 'Left', 'wm.ws.prev'], ['SUPER', 'BackSpace', 'wm.ws.previous'],
      ['SUPER', 'G', 'wm.group.toggle'], ['SUPER', 'Tab', 'wm.stash'], ['SUPER SHIFT', 'Tab', 'deck.drawLast'], ['SUPER', 'grave', 'wm.group.next'], ['SUPER SHIFT', 'grave', 'wm.group.prev'], ['SUPER SHIFT', 'G', 'wm.group.out'],
      ['SUPER CTRL SHIFT', 'Left', 'wm.group.into.l'], ['SUPER CTRL SHIFT', 'Right', 'wm.group.into.r'], ['SUPER CTRL SHIFT', 'Up', 'wm.group.into.u'], ['SUPER CTRL SHIFT', 'Down', 'wm.group.into.d'],
      ['SUPER SHIFT', 'Return', 'wm.master.swap'], ['SUPER', 'equal', 'wm.master.add'], ['SUPER', 'minus', 'wm.master.remove'],
      ['SUPER', 'O', 'wm.master.orientation'], ['SUPER SHIFT', 'O', 'wm.master.roll'],
      ['SUPER', 'Return', 'launch.terminal'], ['SUPER', 'E', 'launch.files'], ['SUPER', 'B', 'launch.browser'],
      ['SUPER SHIFT', 'P', 'cmd.screenshot'], ['SUPER SHIFT', 'C', 'cmd.colorpick'],
      ['SUPER', 'F1', 'macro.focus-mode'],
    ].map(([m, key, action]) => ({ mods: m.split(' '), key, action, origin: 'owned' })),
    jokers: ['macro.focus-mode'],
  };
}

// The Hyprland line for one bind.
export function bindLine(reg, b) {
  const a = reg.actions[b.action];
  const mods = MOD_ORDER.filter(m => b.mods.includes(m)).join(' ');
  if (b.origin === 'adopted' && b.raw) return `bind = ${mods}, ${b.key}, ${b.raw.dispatcher}, ${b.raw.arg}`.trimEnd();
  if (!a) return `# unknown action ${b.action}`;
  if (a.kind === 'dispatch') return `bind = ${mods}, ${b.key}, ${a.dispatcher}${a.arg ? ', ' + a.arg : ','}`;
  const fallback = a.kind === 'launch' || a.kind === 'command' ? ` || ${a.cmd}` : '';
  return `bind = ${mods}, ${b.key}, exec, gnosix-ctl action ${b.action}${fallback}`;
}
export function liveBind(reg, b) {
  // What `hyprctl binds -j` reports for it.
  const line = bindLine(reg, b);
  const m = line.match(/^bind = [^,]*, [^,]+, ([^,]+),?\s?(.*)$/);
  return { modmask: modmask(b.mods), key: b.key, dispatcher: m ? m[1] : '', arg: m ? m[2] : '' };
}

// The block holds the window options and rules first (reg.config: lines), then the binds.
export function blockBody(reg) { return [...(reg.config || []), ...reg.binds.map(b => bindLine(reg, b))].join('\n'); }

// hyprland.conf lines for options ({ 'general:gaps_in': 5, … }) and window rules.
export function confValue(v) { return typeof v === 'boolean' ? (v ? 'true' : 'false') : String(v); }
export function optionLines(opts) { return Object.entries(opts).map(([k, v]) => `${k} = ${confValue(v)}`); }
export function ruleLines(rules, classOf = a => a) {
  const out = [];
  for (const r of rules) {
    const m = `class:^(${classOf(r.app)})$`;
    if (r.float) out.push(`windowrulev2 = float, ${m}`);
    if (r.float && r.w && r.h) out.push(`windowrulev2 = size ${r.w} ${r.h}, ${m}`);
    if (r.ws != null && r.ws !== '') out.push(`windowrulev2 = workspace ${r.ws}${r.silent ? ' silent' : ''}, ${m}`);
    if (r.pin) out.push(`windowrulev2 = pin, ${m}`);
    if (r.pseudo) out.push(`windowrulev2 = pseudo, ${m}`);
  }
  return out;
}
export function signedBlock(reg) {
  const body = blockBody(reg);
  return `# gnosix:begin rev=${reg.rev} sha256=${sha256(body)}\n${body}\n# gnosix:end`;
}

// Find the block in a config file and check its signature.
export function readBlock(conf) {
  const m = conf.match(/^# gnosix:begin rev=(\d+) sha256=([0-9a-f]{64})\n([\s\S]*?)\n?# gnosix:end$/m);
  if (!m) return { found: false };
  const body = m[3];
  return { found: true, rev: +m[1], sig: m[2], body, intact: sha256(body) === m[2] };
}

// Lines changed by hand inside the block: what is there now vs what Gnosix wrote.
export function handEdits(reg, conf) {
  const blk = readBlock(conf);
  if (!blk.found || blk.intact) return [];
  const want = new Set(blockBody(reg).split('\n')), have = blk.body.split('\n');
  const haveSet = new Set(have);
  return [
    ...have.filter(l => !want.has(l)).map(line => ({ change: 'added', line })),
    ...[...want].filter(l => !haveSet.has(l)).map(line => ({ change: 'removed', line })),
  ];
}

export function writeBlock(reg, conf) {
  const blk = signedBlock(reg);
  if (/^# gnosix:begin[\s\S]*?^# gnosix:end$/m.test(conf)) return conf.replace(/^# gnosix:begin[\s\S]*?^# gnosix:end$/m, blk);
  return conf.replace(/\s*$/, '\n\n') + blk + '\n';
}

// Parse the binds a whole config declares (what Hyprland would load).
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

// Classify the live binds against the registry.
export function classify(reg, live) {
  const want = new Map(reg.binds.map(b => [chordKey(b.mods, b.key), b]));
  const rows = [], seen = new Set();
  for (const l of live) {
    const k = l.modmask + ':' + l.key.toLowerCase();
    const b = want.get(k);
    if (!b) { rows.push({ state: 'external', chord: k, live: l }); continue; }
    seen.add(k);
    const exp = liveBind(reg, b);
    const same = exp.dispatcher === l.dispatcher && exp.arg === l.arg;
    rows.push({ state: same ? (b.origin === 'adopted' ? 'adopted' : 'owned') : 'conflict', chord: k, live: l, bind: b });
  }
  for (const [k, b] of want) if (!seen.has(k)) rows.push({ state: 'missing', chord: k, bind: b });
  return rows;
}

// Resolutions offered for a drift row.
export function adopt(reg, row) {
  const mods = modsOf(row.live.modmask);
  const id = `adopted.${mods.join('-').toLowerCase()}-${row.live.key.toLowerCase()}`;
  reg.actions[id] = { kind: 'adopted', group: 'adopted', dispatcher: row.live.dispatcher, arg: row.live.arg };
  reg.binds = reg.binds.filter(b => chordKey(b.mods, b.key) !== row.chord);
  reg.binds.push({ mods, key: row.live.key, action: id, origin: 'adopted', raw: { dispatcher: row.live.dispatcher, arg: row.live.arg } });
  reg.rev++;
  return id;
}
export function release(reg, row) {
  // Leave it to the user's config: Gnosix drops its own bind on that chord.
  reg.binds = reg.binds.filter(b => chordKey(b.mods, b.key) !== row.chord);
  reg.rev++;
}

// Chords already used (to warn while recording a new shortcut).
export function conflictsFor(reg, live, mods, key, except = null) {
  const k = chordKey(mods, key);
  const mine = reg.binds.filter(b => b !== except && chordKey(b.mods, b.key) === k).map(b => ({ by: 'gnosix', action: b.action }));
  const theirs = live.filter(l => l.modmask + ':' + l.key.toLowerCase() === k && !reg.binds.some(b => chordKey(b.mods, b.key) === k))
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
