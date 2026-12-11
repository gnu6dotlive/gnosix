import test from 'node:test';
import assert from 'node:assert/strict';
import * as W from '../src/wm/wm.js';

const AREA = { x: 54, y: 10, w: 1856, h: 1060 };
const overlaps = (a, b) => a.x < b.x + b.w - 0.01 && b.x < a.x + a.w - 0.01 && a.y < b.y + b.h - 0.01 && b.y < a.y + a.h - 0.01;

function check(wm, ws) {
  const rects = W.layoutWorkspace(wm, ws, AREA);
  const ids = W.tiledIds(wm, ws);
  let area = 0;
  for (const i of ids) area += rects[i].w * rects[i].h;
  for (let i = 0; i < ids.length; i++) for (let j = i + 1; j < ids.length; j++)
    assert.ok(!overlaps(rects[ids[i]], rects[ids[j]]), `${ids[i]} overlaps ${ids[j]}`);
  return { rects, ids, area };
}

for (const layout of ['dwindle', 'master']) {
  test(`${layout}: windows tile without overlap and fill the area`, () => {
    
    const wm = W.createWM({ layout });
    for (let n = 1; n <= 6; n++) {
      W.openWindow(wm, 'app' + n);
      W.layoutWorkspace(wm, 1, AREA);
      const { ids, area } = check(wm, 1);
      assert.equal(ids.length, n);
      const inner = (AREA.w - 20) * (AREA.h - 20);
      assert.ok(area > inner * 0.95 && area <= inner + 1, `coverage ${area / inner}`);
    }
  });

  test(`${layout}: closing re-tiles, the drop preview is the landing rect`, () => {
    
    const wm = W.createWM({ layout });
    const a = W.openWindow(wm, 'a'); W.layoutWorkspace(wm, 1, AREA);
    const b = W.openWindow(wm, 'b'); W.layoutWorkspace(wm, 1, AREA);
    const c = W.openWindow(wm, 'c'); W.layoutWorkspace(wm, 1, AREA);
    W.closeWindow(wm, b);
    check(wm, 1);
    assert.equal(W.tiledIds(wm, 1).length, 2);
    const prev = W.dropHint(wm, 1, AREA, AREA.x + 100, AREA.y + 100);
    const id = W.openWindow(wm, 'd', { hint: prev.hint });
    const real = W.layoutWorkspace(wm, 1, AREA)[id];
    for (const k of ['x', 'y', 'w', 'h']) assert.ok(Math.abs(real[k] - prev.rect[k]) < 0.01, k);
    check(wm, 1);
  });
}

test('dwindle: the drop side picks the half', () => {
  
  const wm = W.createWM();
  const a = W.openWindow(wm, 'a'); W.layoutWorkspace(wm, 1, AREA);
  const left = W.dropHint(wm, 1, AREA, AREA.x + 50, AREA.y + AREA.h / 2);
  assert.equal(left.hint.dwindle.dir, 'h'); assert.equal(left.hint.dwindle.second, false);
  assert.ok(left.rect.x < AREA.x + 40);
  const bottom = W.dropHint(wm, 1, AREA, AREA.x + AREA.w / 2, AREA.y + AREA.h - 20);
  assert.equal(bottom.hint.dwindle.dir, 'v'); assert.equal(bottom.hint.dwindle.second, true);
});

test('moving a window to a drop point keeps it alone once', () => {
  
  const wm = W.createWM();
  const ids = ['a', 'b', 'c'].map(n => { const i = W.openWindow(wm, n); W.layoutWorkspace(wm, 1, AREA); return i; });
  const p = W.dropHint(wm, 1, AREA, AREA.x + 20, AREA.y + 20, ids[2]);
  W.moveWindowTo(wm, ids[2], 1, p.hint);
  const r = W.layoutWorkspace(wm, 1, AREA)[ids[2]];
  for (const k of ['x', 'y', 'w', 'h']) assert.ok(Math.abs(r[k] - p.rect[k]) < 0.01);
  assert.equal(W.tiledIds(wm, 1).length, 3);
});

