import test from 'node:test';
import assert from 'node:assert/strict';
import * as W from '../src/wm.js';

const AREA = { x: 0, y: 0, w: 1600, h: 900 };
const fresh = cfg => { W.resetIds(); return W.createWM({ gapsIn: 0, gapsOut: 0, ...cfg }); };
const ok = wm => assert.deepEqual(W.checkInvariants(wm, AREA), []);
const rects = (wm, ws = W.currentWs(wm)) => W.layoutWorkspace(wm, ws, AREA);
const open = (wm, n, opts = {}) => {
  const ids = [];
  for (let i = 0; i < n; i++) {
    W.layoutWorkspace(wm, W.currentWs(wm), AREA); // node rects, as the page does each frame
    ids.push(W.openWindow(wm, 'app' + i, opts));
  }
  return ids;
};

/* ---------- dwindle ---------- */
test('force_split 1 puts the new window left/top, 2 right/bottom', () => {
  for (const [fs, newLeft] of [[1, true], [2, false]]) {
    const wm = fresh({ forceSplit: fs });
    const [a, b] = open(wm, 2);
    const r = rects(wm);
    assert.equal(r[b].x < r[a].x, newLeft, `force_split ${fs}`);
    ok(wm);
  }
});

test('default_split_ratio sizes the first split (Hyprland scale, 1 = halves)', () => {
  const wm = fresh({ defaultSplitRatio: 1.4, forceSplit: 2 });
  const [a, b] = open(wm, 2);
  const r = rects(wm);
  assert.ok(Math.abs(r[a].w - 1600 * 0.7) < 1, `old window ${r[a].w}`);
  assert.ok(Math.abs(r[b].w - 1600 * 0.3) < 1);
});

test('preserve_split keeps a direction when the box changes shape; without it the shape decides', () => {
  for (const preserve of [true, false]) {
    const wm = fresh({ preserveSplit: preserve, forceSplit: 2 });
    const [a, b, c] = open(wm, 3);
    // a | (b / c): c split b vertically in a tall box
    const before = rects(wm);
    assert.ok(before[c].y > before[b].y);
    W.closeWindow(wm, a);
    // b and c now share the whole wide screen
    const after = rects(wm);
    if (preserve) assert.ok(after[c].y > after[b].y, 'kept vertical');
    else assert.ok(after[c].x > after[b].x, 're-split by shape');
    ok(wm);
  }
});

test('togglesplit locks a split even without preserve_split', () => {
  const wm = fresh({ forceSplit: 2 });
  const [a, b] = open(wm, 2);
  W.toggleSplit(wm, b);
  const r = rects(wm);
  assert.ok(r[b].y > r[a].y, 'now stacked');
  ok(wm);
});

test('split_width_multiplier makes a wide box split vertically', () => {
  const wm = fresh({ splitWidthMultiplier: 0.4, forceSplit: 2 });
  const [a, b] = open(wm, 2);
  const r = rects(wm);
  assert.ok(r[b].y > r[a].y, '1600 * 0.4 < 900');
});

test('smart_split: the cursor\'s nearest edge picks the side', () => {
  const wm = fresh({ smartSplit: true });
  const [a] = open(wm, 1);
  rects(wm);
  const hint = W.openHint(wm, 1, AREA, 800, 880); // near the bottom edge
  const b = W.openWindow(wm, 'x', { hint });
  const r = rects(wm);
  assert.ok(r[b].y > r[a].y && r[b].x === r[a].x);
  ok(wm);
});

test('use_active_for_splits off splits the window under the cursor', () => {
  const wm = fresh({ useActiveForSplits: false, forceSplit: 2 });
  const [a, b] = open(wm, 2);
  W.focusWindow(wm, b);
  rects(wm);
  const hint = W.openHint(wm, 1, AREA, 100, 450); // over a, b is active
  const c = W.openWindow(wm, 'x', { hint });
  const r = rects(wm);
  assert.ok(r[c].x < 800, 'c took half of a');
  assert.equal(r[b].w, 800, 'b untouched');
  ok(wm);
});

