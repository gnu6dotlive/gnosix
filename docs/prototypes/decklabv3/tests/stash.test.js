import test from 'node:test';
import assert from 'node:assert/strict';
import { seed } from '../src/render/seed.js';
import { createStore, moduleErrors, sceneErrors, handErrors } from '../src/tx/tx.js';
import { createWM } from '../src/wm/wm.js';
import { stashPiles, pileId, pileFor, STASH_FORMS } from '../src/scene/stash.js';

const fresh = () => { const st = createStore(), wm = createWM(); seed(st, wm, { outputs: ['main', 'side'] }); return st; };
const items = apps => apps.map((app, k) => ({ id: 'w' + k, app }));
const keys = ps => ps.map(p => p.key);

test('8q S1 (Q-31): the forms are the v2\'s five', () => assert.deepEqual(STASH_FORMS, ['pile', 'perApp', 'sleeve', 'spines', 'row']));

test('port: a sleeve and spines are one pack; a row is one pile per app, uncapped', () => {
  const six = items(['files', 'terminal', 'code', 'mail', 'music', 'files']);
  for (const f of ['sleeve', 'spines']) assert.deepEqual(keys(stashPiles(six, f)), ['all'], f);
  assert.deepEqual(keys(stashPiles(six, 'row', 2)), ['files', 'terminal', 'code', 'mail', 'music']);
  assert.deepEqual(stashPiles(six, 'row')[0].ids, ['w0', 'w5']);
});

test('8q S2: one pack holds every window, its top the last folded; empty is one empty pile', () => {
  const p = stashPiles(items(['files', 'terminal', 'files']), 'pile');
  assert.deepEqual(keys(p), ['all']);
  assert.deepEqual(p[0], { key: 'all', ids: ['w0', 'w1', 'w2'], top: 'files', count: 3 });
  assert.deepEqual(stashPiles([], 'perApp'), [{ key: 'all', ids: [], top: null, count: 0 }]);
});

test('8q S3: one pile per app in the order of first fold; past the cap, the rest in « + » (v2 stashItems)', () => {
  const four = items(['files', 'terminal', 'files', 'code', 'mail']);
  assert.deepEqual(keys(stashPiles(four, 'perApp', 4)), ['files', 'terminal', 'code', 'mail'], 'four apps fit a cap of four');
  const five = items(['files', 'terminal', 'code', 'mail', 'music']);
  const p = stashPiles(five, 'perApp', 4);
  assert.deepEqual(keys(p), ['files', 'terminal', 'code', '+'], 'cap − 1 app piles, then « + »');
  assert.deepEqual(p[3].ids, ['w3', 'w4']);
  assert.equal(p[3].top, 'music');
  assert.ok(stashPiles(five, 'perApp', 2).length === 2 && stashPiles(five, 'perApp', 99).length === 5, 'the cap is clamped to 2–8');
  assert.equal(stashPiles(items(['files', 'files']), 'perApp')[0].count, 2, 'a pile counts its windows');
});

test('8q S4: ids and the pile of an app', () => {
  assert.equal(pileId('main', 'all'), 'stash.main', 'the pack keeps the cache\'s id');
  assert.equal(pileId('main', 'files'), 'stash.main.files');
  assert.equal(pileId('main', '+'), 'stash.main.more');
  const p = stashPiles(items(['files', 'terminal', 'code', 'mail', 'music']), 'perApp', 4);
  assert.equal(pileFor(p, 'terminal').key, 'terminal');
  assert.equal(pileFor(p, 'music').key, '+', 'an app past the cap is in « + »');
});

test('8q S5: stash.piles is a topology that replaces the cache\'s cards, after the modules, and takes a removed pile\'s sheet', () => {
  const st = fresh(), t0 = st.topologyRevision;
  st.dispatch({ type: 'entity.add', entity: { id: 'sheet.stash.main', kind: 'sheet', output: 'main', attachedTo: 'stash.main' } });
  st.dispatch({ type: 'stash.piles', output: 'main', piles: [
    { id: 'stash.main.files', title: 'Fichiers', state: { count: 2, top: 'files', pile: 'files' } },
    { id: 'stash.main.more', title: 'Autres', state: { count: 1, top: 'mail', pile: '+' } },
  ] });
  assert.ok(st.topologyRevision > t0);
  const piles = Object.values(st.scene.entities).filter(e => e.kind === 'stash').sort((a, b) => a.order - b.order);
  assert.deepEqual(piles.map(e => [e.id, e.order, e.within]), [['stash.main.files', 100, 'deck.main'], ['stash.main.more', 101, 'deck.main']]);
  assert.ok(!st.scene.entities['stash.main'] && !st.scene.entities['sheet.stash.main'], 'the pack and its sheet are gone');
  assert.deepEqual(moduleErrors(st.scene), []);
  assert.deepEqual(sceneErrors(st.scene), []);
  // a count is a paint
  const t1 = st.topologyRevision;
  st.dispatch({ type: 'entity.set', id: 'stash.main.files', patch: { state: { count: 3, top: 'files', pile: 'files' } } });
  assert.equal(st.topologyRevision, t1);
});

test('8q C1: a card\'s mode belongs to the app: a new card of an app already in a hand takes it', () => {
  const st = fresh();
  st.dispatch({ type: 'hand.arm', app: 'mail', scope: 'local', output: 'main' });
  const card = Object.values(st.scene.entities).find(e => e.kind === 'card' && e.output === 'main' && e.app === 'mail');
  st.dispatch({ type: 'entity.set', id: card.id, patch: { state: { mode: 'launch' } } });
  st.dispatch({ type: 'hand.arm', app: 'mail', scope: 'local', output: 'side' });
  const other = Object.values(st.scene.entities).find(e => e.kind === 'card' && e.output === 'side' && e.app === 'mail');
  assert.equal(other?.state?.mode, 'launch');
  assert.deepEqual(handErrors(st.scene), []);
});