test('workspaces, special, floating, fullscreen, focus fall back', () => {
  
  const wm = W.createWM();
  const a = W.openWindow(wm, 'a');
  W.switchWorkspace(wm, 2);
  assert.equal(wm.focus, null);
  const b = W.openWindow(wm, 'b');
  assert.equal(wm.windows[b].ws, 2);
  W.moveToWorkspace(wm, b, 1, false);
  assert.equal(wm.focus, null);
  W.switchWorkspace(wm, 1);
  assert.ok([a, b].includes(wm.focus));
  W.toggleSpecial(wm);
  const s = W.openWindow(wm, 's');
  assert.equal(wm.windows[s].ws, W.SPECIAL);
  W.toggleSpecial(wm);
  assert.notEqual(wm.focus, s);
  W.toggleFloating(wm, a, AREA);
  assert.ok(wm.windows[a].floating && wm.windows[a].float.w > 0);
  assert.equal(W.tiledIds(wm, 1).length, 1);
  W.toggleFullscreen(wm, b, 1);
  assert.equal(W.layoutWorkspace(wm, 1, AREA)[b].w, AREA.w - 20);
  W.closeWindow(wm, b);
  assert.equal(wm.focus, a);
});

test('resize moves the nearest divider; directions find neighbours', () => {
  
  const wm = W.createWM();
  const a = W.openWindow(wm, 'a'); W.layoutWorkspace(wm, 1, AREA);
  const b = W.openWindow(wm, 'b'); const r0 = W.layoutWorkspace(wm, 1, AREA);
  W.resizeTiled(wm, a, 100, 0, AREA);
  const r1 = W.layoutWorkspace(wm, 1, AREA);
  assert.ok(r1[a].w > r0[a].w + 90);
  assert.equal(W.windowInDirection(r1, a, 'r'), b);
  assert.equal(W.windowInDirection(r1, b, 'l'), a);
  assert.equal(W.windowInDirection(r1, a, 'u'), null);
  W.toggleSplit(wm, a);
  const r2 = W.layoutWorkspace(wm, 1, AREA);
  assert.equal(W.windowInDirection(r2, a, 'd'), b);
});

// A live move edits the workspace; the grab snapshot restores it exactly.
test('snapshotLayout / restoreLayout put the tiling back', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  for (const app of ['files', 'terminal', 'code']) W.openWindow(wm, app);
  W.layoutWorkspace(wm, 1, AREA);
  const ids = W.tiledIds(wm, 1);
  const before = JSON.stringify(wm.ws[1].order);
  const snap = W.snapshotLayout(wm, 1);
  W.moveWindowTo(wm, ids[0], 1, { kind: 'swap', a: ids[2] });
  W.layoutWorkspace(wm, 1, AREA);
  const moved = JSON.stringify(wm.ws[1].order);
  assert.notEqual(moved, before, 'the live move changed the order');
  assert.ok(W.restoreLayout(wm, 1, snap));
  assert.equal(JSON.stringify(wm.ws[1].order), before, 'restore is exact');
});

// A live move that passed over a tab bar joined the group: the cancel undoes the join too.
test('restoreLayout undoes a group joined during the move', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  const [a, b] = ['files', 'terminal', 'code'].map(app => W.openWindow(wm, app));
  W.focusWindow(wm, b); W.toggleGroup(wm, b);
  const gid = wm.windows[b].group;
  const snap = W.snapshotLayout(wm, 1);
  W.moveWindowTo(wm, a, 1, { group: gid });
  assert.equal(wm.windows[a].group, gid, 'the live pass joined the group');
  assert.ok(W.restoreLayout(wm, 1, snap));
  assert.equal(wm.windows[a].group, null);
  assert.deepEqual(wm.groups[gid].members, [b]);
  assert.deepEqual(W.checkInvariants(wm, AREA), []);
});

test('a corrupt snapshot is refused, not applied', () => {
  
  const wm = W.createWM();
  W.openWindow(wm, 'files');
  const before = JSON.stringify(wm.ws[1].order);
  assert.equal(W.restoreLayout(wm, 1, '{not json'), false);
  assert.equal(JSON.stringify(wm.ws[1].order), before);
});