test('swapsplit swaps the two halves; pseudotile centres a smaller window in its tile', () => {
  const wm = fresh({ forceSplit: 2 });
  const [a, b] = open(wm, 2);
  W.swapSplit(wm, a);
  assert.ok(rects(wm)[a].x > rects(wm)[b].x);
  W.togglePseudo(wm, a, AREA);
  const r = rects(wm);
  assert.ok(r[a].w < 800 && r[a].x > 800, 'pseudo stays inside its tile');
  ok(wm);
});

/* ---------- master ---------- */
for (const o of W.ORIENTATIONS) test(`master orientation ${o} tiles without overlap`, () => {
  const wm = fresh({ layout: 'master', orientation: o });
  open(wm, 5);
  ok(wm);
});

test('master: nmaster, new_status, new_on_top, swapwithmaster, roll', () => {
  const wm = fresh({ layout: 'master', newStatus: 'master' });
  const [a, b] = open(wm, 2);
  assert.equal(wm.ws[1].order[0], b, 'new_status master');
  wm.cfg.newStatus = 'slave'; wm.cfg.newOnTop = true;
  const c = W.openWindow(wm, 'c');
  assert.deepEqual(wm.ws[1].order, [b, c, a], 'new_on_top: first of the stack');
  W.focusWindow(wm, a);
  W.layoutMsg(wm, 'swapwithmaster');
  assert.equal(wm.ws[1].order[0], a);
  W.layoutMsg(wm, 'addmaster');
  const r = rects(wm);
  assert.equal(r[a].w, r[c].w, 'two masters share the column');
  W.layoutMsg(wm, 'rollnext');
  assert.equal(wm.ws[1].order.at(-1), a);
  W.layoutMsg(wm, 'orientationnext');
  assert.equal(wm.ws[1].orientation, 'top');
  ok(wm);
});

test('master drop_at_cursor off appends whatever the cursor', () => {
  const wm = fresh({ layout: 'master', dropAtCursor: false });
  open(wm, 3);
  const { hint } = W.dropHint(wm, 1, AREA, 10, 10);
  assert.deepEqual(hint, { master: null });
});

/* ---------- groups ---------- */
test('groups: one slot, one visible member, cycle, drop into the tab bar, leave', () => {
  const wm = fresh({ forceSplit: 2 });
  const [a, b, c] = open(wm, 3);
  W.toggleGroup(wm, a);
  const gid = wm.windows[a].group;
  const r0 = W.slotRects(wm, 1, AREA).slots[gid];
  const { hint, rect } = W.dropHint(wm, 1, AREA, r0.x + 20, r0.y + 5, c, 24);
  assert.deepEqual(hint, { group: gid });
  assert.deepEqual(rect, r0, 'preview = the group\'s tile');
  assert.ok(W.moveIntoGroup(wm, c, a));
  ok(wm);
  let r = rects(wm);
  assert.ok(r[c] && !r[a], 'only the active member shows');
  W.changeGroupActive(wm, c, 1);
  assert.equal(wm.focus, a);
  W.moveOutOfGroup(wm, c);
  r = rects(wm);
  assert.ok(r[c] && r[a] && r[b]);
  ok(wm);
  W.toggleGroup(wm, a); // dissolve a one-member group
  assert.equal(wm.windows[a].group, null);
  ok(wm);
});

test('closing the visible member shows the next; closing the last removes the group', () => {
  const wm = fresh();
  const [a, b] = open(wm, 2);
  W.toggleGroup(wm, a);
  W.moveIntoGroup(wm, b, a);
  W.closeWindow(wm, b);
  assert.ok(rects(wm)[a]);
  W.closeWindow(wm, a);
  assert.deepEqual(wm.groups, {});
  ok(wm);
});

/* ---------- floating, pin, rules ---------- */
test('pinned floating windows follow the workspace', () => {
  const wm = fresh();
  const [a] = open(wm, 1, { floating: true, area: AREA });
  assert.ok(W.togglePin(wm, a));
  W.switchWorkspace(wm, 4);
  assert.equal(wm.windows[a].ws, 4);
  assert.ok(rects(wm, 4)[a]);
  ok(wm);
});

