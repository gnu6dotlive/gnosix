import test from 'node:test';
import assert from 'node:assert/strict';
import { seed } from '../src/render/seed.js';
import { createStore, moduleErrors, moduleEntity, sceneErrors, handErrors, moduleLayout, restoreModules } from '../src/tx/tx.js';
import { createWM } from '../src/wm/wm.js';

const fresh = () => { const st = createStore(), wm = createWM(); seed(st, wm, { outputs: ['main', 'side'] }); return st; };
const bar = (st, o) => Object.values(st.scene.entities).filter(e => e.kind === 'module' && e.output === o).sort((a, b) => a.order - b.order).map(e => e.module);
const deck = (st, o) => Object.values(st.scene.entities).filter(e => e.kind === 'deckmodule' && e.output === o).sort((a, b) => a.order - b.order).map(e => e.module);
const ok = st => { assert.deepEqual(moduleErrors(st.scene), []); assert.deepEqual(sceneErrors(st.scene), []); assert.deepEqual(handErrors(st.scene), []); };

test('modules (8j): the seed holds the invariants', () => { const st = fresh(); ok(st); assert.deepEqual(deck(st, 'main'), ['dictation', 'settings', 'appstack'], 'the shell\'s order (8x)'); });

test('module.place reorders inside its container, a topology transaction', () => {
  const st = fresh(), t0 = st.topologyRevision;
  st.dispatch({ type: 'module.place', id: 'card.main.module.apps', at: 0 });
  assert.deepEqual(deck(st, 'main'), ['appstack', 'dictation', 'settings']);
  st.dispatch({ type: 'module.place', id: 'mod.main.notifs', at: 0 });
  assert.equal(bar(st, 'main')[0], 'notifs');
  assert.ok(st.topologyRevision > t0);
  assert.deepEqual(deck(st, 'side'), ['dictation', 'settings', 'appstack'], 'per output');
  ok(st);
});

test('module.convert: Deck → Bar and back, its state kept, what pointed at it follows', () => {
  const st = fresh();
  st.dispatch({ type: 'entity.add', entity: { id: 'panel.main.settings', kind: 'panel', output: 'main', attachedTo: 'deck.main', anchor: 'card.main.module.settings', returnTo: 'card.main.module.settings', openedAt: 1 } });
  st.dispatch({ type: 'module.convert', id: 'card.main.module.settings', to: 'bar', at: 1 });
  assert.deepEqual(bar(st, 'main'), ['session', 'settings', 'workspaces', 'clock', 'status', 'notifs']);
  assert.deepEqual(deck(st, 'main'), ['dictation', 'appstack']);
  assert.equal(st.scene.entities['panel.main.settings'].anchor, 'mod.main.settings', 'the panel follows its opener');
  ok(st);
  // a Bar module into the Deck: the status keeps its state
  const state = moduleEntity(st.scene, 'main', 'status').state;
  st.dispatch({ type: 'module.convert', id: 'mod.main.status', to: 'deck', at: 0 });
  const e = moduleEntity(st.scene, 'main', 'status');
  assert.equal(e.kind, 'deckmodule'); assert.equal(e.id, 'card.main.module.status'); assert.deepEqual(e.state, state);
  assert.deepEqual(deck(st, 'main'), ['status', 'dictation', 'appstack']);
  ok(st);
  // and back
  st.dispatch({ type: 'module.convert', id: 'card.main.module.status', to: 'bar' });
  assert.equal(bar(st, 'main').at(-1), 'status');
  ok(st);
});

test('module.convert refuses what is not a module, a same-kind conversion, or a missing container', () => {
  const st = fresh(), before = JSON.stringify(st.scene);
  st.dispatch({ type: 'module.convert', id: 'card.main.1', to: 'bar' });
  st.dispatch({ type: 'module.convert', id: 'mod.main.clock', to: 'bar' });
  st.dispatch({ type: 'module.convert', id: 'mod.main.clock', to: 'nowhere' });
  assert.equal(JSON.stringify(st.scene), before);
});

test('the modules\' place is kept: moduleLayout reads it, restoreModules puts it back on a fresh seed', () => {
  const st = fresh();
  st.dispatch({ type: 'module.convert', id: 'card.main.module.settings', to: 'bar', at: 1 });
  st.dispatch({ type: 'module.convert', id: 'mod.main.clock', to: 'deck', at: 0 });
  st.dispatch({ type: 'module.place', id: 'mod.main.notifs', at: 0 });
  const kept = JSON.parse(JSON.stringify(moduleLayout(st.scene, 'main')));
  assert.deepEqual(kept, { bar: ['notifs', 'session', 'settings', 'workspaces', 'status'], deck: ['clock', 'dictation', 'appstack'] });
  const again = fresh();
  for (const i of restoreModules(again.scene, 'main', kept)) again.dispatch(i);
  assert.deepEqual(moduleLayout(again.scene, 'main'), kept);
  assert.deepEqual(moduleLayout(again.scene, 'side'), moduleLayout(fresh().scene, 'side'), 'per output');
  ok(again);
});

test('restoreModules: unknown, repeated and missing names are harmless', () => {
  const st = fresh(), seeded = moduleLayout(st.scene, 'main');
  assert.deepEqual(restoreModules(st.scene, 'main', null), []);
  assert.deepEqual(restoreModules(st.scene, 'main', { bar: 'x', deck: [] }), []);
  for (const i of restoreModules(st.scene, 'main', { bar: ['mic', 'clock', 'clock', 3], deck: ['clock', 'appstack'] })) st.dispatch(i);
  const l = moduleLayout(st.scene, 'main');
  assert.equal(l.bar[0], 'clock', 'named first, at its rank');
  assert.deepEqual([...l.bar].sort(), [...seeded.bar].sort(), 'the others stay in the Bar');
  assert.deepEqual(l.deck, ['appstack', 'dictation', 'settings']);
  ok(st);
});