// Layout memory: what a reload must bring back.
test('exportLayout / importLayout round-trip keeps every workspace', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  for (const app of ['files', 'terminal', 'code']) W.openWindow(wm, app);
  W.openWindow(wm, 'spotify', { ws: 2 });
  W.openWindow(wm, 'discord', { ws: 2, floating: true });
  W.layoutWorkspace(wm, 1, AREA);
  const snap = W.exportLayout(wm);
  const text = JSON.stringify(snap);

  
  const back = W.createWM({ layout: 'dwindle' });
  assert.equal(W.importLayout(back, JSON.parse(text)), true);
  assert.equal(JSON.stringify(W.exportLayout(back)), text);
});

test('a stored layout of another version, or empty, is refused', () => {
  
  const wm = W.createWM();
  W.openWindow(wm, 'files');
  assert.equal(W.importLayout(wm, { v: 999, windows: { w1: { id: 'w1', app: 'files', ws: 1 } } }), false);
  assert.equal(W.importLayout(wm, { v: 1, windows: {} }), false);
  assert.equal(wm.windows.w1.app, 'files');
});

test('a grouped window keeps its tab across the round-trip', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  const a = W.openWindow(wm, 'files');
  const b = W.openWindow(wm, 'terminal');
  W.toggleGroup(wm, b);
  W.layoutWorkspace(wm, 1, AREA);
  const text = JSON.stringify(W.exportLayout(wm));
  
  const back = W.createWM({ layout: 'dwindle' });
  assert.equal(W.importLayout(back, JSON.parse(text)), true);
  assert.equal(JSON.stringify(W.exportLayout(back)), text);
  assert.ok(Object.keys(back.groups).length >= 1, 'the group survived');
});

// A float made from a small tile near an edge stays on screen.
test('toggleFloating keeps the float inside the area', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  for (let i = 0; i < 9; i++) W.openWindow(wm, 'files');
  for (const id of W.tiledIds(wm, 1)) {
    W.toggleFloating(wm, id, AREA);
    const f = wm.windows[id].float;
    assert.ok(f.x >= AREA.x - .5 && f.y >= AREA.y - .5 && f.x + f.w <= AREA.x + AREA.w + .5 && f.y + f.h <= AREA.y + AREA.h + .5, `${id} ${JSON.stringify(f)}`);
    W.toggleFloating(wm, id, AREA);
  }
});

// Review v3 · 01, defects 1 and 2: after a reload the group counter must stay
// ahead of the restored groups (no hang, no overwrite of g1).
test('a new group after importLayout neither hangs nor overwrites a restored group', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  const [a, b, c] = ['files', 'terminal', 'code'].map(app => W.openWindow(wm, app));
  W.focusWindow(wm, a); W.toggleGroup(wm, a);
  W.focusWindow(wm, b); W.toggleGroup(wm, b);
  const text = JSON.stringify(W.exportLayout(wm));

  
  const back = W.createWM({ layout: 'dwindle' });
  assert.equal(W.importLayout(back, JSON.parse(text)), true);
  const before = Object.keys(back.groups).sort();
  W.focusWindow(back, c); W.toggleGroup(back, c);
  const gid = back.windows[c].group;
  assert.ok(!before.includes(gid), 'a fresh group id');
  for (const g of before) assert.ok(back.groups[g].members.length >= 1, g + ' kept');
  assert.deepEqual(W.checkInvariants(back, AREA), []);
});

test('toggleGroup skips ids already taken', () => {
  
  const wm = W.createWM({ layout: 'dwindle' });
  const [a, b] = ['files', 'terminal'].map(app => W.openWindow(wm, app));
  W.focusWindow(wm, a); W.toggleGroup(wm, a);
  
  W.focusWindow(wm, b); W.toggleGroup(wm, b);
  assert.notEqual(wm.windows[b].group, wm.windows[a].group);
});

test('8s: checking the invariants reads the trees and never rewrites them (a portrait workspace checked in a landscape area)', () => {
  const wm = W.createWM();
  const PORTRAIT = { x: 0, y: 0, w: 1080, h: 1920 };
  for (const app of ['a', 'b', 'c']) W.openWindow(wm, app, { ws: 2 });
  W.layoutWorkspace(wm, 2, PORTRAIT);
  const before = JSON.stringify(W.exportLayout(wm));
  assert.deepEqual(W.checkInvariants(wm, AREA), []);
  assert.equal(JSON.stringify(W.exportLayout(wm)), before);
});