test('window rules: float with size, workspace silent, pseudo', () => {
  const wm = fresh();
  wm.rules = [{ app: 'calc', float: true, w: 400, h: 300 }, { app: 'chat', ws: 3, silent: true }, { app: 'mpv', pseudo: true, w: 500, h: 400 }];
  const c = W.openWindow(wm, 'calc', { area: AREA });
  assert.equal(wm.windows[c].floating, true);
  assert.equal(wm.windows[c].float.w, 400);
  const d = W.openWindow(wm, 'chat');
  assert.equal(wm.windows[d].ws, 3);
  assert.equal(wm.active, 1, 'silent');
  const m = W.openWindow(wm, 'mpv');
  assert.equal(rects(wm)[m].w, 500);
  ok(wm);
});

/* ---------- workspaces and focus ---------- */
test('workspace back and forth, previous, e+1/e-1', () => {
  const wm = fresh({ workspaceBackAndForth: true });
  open(wm, 1);
  W.switchWorkspace(wm, 3); open(wm, 1);
  W.switchWorkspace(wm, 5); open(wm, 1);
  W.switchWorkspace(wm, 5);
  assert.equal(wm.active, 3, 'same number goes back');
  W.switchWorkspace(wm, 'previous');
  assert.equal(wm.active, 5);
  W.switchWorkspace(wm, 'e+1');
  assert.equal(wm.active, 1, 'wraps over used workspaces');
  W.switchWorkspace(wm, 'e-1');
  assert.equal(wm.active, 5);
});

test('close_special_on_empty and focus_on_close 1', () => {
  const wm = fresh({ focusOnClose: 1, forceSplit: 2 });
  const [a, b, c] = open(wm, 3);
  W.focusWindow(wm, a);
  W.focusWindow(wm, c);
  wm.cursor = [rects(wm)[b].x + 5, rects(wm)[b].y + 5];
  W.closeWindow(wm, c, AREA);
  assert.equal(wm.focus, b, 'under the cursor, not the last focused');
  W.toggleSpecial(wm);
  const s = W.openWindow(wm, 'scratch');
  W.closeWindow(wm, s, AREA);
  assert.equal(wm.special, false);
});

test('cyclenext and focuscurrentorlast', () => {
  const wm = fresh();
  const [a, b, c] = open(wm, 3);
  W.focusWindow(wm, a);
  W.cycleWindow(wm, 1);
  assert.notEqual(wm.focus, a);
  const f = wm.focus;
  W.focusLast(wm);
  assert.equal(wm.focus, a);
  W.focusLast(wm);
  assert.equal(wm.focus, f);
  void b; void c;
});

/* ---------- fuzz ---------- */
function rng(seed) { return () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 2 ** 32; }

