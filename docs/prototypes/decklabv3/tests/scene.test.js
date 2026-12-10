import test from 'node:test';
import assert from 'node:assert/strict';
import { freshId } from '../src/scene/ids.js';
import { check } from '../src/scene/schema.js';
import * as W from '../src/wm/wm.js';

const AREA = { x: 0, y: 0, w: 1600, h: 900 };

test('freshId is one past the largest suffix, whatever the order or the gaps', () => {
  assert.equal(freshId('g', []), 'g1');
  assert.equal(freshId('g', ['g3', 'g1', 'w9', 'gx']), 'g4');
  assert.equal(freshId('w', ['w10', 'w2']), 'w11');
});

test('the schema refuses wrong types, unknown keys and values outside a set', () => {
  const s = { object: { a: 'number', b: { nullable: 'string' }, c: { oneOf: [1, 2] }, d: { optional: { array: 'string' } } } };
  assert.deepEqual(check(s, { a: 1, b: null, c: 2 }), []);
  assert.equal(check(s, { a: '1', b: 3, c: 4, d: [1], e: 0 }).length, 5);
});

function seeded() {
  const wm = W.createWM({ layout: 'dwindle' });
  const [a, b, c, d] = ['files', 'terminal', 'code', 'spotify'].map(app => W.openWindow(wm, app));
  W.focusWindow(wm, a); W.toggleGroup(wm, a);
  W.layoutWorkspace(wm, 1, AREA);
  return { wm, a, b, c, d };
}

// Review v3 · 01, defect 3.
test('the snapshot keeps the stash order and where each stashed window came from', () => {
  const { wm, b, c, d } = seeded();
  W.moveWindowTo(wm, d, 3);
  assert.equal(wm.windows[d].ws, 3);
  W.stashWindow(wm, d); W.stashWindow(wm, b); W.stashWindow(wm, c);
  W.reorderStash(wm, c, 0);
  const text = JSON.stringify(W.exportLayout(wm));
  const back = W.createWM({ layout: 'dwindle' });
  assert.equal(W.importLayout(back, JSON.parse(text)), true);
  assert.deepEqual(W.stashList(back), [c, d, b]);
  assert.equal(back.windows[d].stashedFrom, 3);
  assert.equal(back.windows[b].stashedFrom, 1);
  assert.equal(JSON.stringify(W.exportLayout(back)), text, 'the round trip is exact');
  assert.deepEqual(W.checkInvariants(back, AREA), []);
});

// Review v3 · 01, defect 7.
test('the fallback focus never lands on a stashed window', () => {
  const { wm, a } = seeded();
  // the first window is stashed and the saved focus is gone
  W.stashWindow(wm, a);
  const s = W.exportLayout(wm); s.focus = null;
  const back = W.createWM({ layout: 'dwindle' });
  assert.equal(W.importLayout(back, s), true);
  assert.notEqual(back.focus, a);
  assert.notEqual(back.windows[back.focus].ws, W.STASH);
  // a saved focus on a stashed window is not kept either
  s.focus = a;
  const back2 = W.createWM({ layout: 'dwindle' });
  assert.equal(W.importLayout(back2, s), true);
  assert.notEqual(back2.focus, a);
});

// Review v3 · 01, defect 9 and the "all or nothing" rule.
test('a snapshot with a broken reference is refused whole and the model is untouched', () => {
  const { wm } = seeded();
  const good = W.exportLayout(wm);
  const cases = [
    s => { delete s.groups[Object.keys(s.groups)[0]]; },               // a group that is missing
    s => { s.ws[1].order.push('w99'); },                              // a slot that does not exist
    s => { s.windows.w2.ws = 42; },                                   // a workspace that does not exist
    s => { s.stash.push('w2'); },                                     // a stash entry not stashed
    s => { s.windows.w2.extra = 1; },                                 // an unknown key
    s => { s.v = 1; },                                                // another version
    s => { s.windows = {}; s.ws = { 1: s.ws[1] }; s.ws[1].order = []; s.ws[1].tree = null; s.groups = {}; s.focus = null; }, // empty
  ];
  for (const [i, spoil] of cases.entries()) {
    const s = JSON.parse(JSON.stringify(good)); spoil(s);
    const target = W.createWM({ layout: 'dwindle' }); W.openWindow(target, 'files');
    const before = JSON.stringify(W.exportLayout(target));
    assert.ok(W.layoutErrors(s).length > 0, 'case ' + i + ' is reported');
    assert.equal(W.importLayout(target, s), false, 'case ' + i + ' is refused');
    assert.equal(JSON.stringify(W.exportLayout(target)), before, 'case ' + i + ' leaves the model as it was');
  }
});
