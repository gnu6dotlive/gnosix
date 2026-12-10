import test from 'node:test';
import assert from 'node:assert/strict';
import * as A from '../src/a11y/a11y.js';
import { createStore } from '../src/tx/tx.js';
import { TOKENS, CONTRAST_PAIRS } from '../src/render/tokens.js';

function scene() {
  const st = createStore();
  st.dispatch({ type: 'output.add', output: { id: 'main', rect: { x: 0, y: 0, w: 1920, h: 1080 }, rail: 'left' } });
  st.dispatch({ type: 'entity.add', entity: { id: 'bar', kind: 'bar', output: 'main' } });
  ['session', 'workspaces', 'clock'].forEach((m, i) => st.dispatch({ type: 'entity.add', entity: { id: 'm.' + m, kind: 'module', module: m, output: 'main', within: 'bar', order: i, label: m } }));
  st.dispatch({ type: 'entity.add', entity: { id: 'deck', kind: 'deck', output: 'main', edge: 'bottom' } });
  [1, 2, 3].forEach(i => st.dispatch({ type: 'entity.add', entity: { id: 'c' + i, kind: 'card', output: 'main', within: 'deck', order: i } }));
  return st;
}

test('Tab moves between regions, arrows within one along its axis, and each region remembers its place', () => {
  const st = scene();
  let s = { region: null, index: 0 };
  let r = A.key(st.scene, 'main', s, 'Tab'); assert.equal(r.focus, 'm.session'); s = r.state;
  r = A.key(st.scene, 'main', s, 'ArrowDown'); assert.equal(r.focus, 'm.workspaces'); s = r.state;
  r = A.key(st.scene, 'main', s, 'ArrowRight'); assert.equal(r.focus, 'm.workspaces', 'a vertical Bar ignores left/right'); s = r.state;
  r = A.key(st.scene, 'main', s, 'Tab'); assert.equal(r.focus, 'c1'); s = r.state;
  r = A.key(st.scene, 'main', s, 'ArrowRight'); assert.equal(r.focus, 'c2'); s = r.state;
  r = A.key(st.scene, 'main', s, 'End'); assert.equal(r.focus, 'c3'); s = r.state;
  r = A.key(st.scene, 'main', s, 'Shift+Tab'); assert.equal(r.focus, 'm.workspaces', 'back where it was'); s = r.state;
  st.dispatch({ type: 'output.set', id: 'main', patch: { rail: 'top' } });
  r = A.key(st.scene, 'main', s, 'ArrowRight'); assert.equal(r.focus, 'm.clock', 'a horizontal Bar uses left/right');
});

// Review v3 · 03, U3: Escape closes the top surface first, however it was opened.
test('Escape closes the top surface and gives the focus back to its card', () => {
  const st = scene();
  st.dispatch({ type: 'entity.add', entity: { id: 'sheet.c2', kind: 'sheet', output: 'main', attachedTo: 'c2', openedAt: 1 } });
  const items = { 'sheet.c2': ['sheet.c2.open', 'sheet.c2.new'] };
  // the keyboard is still on another card (the sheet was opened with the mouse)
  let s = { region: 'deck', index: 0 };
  let r = A.key(st.scene, 'main', s, 'Tab', { items }); assert.equal(r.focus, 'sheet.c2.open', 'from the Deck, Tab wraps to the open surface');
  r = A.key(st.scene, 'main', { region: null, index: 0 }, 'Tab', { items }); assert.equal(r.focus, 'sheet.c2.open', 'the surface comes first');
  r = A.key(st.scene, 'main', s, 'Escape', { items });
  assert.deepEqual(r.intents, [{ type: 'entity.remove', id: 'sheet.c2' }]);
  assert.equal(r.focus, 'c2');
  assert.equal(r.state.region, 'deck');
  for (const i of r.intents) st.dispatch(i);
  assert.equal(A.surfaceStack(st.scene, 'main').length, 0);
});

test('the surface stack is per output and in opening order', () => {
  const st = scene();
  st.dispatch({ type: 'entity.add', entity: { id: 'p1', kind: 'panel', output: 'main', attachedTo: 'bar', openedAt: 2 } });
  st.dispatch({ type: 'entity.add', entity: { id: 's1', kind: 'sheet', output: 'main', attachedTo: 'c1', openedAt: 1 } });
  assert.deepEqual(A.surfaceStack(st.scene, 'main').map(e => e.id), ['s1', 'p1']);
  assert.deepEqual(A.surfaceStack(st.scene, 'other'), []);
});

test('names are composed from the state', () => {
  assert.equal(A.accessibleName({ kind: 'module', module: 'status', state: { wifi: 'gnu6-lab', bt: true, volume: 62, power: 'secteur' } }), 'Wi-Fi gnu6-lab, Bluetooth activé, volume 62 %, secteur');
  assert.equal(A.accessibleName({ kind: 'module', module: 'clock', label: 'Horloge', title: '20:59' }), 'Horloge, 20:59');
  assert.equal(A.accessibleDescription({ state: { armed: true, local: true, count: 3 } }), 'armée, propre à cet écran, 3 dans la pile');
});

test('every token pair meets its contrast ratio', () => {
  assert.ok(Math.abs(A.contrast('#000000', '#ffffff') - 21) < 1e-9);
  for (const [fg, bg, need, what] of CONTRAST_PAIRS) {
    const r = A.contrast(TOKENS[fg], TOKENS[bg]);
    assert.ok(r >= need, `${what}: ${fg} on ${bg} = ${r.toFixed(2)}:1, needs ${need}:1`);
  }
});
