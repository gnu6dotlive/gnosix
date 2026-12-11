import test from 'node:test';
import assert from 'node:assert/strict';
import { seed, addOutput } from '../src/render/seed.js';
import { createStore, handErrors, sceneErrors } from '../src/tx/tx.js';
import { createWM } from '../src/wm/wm.js';
import { SCREEN2, SCREEN2_FORMS, SCREEN2_SIDES, SCREEN2_DESC, OUT_GAP, secondRect } from '../src/topology/outputs.js';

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

// 8z, the v2's (10b-outputs.js SCREEN2, placeOutputs): the second screen's forms
test('8z Z1: the second screen is none, portrait, landscape or QHD, right or left, 48 px apart, centres level', () => {
  assert.deepEqual(SCREEN2_FORMS, ['off', 'portrait', 'landscape', 'qhd']);
  assert.deepEqual(SCREEN2_SIDES, ['right', 'left']);
  assert.deepEqual(SCREEN2, { portrait: [1080, 1920], landscape: [1920, 1080], qhd: [2560, 1440] });
  assert.equal(secondRect('off', 'right'), null);
  // the portrait at right is the seed's own rectangle
  assert.deepEqual(secondRect('portrait', 'right'), { x: 1968, y: -420, w: 1080, h: 1920 });
  assert.deepEqual(secondRect('landscape', 'left'), { x: -1968, y: 0, w: 1920, h: 1080 });
  assert.deepEqual(secondRect('qhd', 'right'), { x: 1968, y: -180, w: 2560, h: 1440 });
  for (const f of SCREEN2_FORMS.slice(1)) for (const sd of SCREEN2_SIDES) {
    const r = secondRect(f, sd);
    assert.equal(sd === 'left' ? -r.x - r.w : r.x - 1920, OUT_GAP, `${f} ${sd}: the gap`);
    assert.equal(r.y + r.h / 2, 540, `${f} ${sd}: centres level`);
  }
});

test('8z Z3: a second screen seeded or switched on takes its form; resized in place, its hand and entities stay (Q-23)', () => {
  const st = createStore();
  seed(st, createWM(), { outputs: ['main', 'side'], specs: { side: { rect: secondRect('qhd', 'left'), desc: SCREEN2_DESC.qhd } } });
  assert.deepEqual(st.scene.outputs.side.rect, { x: -2608, y: -180, w: 2560, h: 1440 });
  assert.equal(st.scene.outputs.side.desc, 'Moniteur QHD');
  assert.equal(st.scene.outputs.side.rail, 'right', 'the side does not move its Bar');
  const st2 = createStore();
  seed(st2, createWM());
  assert.ok(addOutput(st2, 'side', { rect: secondRect('landscape', 'right'), desc: SCREEN2_DESC.landscape }));
  assert.deepEqual(st2.scene.outputs.side.rect, secondRect('landscape', 'right'));
  const ids = () => Object.keys(st2.scene.entities).filter(k => st2.scene.entities[k].output === 'side').sort().join();
  const before = ids(), rev = st2.topologyRevision;
  assert.ok(st2.dispatch({ type: 'output.set', id: 'side', patch: { rect: secondRect('portrait', 'left'), desc: SCREEN2_DESC.portrait } }).ok);
  assert.equal(ids(), before, 'the same entities');
  assert.ok(st2.topologyRevision > rev, 'a topology transaction');
  assert.deepEqual(sceneErrors(st2.scene), []);
  assert.deepEqual(handErrors(st2.scene), []);
});
