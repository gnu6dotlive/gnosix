// A small Hyprland: workspaces, dwindle and master layouts, groups, a special
// workspace, floating, pinned, pseudotiled and fullscreen windows, window rules.
// Pure data: no DOM. The page animates the rects it returns; the drop preview runs
// the same code on a clone, so what the preview shows is where the window lands.
//
// Option names follow hyprland.conf (general, dwindle, master, misc, binds,
// input) so a value chosen here can be written back as is.
//
// Tiles hold "slots": a slot is a window id, or a group id ('g1') whose members
// share the slot and show one at a time.

import { freshId } from '../scene/ids.js';
import { check } from '../scene/schema.js';

export const WS_COUNT = 10;
export const SPECIAL = 'special';
// The Deck's stash (decision J2/J3): a hidden special workspace, never shown as
// such (special:stash in Hyprland). Windows there are "folded" into the Deck.
export const STASH = 'stash';
export const ORIENTATIONS = ['left', 'top', 'right', 'bottom', 'center'];

// Ids come from the state (scene/ids.js): no module counter to reset or to
// fall behind a restored layout.
export const newWindowId = wm => freshId('w', Object.keys(wm.windows));
export const newGroupId = wm => freshId('g', Object.keys(wm.groups));

export const WM_DEFAULTS = {
  layout: 'dwindle',
  // general
  gapsIn: 5, gapsOut: 10,
  // dwindle
  forceSplit: 0,            // 0 follows the cursor, 1 always left/top, 2 always right/bottom
  preserveSplit: false,     // keep each split's direction when its box changes shape
  smartSplit: false,        // the cursor's nearest edge picks the split
  splitWidthMultiplier: 1,  // weight of the width when choosing a split by shape
  defaultSplitRatio: 1,     // 0.1–1.9, 1 = halves (Hyprland's scale)
  useActiveForSplits: true, // split the active window rather than the one under the cursor
  // master
  mfact: 0.55, orientation: 'left', newStatus: 'slave', newOnTop: false, dropAtCursor: true,
  // misc
  closeSpecialOnEmpty: true, focusOnClose: 0, // 0 the last focused, 1 the one under the cursor
  newTakesOverFullscreen: 0, // 0 behind, 1 takes over, 2 unfullscreens
  // binds
  workspaceBackAndForth: false,
  // input (8y, Q-22): 0 a click gives the keyboard, 1 it follows the pointer,
  // 2 the pointer hovers and a click gives it, 3 a click on a window does not
  followMouse: 1,
  // decoration (8y): the inactive windows veiled, and how much
  dimInactive: false, dimStrength: 0.2,
  // floating
  floatW: 800, floatH: 560,
  specialScale: 0.92,
};

const leaf = win => ({ kind: 'leaf', win });

function emptyWorkspace(id) {
  return { id, tree: null, order: [], floating: [], fullscreen: null, fsMode: 0, mfact: null, nmaster: 1, orientation: null, lastFocus: null };
}

export function createWM(cfg = {}) {
  const wm = {
    cfg: { ...WM_DEFAULTS, ...cfg },
    windows: {},        // id → { id, app, title, ws, floating, float, pinned, pseudo, group }
    groups: {},         // gid → { members: [ids], active: index }
    ws: {},
    rules: [],          // [{ app, float, ws, silent, w, h, pin, pseudo }]
    active: 1, previous: 1,
    special: false,
    focus: null,
    history: [],
    cursor: null,       // [x, y], set by the page
  };
  for (let i = 1; i <= WS_COUNT; i++) wm.ws[i] = emptyWorkspace(i);
  wm.ws[SPECIAL] = emptyWorkspace(SPECIAL);
  wm.ws[STASH] = emptyWorkspace(STASH);
  wm.stash = [];       // stashed window ids, in Deck order
  return wm;
}

export function cloneWM(wm) { return JSON.parse(JSON.stringify(wm)); }

/* ---------- geometry ---------- */
const inset = (r, d) => ({ x: r.x + d, y: r.y + d, w: Math.max(1, r.w - 2 * d), h: Math.max(1, r.h - 2 * d) });
export const contains = (r, x, y) => x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h;

function splitRect(r, dir, ratio, gap) {
  if (dir === 'h') {
    const w0 = (r.w - gap) * ratio;
    return [{ x: r.x, y: r.y, w: w0, h: r.h }, { x: r.x + w0 + gap, y: r.y, w: r.w - gap - w0, h: r.h }];
  }
  const h0 = (r.h - gap) * ratio;
  return [{ x: r.x, y: r.y, w: r.w, h: h0 }, { x: r.x, y: r.y + h0 + gap, w: r.w, h: r.h - gap - h0 }];
}
function stackRects(r, n, axis, gap) {
  const out = [];
  if (axis === 'v') { const h = (r.h - gap * (n - 1)) / n; for (let i = 0; i < n; i++) out.push({ x: r.x, y: r.y + i * (h + gap), w: r.w, h }); }
  else { const w = (r.w - gap * (n - 1)) / n; for (let i = 0; i < n; i++) out.push({ x: r.x + i * (w + gap), y: r.y, w, h: r.h }); }
  return out;
}
const shapeDir = (r, cfg) => r.w * cfg.splitWidthMultiplier >= r.h ? 'h' : 'v';

function dwindleRects(node, r, gap, out, cfg) {
  if (!node) return;
  node.rect = r;
  if (node.kind === 'leaf') { out[node.win] = r; return; }
  // without preserve_split, a split follows its box's shape (unless toggled by hand)
  if (!cfg.preserveSplit && !node.locked) node.dir = shapeDir(r, cfg);
  const [a, b] = splitRect(r, node.dir, node.ratio, gap);
  dwindleRects(node.a, a, gap, out, cfg);
  dwindleRects(node.b, b, gap, out, cfg);
}

function masterRects(ws, cfg, r, gap, out) {
  const ids = ws.order;
  if (!ids.length) return;
  const nm = Math.max(1, Math.min(ws.nmaster || 1, ids.length));
  const masters = ids.slice(0, nm), stack = ids.slice(nm);
  const o = ws.orientation || cfg.orientation, f = ws.mfact ?? cfg.mfact;
  const place = (list, box, axis) => stackRects(box, list.length, axis, gap).forEach((q, i) => out[list[i]] = q);
  if (!stack.length) { place(masters, r, o === 'top' || o === 'bottom' ? 'h' : 'v'); return; }
  if (o === 'center') {
    const left = stack.filter((_, i) => i % 2 === 1), right = stack.filter((_, i) => i % 2 === 0);
    const mw = (r.w - 2 * gap) * f, sw = (r.w - 2 * gap - mw) / 2;
    if (!left.length) {
      const [m, s] = splitRect(r, 'h', f, gap);
      place(masters, m, 'v'); place(right, s, 'v'); return;
    }
    place(left, { x: r.x, y: r.y, w: sw, h: r.h }, 'v');
    place(masters, { x: r.x + sw + gap, y: r.y, w: mw, h: r.h }, 'v');
    place(right, { x: r.x + sw + gap + mw + gap, y: r.y, w: sw, h: r.h }, 'v');
    return;
  }
  const horiz = o === 'left' || o === 'right';
  const first = o === 'left' || o === 'top';
  const [a, b] = splitRect(r, horiz ? 'h' : 'v', first ? f : 1 - f, gap);
  const m = first ? a : b, s = first ? b : a;
  place(masters, m, horiz ? 'v' : 'h');
  place(stack, s, horiz ? 'v' : 'h');
}

