import test from 'node:test';
import assert from 'node:assert/strict';
import { seed, addOutput } from '../src/render/seed.js';
import { createStore, handErrors, sceneErrors } from '../src/tx/tx.js';
import { createWM } from '../src/wm/wm.js';

test('one output by default (Q-05 A); the portrait one switches on with main\'s common hand, in its order (8k)', () => {
  const st = createStore(), wm = createWM();
  seed(st, wm);
  assert.deepEqual(Object.keys(st.scene.outputs), ['main']);
  assert.equal(Object.values(st.scene.entities).filter(e => e.output === 'side').length, 0);
  // the hand changes on main first: an app armed everywhere, the order moved
  st.dispatch({ type: 'hand.arm', app: 'notes', label: 'Notes', scope: 'common', output: 'main' });
  st.dispatch({ type: 'hand.place', id: 'card.main.app.notes', to: 'main', deck: 'deck.main', at: 0 });
  assert.ok(addOutput(st, 'side'));
  assert.equal(addOutput(st, 'side'), false, 'twice is nothing');
  const hand = o => Object.values(st.scene.entities).filter(e => e.kind === 'card' && e.output === o && e.scope === 'common').sort((a, b) => a.order - b.order).map(e => e.app);
  assert.deepEqual(hand('side'), hand('main'));
  assert.equal(hand('side')[0], 'notes');
  assert.ok(Object.values(st.scene.entities).some(e => e.output === 'side' && e.app === 'photos' && e.scope === 'local'), 'its local card');
  assert.deepEqual(handErrors(st.scene), []);
  assert.deepEqual(sceneErrors(st.scene), []);
  // off again: the output and everything on it go in one transaction
  st.dispatch({ type: 'output.remove', id: 'side' });
  assert.equal(Object.values(st.scene.entities).filter(e => e.output === 'side').length, 0);
  assert.deepEqual(handErrors(st.scene), []);
});