for (const layout of ['dwindle', 'master']) test(`fuzz: 4000 random operations keep every invariant (${layout})`, () => {
  const r = rng(layout === 'master' ? 7 : 42);
  const wm = fresh({ layout, gapsIn: 4, gapsOut: 8 });
  const pick = a => a[Math.floor(r() * a.length)];
  const ids = () => Object.keys(wm.windows);
  const ops = [
    () => { rects(wm); W.openWindow(wm, 'a', { hint: W.openHint(wm, W.currentWs(wm), AREA, r() * 1600, r() * 900), area: AREA }); },
    () => ids().length && W.closeWindow(wm, pick(ids()), AREA),
    () => W.switchWorkspace(wm, 1 + Math.floor(r() * 4)),
    () => W.toggleSpecial(wm),
    () => ids().length && W.moveToWorkspace(wm, pick(ids()), 1 + Math.floor(r() * 4), r() < 0.5),
    () => { if (!ids().length) return; const id = pick(ids()); const { hint } = W.dropHint(wm, W.currentWs(wm), AREA, r() * 1600, r() * 900, id, 24); W.moveWindowTo(wm, id, W.currentWs(wm), hint); },
    () => ids().length && W.toggleFloating(wm, pick(ids()), AREA),
    () => ids().length && W.toggleGroup(wm, pick(ids())),
    () => { const a = pick(ids()), b = pick(ids()); a && b && W.moveIntoGroup(wm, a, b); },
    () => ids().length && W.moveOutOfGroup(wm, pick(ids())),
    () => ids().length && W.changeGroupActive(wm, pick(ids()), r() < 0.5 ? 1 : -1),
    () => ids().length && W.toggleSplit(wm, pick(ids())),
    () => ids().length && W.swapSplit(wm, pick(ids())),
    () => { const a = pick(ids()), b = pick(ids()); a && b && W.swapWindows(wm, a, b); },
    () => ids().length && W.resizeTiled(wm, pick(ids()), (r() - 0.5) * 200, (r() - 0.5) * 200, AREA),
    () => ids().length && W.toggleFullscreen(wm, pick(ids()), r() < 0.5 ? 0 : 1),
    () => ids().length && W.togglePin(wm, pick(ids())),
    () => ids().length && W.togglePseudo(wm, pick(ids()), AREA),
    () => W.layoutMsg(wm, pick(['swapwithmaster', 'addmaster', 'removemaster', 'orientationnext', 'rollnext', 'rollprev'])),
    () => W.cycleWindow(wm, 1),
    () => W.focusLast(wm),
    () => ids().length && W.stashWindow(wm, pick(ids())),
    () => { const st = W.stashList(wm); if (st.length) { const id = pick(st); W.drawWindow(wm, id, W.currentWs(wm), r() < .5 ? W.dropHint(wm, W.currentWs(wm), AREA, r() * 1600, r() * 900, id).hint : null); } },
    () => { wm.cfg.preserveSplit = r() < 0.5; wm.cfg.forceSplit = Math.floor(r() * 3); wm.cfg.smartSplit = r() < 0.5; },
  ];
  for (let i = 0; i < 4000; i++) {
    const k = Math.floor(r() * ops.length);
    ops[k]();
    const errs = W.checkInvariants(wm, AREA);
    assert.deepEqual(errs, [], `step ${i}, op ${k}`);
    if (wm.focus) assert.ok(wm.windows[wm.focus], 'focus is a window');
  }
});

test('a window opened with a group hint joins the group', () => {
  const wm = fresh();
  const [a] = open(wm, 2);
  W.toggleGroup(wm, a);
  const n = W.openWindow(wm, 'x', { hint: { group: wm.windows[a].group } });
  assert.equal(wm.windows[n].group, wm.windows[a].group);
  assert.ok(rects(wm)[n] && !rects(wm)[a]);
  ok(wm);
});

test('resizing from an edge moves the divider on that edge, with the pointer', () => {
  const wm = fresh({ forceSplit: 2, preserveSplit: true });
  const [a, b] = open(wm, 2);
  W.focusWindow(wm, b);
  const c = (rects(wm), W.openWindow(wm, 'c', { hint: { dwindle: { target: b, dir: 'v', second: true } } }));
  W.focusWindow(wm, c);
  const d = (rects(wm), W.openWindow(wm, 'd', { hint: { dwindle: { target: c, dir: 'h', second: true } } }));
  // a | (b / (c | d)): c's left edge is the a|… divider, not c|d
  const before = rects(wm);
  W.resizeTiled(wm, c, 100, 0, AREA, { l: true });
  const after = rects(wm);
  assert.ok(Math.abs(after[a].w - before[a].w - 100) < 1, `a grew by ${after[a].w - before[a].w}`);
  assert.ok(Math.abs(after[c].x - before[c].x - 100) < 1, 'c\'s left edge followed');
  W.resizeTiled(wm, c, 50, 0, AREA, { r: true });
  const again = rects(wm);
  assert.ok(Math.abs(again[d].x - after[d].x - 50) < 1, 'c|d divider followed');
  assert.ok(Math.abs(again[a].w - after[a].w) < 1, 'a untouched');
  W.resizeTiled(wm, a, -30, 0, AREA, { l: true });
  assert.deepEqual(rects(wm), again, 'a screen edge has no divider');
  ok(wm);
});