// Rects per slot (tiles) for one workspace.
export function slotRects(wm, wsId, area) {
  const ws = wm.ws[wsId], cfg = wm.cfg, out = {};
  let r = inset(area, cfg.gapsOut);
  if (wsId === SPECIAL) {
    const s = cfg.specialScale;
    r = { x: r.x + r.w * (1 - s) / 2, y: r.y + r.h * (1 - s) / 2, w: r.w * s, h: r.h * s };
  }
  const gap = cfg.gapsIn * 2;
  if (cfg.layout === 'master') masterRects(ws, cfg, r, gap, out);
  else dwindleRects(ws.tree, r, gap, out, cfg);
  return { slots: out, inner: r };
}

// Rects per visible window. Hidden group members get none; a fullscreen window
// gets null (the whole screen) in mode 0, or the work area in mode 1.
export function layoutWorkspace(wm, wsId, area) {
  const ws = wm.ws[wsId], { slots, inner } = slotRects(wm, wsId, area), out = {};
  for (const [slot, r] of Object.entries(slots)) {
    const id = slotWindow(wm, slot);
    if (!id) continue;
    const w = wm.windows[id];
    if (w && w.pseudo) {
      const pw = Math.min(r.w, w.pseudo.w), ph = Math.min(r.h, w.pseudo.h);
      out[id] = { x: r.x + (r.w - pw) / 2, y: r.y + (r.h - ph) / 2, w: pw, h: ph };
    } else out[id] = r;
  }
  for (const id of ws.floating) out[id] = { ...wm.windows[id].float };
  if (ws.fullscreen && wm.windows[ws.fullscreen]) out[ws.fullscreen] = ws.fsMode === 1 ? inner : null;
  return out;
}

/* ---------- slots and groups ---------- */
const isGroup = slot => typeof slot === 'string' && slot.startsWith('g');
export function slotWindow(wm, slot) {
  if (!isGroup(slot)) return slot;
  const g = wm.groups[slot];
  return g ? g.members[g.active] : null;
}
export function slotOfWin(wm, id) { const w = wm.windows[id]; return w && w.group ? w.group : id; }

function findLeaf(node, win, parent = null) {
  if (!node) return null;
  if (node.kind === 'leaf') return node.win === win ? { node, parent } : null;
  return findLeaf(node.a, win, node) || findLeaf(node.b, win, node);
}
function leaves(node, out = []) {
  if (!node) return out;
  if (node.kind === 'leaf') out.push(node.win); else { leaves(node.a, out); leaves(node.b, out); }
  return out;
}
function replaceChild(ws, parent, oldN, newN) {
  if (!parent) { ws.tree = newN; return; }
  if (parent.a === oldN) parent.a = newN; else parent.b = newN;
}
function parentOf(node, child) {
  if (!node || node.kind === 'leaf') return null;
  if (node.a === child || node.b === child) return node;
  return parentOf(node.a, child) || parentOf(node.b, child);
}

export function slotsOf(wm, wsId) {
  const ws = wm.ws[wsId];
  return wm.cfg.layout === 'master' ? ws.order.slice() : leaves(ws.tree);
}
// Visible tiled windows (the active member of each group).
export function tiledIds(wm, wsId) { return slotsOf(wm, wsId).map(s => slotWindow(wm, s)).filter(Boolean); }

// Both structures are kept in step, so switching layout keeps the windows.
function insertSlot(wm, wsId, slot, hint) {
  const ws = wm.ws[wsId], cfg = wm.cfg;
  // master order
  const nm = Math.max(1, ws.nmaster || 1);
  let idx;
  if (hint && hint.master && hint.master.index != null) idx = hint.master.index;
  else {
    let status = cfg.newStatus;
    if (status === 'inherit') status = ws.order.indexOf(slotOfWin(wm, wm.focus)) >= 0 && ws.order.indexOf(slotOfWin(wm, wm.focus)) < nm ? 'master' : 'slave';
    if (status === 'master') idx = 0;
    else idx = cfg.newOnTop ? Math.min(nm, ws.order.length) : ws.order.length;
  }
  ws.order.splice(Math.min(idx, ws.order.length), 0, slot);
  // dwindle tree
  if (!ws.tree) { ws.tree = leaf(slot); return; }
  const d = hint && hint.dwindle;
  let found = d && d.target ? findLeaf(ws.tree, d.target) : null;
  if (!found) {
    const pref = cfg.useActiveForSplits ? slotOfWin(wm, ws.lastFocus) : (d && d.under) || slotOfWin(wm, ws.lastFocus);
    found = (pref && findLeaf(ws.tree, pref)) || findLeaf(ws.tree, leaves(ws.tree).pop());
  }
  const t = found.node, r = t.rect || { w: 16, h: 9 };
  let dir = d && d.dir, second = d && d.second != null ? d.second : null;
  if (!dir) dir = shapeDir(r, cfg);
  if (second == null) second = cfg.forceSplit === 1 ? false : true;
  if (cfg.forceSplit === 1 && !(d && d.dir)) second = false;
  if (cfg.forceSplit === 2 && !(d && d.dir)) second = true;
  const ratio = clampRatio(cfg.defaultSplitRatio) / 2;
  const n = { kind: 'split', dir, ratio: second ? ratio : 1 - ratio, a: second ? leaf(t.win) : leaf(slot), b: second ? leaf(slot) : leaf(t.win), locked: !!(d && d.aim) };
  replaceChild(ws, found.parent, t, n);
}
const clampRatio = r => Math.min(1.9, Math.max(0.1, r));

function removeSlot(wm, wsId, slot) {
  const ws = wm.ws[wsId];
  ws.order = ws.order.filter(w => w !== slot);
  const f = findLeaf(ws.tree, slot);
  if (!f) return;
  if (!f.parent) { ws.tree = null; return; }
  const sib = f.parent.a === f.node ? f.parent.b : f.parent.a;
  replaceChild(ws, parentOf(ws.tree, f.parent), f.parent, sib);
}
function renameSlot(wm, wsId, from, to) {
  const ws = wm.ws[wsId];
  ws.order = ws.order.map(s => s === from ? to : s);
  const f = findLeaf(ws.tree, from);
  if (f) f.node.win = to;
}

/* ---------- operations ---------- */
export function currentWs(wm) { return wm.special ? SPECIAL : wm.active; }

function ruleFor(wm, app) {
  const out = {};
  for (const r of wm.rules) if (r.app === app) Object.assign(out, Object.fromEntries(Object.entries(r).filter(([k, v]) => k !== 'app' && v !== '' && v != null && v !== false)));
  return out;
}

export function openWindow(wm, app, opts = {}) {
  const id = opts.id || newWindowId(wm);
  const rule = opts.noRules ? {} : ruleFor(wm, app);
  let wsId = opts.ws ?? (rule.ws != null ? rule.ws : currentWs(wm));
  if (opts.ws == null && rule.ws === 'special') wsId = SPECIAL;
  const floating = opts.floating ?? !!rule.float;
  const fw = rule.w || wm.cfg.floatW, fh = rule.h || wm.cfg.floatH;
  wm.windows[id] = {
    id, app, title: opts.title || app, ws: wsId, floating, pinned: !!rule.pin && floating,
    float: opts.float || null, pseudo: rule.pseudo ? { w: fw, h: fh } : null, group: null,
  };
  const ws = wm.ws[wsId];
  if (ws.fullscreen && wm.cfg.newTakesOverFullscreen === 2) ws.fullscreen = null;
  const g = opts.hint && opts.hint.group && wm.groups[opts.hint.group];
  if (g && !floating && String(wm.windows[g.members[0]].ws) === String(wsId)) {
    // dropped on a group's tab bar: it joins the group
    g.members.push(id); g.active = g.members.length - 1; wm.windows[id].group = opts.hint.group;
  } else if (floating) {
    ws.floating.push(id);
    if (!wm.windows[id].float) wm.windows[id].float = { x: (opts.area ? opts.area.x + (opts.area.w - fw) / 2 : 560), y: (opts.area ? opts.area.y + (opts.area.h - fh) / 2 : 260), w: fw, h: fh };
  } else insertSlot(wm, wsId, id, opts.hint);
  if (ws.fullscreen && wm.cfg.newTakesOverFullscreen === 1) ws.fullscreen = id;
  const silent = opts.focus === false || (rule.silent && wsId !== currentWs(wm));
  if (!silent) focusWindow(wm, id);
  return id;
}

function detach(wm, id) {
  const w = wm.windows[id], ws = wm.ws[w.ws];
  if (w.group) {
    const g = wm.groups[w.group], gid = w.group;
    const i = g.members.indexOf(id);
    g.members.splice(i, 1);
    if (g.active >= g.members.length) g.active = Math.max(0, g.members.length - 1);
    w.group = null;
    if (!g.members.length) { removeSlot(wm, w.ws, gid); delete wm.groups[gid]; }
  } else if (w.floating) ws.floating = ws.floating.filter(x => x !== id);
  else removeSlot(wm, w.ws, id);
  if (ws.fullscreen === id) ws.fullscreen = null;
}
function attach(wm, id, hint) {
  const w = wm.windows[id];
  if (hint && hint.group && wm.groups[hint.group]) {
    const g = wm.groups[hint.group];
    g.members.push(id); g.active = g.members.length - 1; w.group = hint.group; w.floating = false; w.pinned = false;
    return;
  }
  if (w.floating) wm.ws[w.ws].floating.push(id); else insertSlot(wm, w.ws, id, hint);
}

function fallbackFocus(wm, closedRectsUnderCursor) {
  const cur = currentWs(wm);
  let next = null;
  if (wm.cfg.focusOnClose === 1 && wm.cursor && closedRectsUnderCursor) {
    const [x, y] = wm.cursor;
    next = Object.entries(closedRectsUnderCursor).find(([id, r]) => r && wm.windows[id] && contains(r, x, y))?.[0] || null;
  }
  if (!next) next = wm.history.find(x => wm.windows[x] && wm.windows[x].ws === cur && isVisible(wm, x));
  if (!next) next = tiledIds(wm, cur)[0] || wm.ws[cur].floating[0] || null;
  if (next) focusWindow(wm, next);
}
function isVisible(wm, id) {
  const w = wm.windows[id];
  if (!w) return false;
  if (!w.group) return true;
  const g = wm.groups[w.group];
  return g.members[g.active] === id;
}

export function closeWindow(wm, id, area = null) {
  const w = wm.windows[id];
  if (!w) return;
  const wsId = w.ws;
  detach(wm, id);
  delete wm.windows[id];
  wm.stash = (wm.stash || []).filter(x => x !== id);
  wm.history = wm.history.filter(x => x !== id);
  if (wm.ws[wsId].lastFocus === id) wm.ws[wsId].lastFocus = null;
  if (wsId === SPECIAL && wm.cfg.closeSpecialOnEmpty && !Object.values(wm.windows).some(x => x.ws === SPECIAL)) wm.special = false;
  if (wm.focus === id) {
    wm.focus = null;
    fallbackFocus(wm, area ? layoutWorkspace(wm, currentWs(wm), area) : null);
  }
}

export function focusWindow(wm, id) {
  const w = wm.windows[id];
  if (!w) { wm.focus = null; return; }
  if (w.ws === STASH) return; // a folded window is drawn first, never focused in place
  if (w.ws === SPECIAL) wm.special = true;
  else if (!w.pinned) { if (wm.active !== w.ws) wm.previous = wm.active; wm.active = w.ws; wm.special = false; }
  if (w.group) { const g = wm.groups[w.group]; g.active = g.members.indexOf(id); }
  wm.focus = id;
  wm.ws[w.ws].lastFocus = id;
  wm.history = [id, ...wm.history.filter(x => x !== id)];
}

export function switchWorkspace(wm, n) {
  if (n === 'previous') n = wm.previous;
  else if (n === 'e+1' || n === 'e-1') {
    const used = [...workspacesInUse(wm)].filter(x => x !== SPECIAL).sort((a, b) => a - b);
    if (!used.includes(wm.active)) used.push(wm.active), used.sort((a, b) => a - b);
    const i = used.indexOf(wm.active);
    n = used[(i + (n === 'e+1' ? 1 : -1) + used.length) % used.length];
  } else if (n === wm.active && !wm.special && wm.cfg.workspaceBackAndForth) n = wm.previous;
  n = +n;
  if (n !== wm.active) wm.previous = wm.active;
  // pinned windows travel with the view
  for (const w of Object.values(wm.windows)) if (w.pinned && w.ws !== SPECIAL && w.ws !== n) {
    wm.ws[w.ws].floating = wm.ws[w.ws].floating.filter(x => x !== w.id);
    w.ws = n; wm.ws[n].floating.push(w.id);
  }
  wm.special = false;
  wm.active = n;
  const ws = wm.ws[n];
  const target = ws.lastFocus && wm.windows[ws.lastFocus] ? ws.lastFocus : tiledIds(wm, n)[0] || ws.floating[0] || null;
  wm.focus = null;
  if (target) focusWindow(wm, target);
}