test('a border drag keeps the divider it grabbed while splits flip under it', () => {
  const wm = fresh({ forceSplit: 2, gapsIn: 5 });
  const [x, z] = open(wm, 2);
  rects(wm);
  const y = W.openWindow(wm, 'y', { hint: { dwindle: { target: x, dir: 'v', second: true } } });
  // (x / y) | z, without preserve_split: widening the left column flips x / y to x | y
  const before = rects(wm), edges = { r: true };
  for (let i = 0; i < 10; i++) { W.resizeTiled(wm, x, 30, 0, AREA, edges); rects(wm); }
  const after = rects(wm);
  assert.ok(after[y].y === after[x].y, 'the left column did flip');
  assert.ok(Math.abs(after[z].x - before[z].x - 300) < 1, `z moved ${after[z].x - before[z].x}`);
  ok(wm);
});

/* ---------- the stash (decisions J2, J3) ---------- */
test('stash folds a window out of every workspace; draw brings it where I am', () => {
  const wm = fresh({ forceSplit: 2 });
  const [a, b] = open(wm, 2);
  W.focusWindow(wm, b);
  assert.ok(W.stashWindow(wm, b));
  assert.equal(wm.windows[b].ws, W.STASH);
  assert.equal(wm.windows[b].stashedFrom, 1);
  assert.ok(!rects(wm)[b], 'not tiled on workspace 1');
  assert.equal(wm.focus, a, 'the focus falls back');
  assert.ok(!W.workspacesInUse(wm).has(W.STASH));
  W.focusWindow(wm, b);
  assert.equal(wm.focus, a, 'a folded window is never focused in place');
  ok(wm);
  W.switchWorkspace(wm, 3);
  assert.ok(W.drawWindow(wm, b, 3));
  assert.equal(wm.windows[b].ws, 3);
  assert.equal(wm.focus, b);
  assert.deepEqual(W.stashList(wm), []);
  ok(wm);
});

test('stash keeps a group member and a floating window whole; close and reorder', () => {
  const wm = fresh();
  const [a, b, c] = open(wm, 3);
  W.toggleGroup(wm, a); W.moveIntoGroup(wm, b, a);
  W.stashWindow(wm, b);
  assert.equal(wm.windows[b].group, null, 'it leaves its group');
  W.toggleFloating(wm, c, AREA);
  W.stashWindow(wm, c);
  assert.deepEqual(W.stashList(wm), [b, c]);
  W.reorderStash(wm, c, 0);
  assert.deepEqual(W.stashList(wm), [c, b]);
  W.drawWindow(wm, c, 1);
  assert.equal(wm.windows[c].floating, true, 'a floating window comes back floating');
  W.closeWindow(wm, b);
  assert.deepEqual(W.stashList(wm), []);
  ok(wm);
});

test('drawing at a drop hint lands on the previewed tile', () => {
  const wm = fresh();
  const [a, b] = open(wm, 2);
  W.stashWindow(wm, b);
  const r = W.slotRects(wm, 1, AREA).slots[a];
  const { hint, rect } = W.dropHint(wm, 1, AREA, r.x + r.w - 10, r.y + r.h / 2, b);
  W.drawWindow(wm, b, 1, hint);
  assert.deepEqual(rects(wm)[b], rect);
  ok(wm);
});

test('moveToWorkspace to and from the stash goes through stash/draw', () => {
  const wm = fresh();
  const [a] = open(wm, 2);
  W.moveToWorkspace(wm, a, W.STASH);
  assert.deepEqual(W.stashList(wm), [a]);
  W.moveToWorkspace(wm, a, 2, true);
  assert.equal(wm.windows[a].ws, 2);
  assert.equal(wm.active, 2);
  ok(wm);
});