export function toggleSpecial(wm) {
  wm.special = !wm.special;
  const ws = wm.ws[wm.special ? SPECIAL : wm.active];
  const target = ws.lastFocus && wm.windows[ws.lastFocus] ? ws.lastFocus : tiledIds(wm, ws.id)[0] || ws.floating[0] || null;
  wm.focus = null;
  if (target) focusWindow(wm, target);
}

export function moveToWorkspace(wm, id, wsId, follow = false, hint = null) {
  const w = wm.windows[id];
  if (!w || w.ws === wsId) return;
  if (wsId === STASH) { stashWindow(wm, id); return; }
  if (w.ws === STASH) { drawWindow(wm, id, wsId, hint, follow); return; }
  const from = w.ws;
  detach(wm, id);
  w.ws = wsId; w.pinned = false;
  attach(wm, id, hint);
  if (from === SPECIAL && wm.cfg.closeSpecialOnEmpty && !Object.values(wm.windows).some(x => x.ws === SPECIAL)) wm.special = false;
  if (follow) focusWindow(wm, id);
  else if (wm.focus === id) { wm.focus = null; fallbackFocus(wm, null); }
}

// ---- layout memory ---------------------------------------------------------
// The lab remembers each workspace's layout: the tiling structure, the
// floating rects, which window sits where. Saved debounced by the page, read
// back on load. A stored layout is data, never authority: an unknown version
// or an empty window set is refused, and the seed takes over.

// Version 2 (decklabv3): the snapshot carries the whole model the page needs
// back — the stash order and where each stashed window came from included
// (review v3 · 01, defect 3) — and is checked whole before it is applied.
export const LAYOUT_VERSION = 2;

const RECT = { object: { x: 'number', y: 'number', w: 'number', h: 'number' } };
const SIZE = { object: { w: 'number', h: 'number' } };
const WS_KEY = v => (Number.isInteger(v) || typeof v === 'string') ? null : 'expected a workspace id';
const wsKey = (v, path) => WS_KEY(v) && `${path}: ${WS_KEY(v)}`;
function treeCheck(node, path) {
  if (node === null) return null;
  if (!node || typeof node !== 'object') return `${path}: expected a node`;
  if (node.kind === 'leaf') return typeof node.win === 'string' ? null : `${path}.win: expected string`;
  if (node.kind !== 'split') return `${path}.kind: not leaf or split`;
  if (node.dir !== 'h' && node.dir !== 'v') return `${path}.dir: not h or v`;
  if (!(node.ratio > 0 && node.ratio < 1)) return `${path}.ratio: outside (0, 1)`;
  return treeCheck(node.a, path + '.a') || treeCheck(node.b, path + '.b');
}

export const LAYOUT_SCHEMA = { object: {
  v: { oneOf: [LAYOUT_VERSION] },
  active: wsKey, previous: wsKey, special: 'boolean', focus: { nullable: 'string' },
  stash: { array: 'string' },
  ws: { record: { object: {
    tree: treeCheck, order: { array: 'string' }, floating: { array: 'string' },
    fullscreen: { nullable: 'string' }, fsMode: 'number', mfact: { nullable: 'number' },
    nmaster: 'number', orientation: { nullable: 'string' }, lastFocus: { nullable: 'string' },
  } } },
  groups: { record: { object: { members: { array: 'string' }, active: 'number' } } },
  windows: { record: { object: {
    id: 'string', app: 'string', title: { optional: 'string' }, ws: wsKey,
    floating: 'boolean', pinned: 'boolean', float: { nullable: RECT }, pseudo: { nullable: SIZE },
    group: { nullable: 'string' }, stashedFrom: { optional: wsKey },
  } } },
} };

const pick = (o, keys) => Object.fromEntries(keys.filter(k => o[k] !== undefined).map(k => [k, o[k]]));
const leafIds = (n, out = []) => { if (!n) return out; if (n.kind === 'leaf') out.push(n.win); else { leafIds(n.a, out); leafIds(n.b, out); } return out; };
const stripRects = n => n && (n.kind === 'leaf' ? { kind: 'leaf', win: n.win }
  : { ...pick(n, ['kind', 'dir', 'ratio', 'locked']), a: stripRects(n.a), b: stripRects(n.b) });

export function exportLayout(wm) {
  const ws = {};
  for (const [k, s] of Object.entries(wm.ws)) {
    ws[k] = {
      tree: stripRects(s.tree), order: [...s.order], floating: [...s.floating], fullscreen: s.fullscreen,
      fsMode: s.fsMode, mfact: s.mfact, nmaster: s.nmaster, orientation: s.orientation,
      lastFocus: s.lastFocus,
    };
  }
  const windows = {};
  for (const [id, w] of Object.entries(wm.windows)) {
    windows[id] = {
      id: w.id, app: w.app, ...(w.title !== undefined ? { title: w.title } : {}), ws: w.ws,
      floating: !!w.floating, pinned: !!w.pinned, float: w.float || null, pseudo: w.pseudo || null,
      group: w.group || null, ...(w.ws === STASH && w.stashedFrom !== undefined ? { stashedFrom: w.stashedFrom } : {}),
    };
  }
  const groups = Object.fromEntries(Object.entries(wm.groups).map(([g, x]) => [g, { members: [...x.members], active: x.active }]));
  return { v: LAYOUT_VERSION, active: wm.active, previous: wm.previous, special: !!wm.special, focus: wm.focus,
    stash: [...stashList(wm)], ws, groups, windows };
}

// Every reference must resolve; the first that does not refuses the snapshot.
export function layoutErrors(data) {
  const errors = check(LAYOUT_SCHEMA, data);
  if (errors.length) return errors;
  const ids = Object.keys(data.windows);
  if (!ids.length) errors.push('$.windows: empty');
  const slot = id => !!data.windows[id] || !!data.groups[id];
  for (const [id, w] of Object.entries(data.windows)) {
    if (w.id !== id) errors.push(`$.windows.${id}.id: differs from its key`);
    if (!data.ws[w.ws]) errors.push(`$.windows.${id}.ws: no workspace ${w.ws}`);
    if (w.group && !data.groups[w.group]) errors.push(`$.windows.${id}.group: no group ${w.group}`);
    if (w.group && !data.groups[w.group]?.members.includes(id)) errors.push(`$.windows.${id}.group: not a member of ${w.group}`);
    if (w.stashedFrom !== undefined && w.ws !== STASH) errors.push(`$.windows.${id}.stashedFrom: not stashed`);
  }
  for (const [g, x] of Object.entries(data.groups)) {
    if (!x.members.length) errors.push(`$.groups.${g}: empty`);
    if (!(x.active >= 0 && x.active < x.members.length)) errors.push(`$.groups.${g}.active: out of range`);
    for (const m of x.members) if (data.windows[m]?.group !== g) errors.push(`$.groups.${g}: ${m} is not in it`);
  }
  for (const [k, s] of Object.entries(data.ws)) {
    for (const id of [...s.order, ...s.floating, ...leafIds(s.tree)]) if (!slot(id)) errors.push(`$.ws.${k}: unknown slot ${id}`);
    if (s.fullscreen && !slot(s.fullscreen)) errors.push(`$.ws.${k}.fullscreen: unknown slot`);
  }
  for (const id of data.stash) if (data.windows[id]?.ws !== STASH) errors.push(`$.stash: ${id} is not stashed`);
  if (new Set(data.stash).size !== data.stash.length) errors.push('$.stash: a window twice');
  if (!data.ws[data.active]) errors.push('$.active: no such workspace');
  if (data.focus !== null && !data.windows[data.focus]) errors.push('$.focus: no such window');
  return errors;
}

// Apply a snapshot: all of it, or nothing (returns false and leaves wm as it was).
export function importLayout(wm, data) {
  if (layoutErrors(data).length) return false;
  const copy = JSON.parse(JSON.stringify(data));
  wm.windows = copy.windows;
  wm.groups = copy.groups;
  wm.ws = {};
  for (const [k, s] of Object.entries(copy.ws)) wm.ws[k] = { ...emptyWorkspace(isNaN(k) ? k : Number(k)), ...s };
  for (const k of [...Array.from({ length: WS_COUNT }, (_, i) => i + 1), SPECIAL, STASH]) if (!wm.ws[k]) wm.ws[k] = emptyWorkspace(k);
  wm.stash = copy.stash;
  stashList(wm);
  wm.active = copy.active;
  wm.previous = wm.ws[copy.previous] ? copy.previous : copy.active;
  wm.special = copy.special;
  wm.history = [];
  // one rule for the fallback focus (review v3 · 01, defect 7): a visible
  // window on the current workspace, never a stashed or hidden one
  wm.focus = null;
  if (copy.focus && wm.windows[copy.focus].ws !== STASH && isVisible(wm, copy.focus)) wm.focus = copy.focus;
  else fallbackFocus(wm, null);
  return true;
}

// Re-tile a window at a drop point (Super+drag, or a running card dropped).
export function moveWindowTo(wm, id, wsId, hint) {
  const w = wm.windows[id];
  if (!w) return;
  if (w.ws === STASH) wm.stash = wm.stash.filter(x => x !== id);
  detach(wm, id);
  w.ws = wsId; w.floating = false; w.pinned = false;
  attach(wm, id, hint);
  focusWindow(wm, id);
}

// A live move edits the workspace as the pointer travels (the neighbours
// reflow around the target). The snapshot taken when the grab starts is the
// cancel path: restoring it puts every window back, exactly.
export function snapshotLayout(wm, wsId) {
  // a live pass over a tab bar joins a group: the groups and each window's
  // membership are part of the layout, or a cancel leaves a window twice
  return JSON.stringify({
    ws: wm.ws[wsId],
    groups: wm.groups,
    wins: Object.fromEntries(Object.entries(wm.windows).map(([id, w]) => [id, { float: w.float || null, group: w.group || null, floating: !!w.floating, pinned: !!w.pinned }])),
  });
}

export function restoreLayout(wm, wsId, snap) {
  let data;
  try { data = JSON.parse(snap); } catch (e) { return false; }
  if (!data || !data.ws) return false;
  wm.ws[wsId] = JSON.parse(JSON.stringify(data.ws));
  if (data.groups) wm.groups = JSON.parse(JSON.stringify(data.groups));
  for (const [id, f] of Object.entries(data.wins || {})) {
    const w = wm.windows[id];
    if (!w) continue;
    w.float = f.float ? { ...f.float } : null;
    w.floating = f.floating; w.pinned = f.pinned;
    w.group = f.group;
  }
  if (wm.focus && !wm.windows[wm.focus]) wm.focus = data.ws.lastFocus || null;
  return true;
}

export function toggleFloating(wm, id, area) {
  const w = wm.windows[id];
  if (!w) return;
  const rects = layoutWorkspace(wm, w.ws, area);
  detach(wm, id);
  w.floating = !w.floating;
  if (!w.floating) w.pinned = false;
  if (w.floating && !w.float) {
    const r = rects[id] || { x: area.x + area.w / 4, y: area.y + area.h / 4, w: area.w / 2, h: area.h / 2 };
    const ww = Math.max(320, r.w * 0.8), hh = Math.max(220, r.h * 0.8);
    // centred on its tile, but kept on screen (a small tile near an edge would
    // push a minimum-size float out of the area)
    const fw = Math.min(ww, area.w), fh = Math.min(hh, area.h);
    const fx = Math.min(Math.max(r.x + (r.w - fw) / 2, area.x), area.x + area.w - fw);
    const fy = Math.min(Math.max(r.y + (r.h - fh) / 2, area.y), area.y + area.h - fh);
    w.float = { x: fx, y: fy, w: fw, h: fh };
  }
  attach(wm, id, null);
  focusWindow(wm, id);
}
export function togglePin(wm, id) {
  const w = wm.windows[id];
  if (!w || !w.floating || w.ws === STASH) return false;
  w.pinned = !w.pinned;
  return true;
}
export function togglePseudo(wm, id, area) {
  const w = wm.windows[id];
  if (!w || w.floating) return;
  if (w.pseudo) { w.pseudo = null; return; }
  const r = layoutWorkspace(wm, w.ws, area)[id] || { w: wm.cfg.floatW, h: wm.cfg.floatH };
  w.pseudo = { w: Math.round(r.w * 0.7), h: Math.round(r.h * 0.7) };
}
export function centerWindow(wm, id, area) {
  const w = wm.windows[id];
  if (!w || !w.floating) return;
  w.float.x = area.x + (area.w - w.float.w) / 2; w.float.y = area.y + (area.h - w.float.h) / 2;
}
export function moveActive(wm, id, dx, dy) { const w = wm.windows[id]; if (w && w.floating) { w.float.x += dx; w.float.y += dy; } }

export function toggleFullscreen(wm, id, mode = 0) {
  const w = wm.windows[id];
  if (!w) return;
  const ws = wm.ws[w.ws];
  if (ws.fullscreen === id && ws.fsMode === mode) ws.fullscreen = null;
  else { ws.fullscreen = id; ws.fsMode = mode; }
}

export function toggleSplit(wm, id) {
  const ws = wm.ws[wm.windows[id]?.ws];
  if (!ws) return;
  const f = findLeaf(ws.tree, slotOfWin(wm, id));
  if (f && f.parent) { f.parent.dir = f.parent.dir === 'h' ? 'v' : 'h'; f.parent.locked = true; }
}
export function swapSplit(wm, id) {
  const ws = wm.ws[wm.windows[id]?.ws];
  if (!ws) return;
  const f = findLeaf(ws.tree, slotOfWin(wm, id));
  if (f && f.parent) { const p = f.parent; [p.a, p.b] = [p.b, p.a]; p.ratio = 1 - p.ratio; }
}

export function swapWindows(wm, a, b) {
  const wa = wm.windows[a], wb = wm.windows[b];
  if (!wa || !wb || wa.ws !== wb.ws || wa.floating || wb.floating) return;
  const ws = wm.ws[wa.ws], sa = slotOfWin(wm, a), sb = slotOfWin(wm, b);
  if (sa === sb) return;
  const la = findLeaf(ws.tree, sa), lb = findLeaf(ws.tree, sb);
  if (la && lb) { la.node.win = sb; lb.node.win = sa; }
  const ia = ws.order.indexOf(sa), ib = ws.order.indexOf(sb);
  if (ia >= 0 && ib >= 0) { ws.order[ia] = sb; ws.order[ib] = sa; }
}

/* ---------- the stash ---------- */
// Fold a window into the Deck's stash: it leaves its workspace (and group), keeps
// its floating state, and remembers where it came from.
export function stashWindow(wm, id, at = null) {
  const w = wm.windows[id];
  if (!w || w.ws === STASH) return false;
  const from = w.ws;
  detach(wm, id);
  w.stashedFrom = from; w.ws = STASH; w.pinned = false;
  attach(wm, id, null);
  wm.stash = wm.stash.filter(x => x !== id);
  wm.stash.splice(at == null ? wm.stash.length : Math.min(at, wm.stash.length), 0, id);
  if (from === SPECIAL && wm.cfg.closeSpecialOnEmpty && !Object.values(wm.windows).some(x => x.ws === SPECIAL)) wm.special = false;
  if (wm.focus === id) { wm.focus = null; fallbackFocus(wm, null); }
  return true;
}
// Draw it back: onto wsId (decision J2: where I am), at a drop hint if any.
export function drawWindow(wm, id, wsId, hint = null, focus = true) {
  const w = wm.windows[id];
  if (!w || w.ws !== STASH) return false;
  detach(wm, id);
  w.ws = wsId; delete w.stashedFrom;
  // a drop hint is a tile (the preview showed one): a floating window lands tiled
  if (hint) { w.floating = false; w.pinned = false; }
  attach(wm, id, hint);
  wm.stash = wm.stash.filter(x => x !== id);
  if (focus) focusWindow(wm, id);
  return true;
}
// The stash in Deck order, reconciled with the windows actually there.
export function stashList(wm) {
  const there = Object.values(wm.windows).filter(w => w.ws === STASH).map(w => w.id);
  wm.stash = [...wm.stash.filter(id => there.includes(id)), ...there.filter(id => !wm.stash.includes(id))];
  return wm.stash;
}
export function reorderStash(wm, id, to) {
  stashList(wm);
  const list = wm.stash.filter(x => x !== id);
  list.splice(Math.max(0, Math.min(to, list.length)), 0, id);
  wm.stash = list;
}

/* ---------- master layout messages ---------- */
export function layoutMsg(wm, msg) {
  const ws = wm.ws[currentWs(wm)], f = wm.focus, slot = f ? slotOfWin(wm, f) : null;
  switch (msg) {
    case 'swapwithmaster': {
      const i = ws.order.indexOf(slot);
      if (i > 0) { [ws.order[0], ws.order[i]] = [ws.order[i], ws.order[0]]; }
      else if (i === 0 && ws.order.length > 1) { [ws.order[0], ws.order[1]] = [ws.order[1], ws.order[0]]; }
      break;
    }
    case 'addmaster': ws.nmaster = Math.min(ws.order.length, (ws.nmaster || 1) + 1); break;
    case 'removemaster': ws.nmaster = Math.max(1, (ws.nmaster || 1) - 1); break;
    case 'orientationnext': case 'orientationprev': {
      const cur = ORIENTATIONS.indexOf(ws.orientation || wm.cfg.orientation);
      ws.orientation = ORIENTATIONS[(cur + (msg === 'orientationnext' ? 1 : -1) + ORIENTATIONS.length) % ORIENTATIONS.length];
      break;
    }
    case 'rollnext': if (ws.order.length > 1) ws.order.push(ws.order.shift()); break;
    case 'rollprev': if (ws.order.length > 1) ws.order.unshift(ws.order.pop()); break;
  }
}

/* ---------- groups (tabbed) ---------- */
export function toggleGroup(wm, id) {
  const w = wm.windows[id];
  if (!w || w.floating) return;
  if (w.group) {
    // dissolve: every member becomes its own tile again, beside the slot
    const gid = w.group, g = wm.groups[gid], members = g.members.slice();
    const keep = members[g.active];
    renameSlot(wm, w.ws, gid, keep);
    delete wm.groups[gid];
    for (const m of members) wm.windows[m].group = null;
    for (const m of members) if (m !== keep) insertSlot(wm, w.ws, m, { dwindle: { target: keep } });
    return;
  }
  const gid = newGroupId(wm);
  wm.groups[gid] = { members: [id], active: 0 };
  w.group = gid;
  renameSlot(wm, w.ws, id, gid);
}
export function changeGroupActive(wm, id, d) {
  const w = wm.windows[id];
  if (!w || !w.group) return;
  const g = wm.groups[w.group];
  g.active = (g.active + (d > 0 ? 1 : -1) + g.members.length) % g.members.length;
  focusWindow(wm, g.members[g.active]);
}
export function moveIntoGroup(wm, id, targetId) {
  const t = wm.windows[targetId], w = wm.windows[id];
  if (!t || !w || !t.group || id === targetId || w.group === t.group) return false;
  detach(wm, id);
  w.ws = t.ws; w.floating = false;
  attach(wm, id, { group: t.group });
  focusWindow(wm, id);
  return true;
}
export function moveOutOfGroup(wm, id) {
  const w = wm.windows[id];
  if (!w || !w.group) return;
  const gid = w.group;
  detach(wm, id);
  insertSlot(wm, w.ws, id, wm.groups[gid] ? { dwindle: { target: gid } } : null);
  focusWindow(wm, id);
}

/* ---------- resize ---------- */
// edges ({ l, r, t, b }): the border grabbed. A tile's edge belongs to one divider:
// the nearest ancestor split along that axis with the window on the edge's side.
export function resizeTiled(wm, id, dx, dy, area, edges = null) {
  const w = wm.windows[id];
  if (!w) return;
  const ws = wm.ws[w.ws];
  if (w.floating) {
    w.float.w = Math.max(200, w.float.w + dx); w.float.h = Math.max(140, w.float.h + dy);
    return;
  }
  slotRects(wm, w.ws, area); // fills node rects
  const slot = slotOfWin(wm, id);
  if (wm.cfg.layout === 'master') {
    const o = ws.orientation || wm.cfg.orientation;
    const isMaster = ws.order.indexOf(slot) < Math.max(1, ws.nmaster || 1);
    const d = o === 'left' ? (isMaster ? dx : -dx) / area.w : o === 'right' ? (isMaster ? -dx : dx) / area.w
      : o === 'top' ? (isMaster ? dy : -dy) / area.h : o === 'bottom' ? (isMaster ? -dy : dy) / area.h : (isMaster ? 2 * Math.abs(dx) * Math.sign(dx) : -dx) / area.w;
    ws.mfact = Math.min(0.9, Math.max(0.1, (ws.mfact ?? wm.cfg.mfact) + d));
    return;
  }
  // a drag holds the divider it grabbed (edges.held), even if splits flip under it
  const held = edges ? (edges.held ||= {}) : {};
  for (const [axis, dd] of [['h', dx], ['v', dy]]) {
    if (!dd) continue;
    let p = held[axis] && held[axis].dir === axis && containsNode(ws.tree, held[axis]) ? held[axis] : null;
    if (!p) {
      const side = !edges ? null : axis === 'h' ? (edges.r ? 'a' : edges.l ? 'b' : null) : (edges.b ? 'a' : edges.t ? 'b' : null);
      if (edges && !side) continue;
      let child = findLeaf(ws.tree, slot)?.node;
      p = parentOf(ws.tree, child);
      while (p && !(p.dir === axis && (!side || p[side] === child))) { child = p; p = parentOf(ws.tree, p); }
      if (!p) continue;
      if (edges) held[axis] = p;
    }
    // the divider follows the pointer: the split's own box, minus its gap
    const size = (p.dir === 'h' ? p.rect.w : p.rect.h) - wm.cfg.gapsIn * 2;
    p.ratio = Math.min(0.9, Math.max(0.1, p.ratio + dd / Math.max(1, size)));
  }
}
function containsNode(node, target) {
  if (!node) return false;
  if (node === target) return true;
  return node.kind === 'split' && (containsNode(node.a, target) || containsNode(node.b, target));
}

/* ---------- drop targets ---------- */
// Where would a window land if dropped at (x, y)? The hint plus the future rect,
// computed on a clone. Over a group's tab bar (its top `bar` px), it joins the group.
export function dropHint(wm, wsId, area, x, y, movingId = null, bar = 0) {
  const probe = cloneWM(wm);
  if (movingId && probe.windows[movingId]) {
    const w = probe.windows[movingId];
    detach(probe, movingId);
    w.ws = wsId; w.floating = false; w.pinned = false;
  }
  const { slots } = slotRects(probe, wsId, area);
  const list = slotsOf(probe, wsId);
  let hint;
  const over = list.find(s => slots[s] && contains(slots[s], x, y)) || null;
  if (over && isGroup(over) && bar > 0 && y < slots[over].y + bar) hint = { group: over };
  else if (probe.cfg.layout === 'master') {
    const order = probe.ws[wsId].order;
    if (!order.length || !probe.cfg.dropAtCursor) hint = { master: null };
    else if (!over) hint = { master: { index: order.length } };
    else {
      const i = order.indexOf(over), r = slots[over], o = probe.ws[wsId].orientation || probe.cfg.orientation;
      const after = o === 'top' || o === 'bottom' ? x > r.x + r.w / 2 : y > r.y + r.h / 2;
      hint = { master: { index: i + (after ? 1 : 0) } };
    }
  } else if (!over) hint = { dwindle: null };
  else {
    const r = slots[over];
    const fx = (x - r.x) / r.w - 0.5, fy = (y - r.y) / r.h - 0.5;
    // a drag always aims: the nearest edge of the tile, scaled by its shape
    const dir = Math.abs(fx) * r.w >= Math.abs(fy) * r.h ? 'h' : 'v';
    const second = dir === 'h' ? fx >= 0 : fy >= 0;
    hint = { dwindle: { target: over, dir, second, aim: true } };
  }
  const id = movingId || '__drop__';
  if (!probe.windows[id]) probe.windows[id] = { id, app: '', title: '', ws: wsId, floating: false, float: null, group: null };
  attach(probe, id, hint);
  if (hint.group) { const g = probe.groups[hint.group]; g.active = g.members.indexOf(id); }
  const after = layoutWorkspace(probe, wsId, area);
  return { hint, rect: after[id], rects: after };
}

// The hint Hyprland would use when a window opens with the cursor at (x, y):
// dwindle splits by force_split / smart_split, master by new_status.
export function openHint(wm, wsId, area, x, y) {
  if (wm.cfg.layout === 'master') return null;
  const { slots } = slotRects(wm, wsId, area);
  const list = slotsOf(wm, wsId);
  const under = x == null ? null : list.find(s => slots[s] && contains(slots[s], x, y)) || null;
  const target = wm.cfg.useActiveForSplits ? (slotOfWin(wm, wm.ws[wsId].lastFocus) || under) : (under || slotOfWin(wm, wm.ws[wsId].lastFocus));
  if (!target || !slots[target]) return null;
  const r = slots[target];
  if (wm.cfg.smartSplit && under === target) {
    const fx = (x - r.x) / r.w - 0.5, fy = (y - r.y) / r.h - 0.5;
    const dir = Math.abs(fx) * r.w >= Math.abs(fy) * r.h ? 'h' : 'v';
    return { dwindle: { target, dir, second: dir === 'h' ? fx >= 0 : fy >= 0, aim: true } };
  }
  const dir = shapeDir(r, wm.cfg);
  let second = true;
  if (wm.cfg.forceSplit === 1) second = false;
  else if (wm.cfg.forceSplit === 0 && under === target && x != null) second = dir === 'h' ? x >= r.x + r.w / 2 : y >= r.y + r.h / 2;
  return { dwindle: { target, dir, second } };
}

/* ---------- focus helpers ---------- */
export function windowInDirection(rects, fromId, dir) {
  const a = rects[fromId];
  if (!a) return null;
  const cx = a.x + a.w / 2, cy = a.y + a.h / 2;
  let best = null, bestCost = Infinity;
  for (const [id, r] of Object.entries(rects)) {
    if (id === fromId || !r) continue;
    const bx = r.x + r.w / 2, by = r.y + r.h / 2;
    let primary, secondary, overlap;
    const ov = (a0, a1, b0, b1) => Math.min(a1, b1) - Math.max(a0, b0);
    if (dir === 'l') { if (r.x + r.w > a.x + 1) continue; primary = a.x - (r.x + r.w); secondary = Math.abs(by - cy); overlap = ov(a.y, a.y + a.h, r.y, r.y + r.h); }
    else if (dir === 'r') { if (r.x < a.x + a.w - 1) continue; primary = r.x - (a.x + a.w); secondary = Math.abs(by - cy); overlap = ov(a.y, a.y + a.h, r.y, r.y + r.h); }
    else if (dir === 'u') { if (r.y + r.h > a.y + 1) continue; primary = a.y - (r.y + r.h); secondary = Math.abs(bx - cx); overlap = ov(a.x, a.x + a.w, r.x, r.x + r.w); }
    else { if (r.y < a.y + a.h - 1) continue; primary = r.y - (a.y + a.h); secondary = Math.abs(bx - cx); overlap = ov(a.x, a.x + a.w, r.x, r.x + r.w); }
    const cost = (overlap > 0 ? 0 : 100000) + Math.max(0, primary) * 2 + secondary;
    if (cost < bestCost) { bestCost = cost; best = id; }
  }
  return best;
}
// cyclenext / cycleprev: through the visible windows of the workspace, in order.
export function cycleWindow(wm, d) {
  const cur = currentWs(wm), list = [...tiledIds(wm, cur), ...wm.ws[cur].floating];
  if (!list.length) return;
  const i = list.indexOf(wm.focus);
  focusWindow(wm, list[(i + (d > 0 ? 1 : -1) + list.length) % list.length]);
}
// focuscurrentorlast
export function focusLast(wm) {
  const last = wm.history.find(id => id !== wm.focus && wm.windows[id] && wm.windows[id].ws !== STASH);
  if (last) focusWindow(wm, last);
}

export function workspacesInUse(wm) {
  const used = new Set();
  for (const w of Object.values(wm.windows)) if (w.ws !== STASH) used.add(w.ws);
  return used;
}

/* ---------- invariants (used by the tests and the lab's live checks) ---------- */
function keepTree(tree) {
  const kept = [];
  (function walk(n) { if (!n) return; kept.push([n, n.dir, n.rect]); walk(n.a); walk(n.b); })(tree);
  return () => { for (const [n, d, r] of kept) { if (d === undefined) delete n.dir; else n.dir = d; if (r === undefined) delete n.rect; else n.rect = r; } };
}
export function checkInvariants(wm, area) {
  const errors = [];
  const seen = new Map();
  const note = (id, where) => { if (seen.has(id)) errors.push(`${id} twice: ${seen.get(id)} and ${where}`); seen.set(id, where); };
  for (const [wsId, ws] of Object.entries(wm.ws)) {
    const treeSlots = leaves(ws.tree).sort(), orderSlots = ws.order.slice().sort();
    if (JSON.stringify(treeSlots) !== JSON.stringify(orderSlots)) errors.push(`ws ${wsId}: tree and order differ`);
    for (const s of ws.order) {
      if (isGroup(s)) {
        const g = wm.groups[s];
        if (!g) { errors.push(`ws ${wsId}: dangling group ${s}`); continue; }
        if (!g.members.length) errors.push(`group ${s} empty`);
        for (const m of g.members) { note(m, `group ${s}`); if (wm.windows[m]?.group !== s) errors.push(`${m} not marked in ${s}`); if (String(wm.windows[m]?.ws) !== String(wsId)) errors.push(`${m} ws mismatch`); }
      } else {
        note(s, `tile ws ${wsId}`);
        if (!wm.windows[s]) errors.push(`ws ${wsId}: dangling tile ${s}`);
        else if (String(wm.windows[s].ws) !== String(wsId)) errors.push(`${s} ws mismatch`);
      }
    }
    for (const f of ws.floating) { note(f, `floating ws ${wsId}`); if (!wm.windows[f]?.floating) errors.push(`${f} listed floating`); }
  }
  for (const id of Object.keys(wm.windows)) if (!seen.has(id)) errors.push(`${id} lost`);
  for (const w of Object.values(wm.windows)) if (w.pinned && !w.floating) errors.push(`${w.id} pinned but tiled`);
  if (wm.focus && !wm.windows[wm.focus]) errors.push('focus on a closed window');
  const st = stashList(wm);
  if (new Set(st).size !== st.length) errors.push('stash lists a window twice');
  for (const id of st) if (wm.windows[id]?.ws !== STASH) errors.push(`${id} listed in the stash`);
  if (wm.focus && wm.windows[wm.focus]?.ws === STASH) errors.push('focus on a folded window');
  if (area) for (const wsId of Object.keys(wm.ws)) {
    if (wsId === STASH) continue;
    // a check reads: the layout it measures writes each split's shape and
    // box into the tree, so they are put back (8s: the sidebar checks twice
    // a second, in the main output's area, every workspace)
    const back = keepTree(wm.ws[wsId].tree);
    const rects = layoutWorkspace(wm, wsId === SPECIAL ? SPECIAL : +wsId, area);
    back();
    const ids = tiledIds(wm, wsId === SPECIAL ? SPECIAL : +wsId).filter(id => !wm.windows[id].pseudo && wm.ws[wsId].fullscreen !== id);
    for (let i = 0; i < ids.length; i++) {
      const a = rects[ids[i]];
      if (!a || a.w < 1 || a.h < 1) { errors.push(`${ids[i]} has no room`); continue; }
      if (a.x < area.x - 0.5 || a.y < area.y - 0.5 || a.x + a.w > area.x + area.w + 0.5 || a.y + a.h > area.y + area.h + 0.5) errors.push(`${ids[i]} outside the area`);
      for (let j = i + 1; j < ids.length; j++) {
        const b = rects[ids[j]];
        if (b && a.x < b.x + b.w - 0.01 && b.x < a.x + a.w - 0.01 && a.y < b.y + b.h - 0.01 && b.y < a.y + a.h - 0.01) errors.push(`${ids[i]} overlaps ${ids[j]}`);
      }
    }
  }
  return errors;
}
