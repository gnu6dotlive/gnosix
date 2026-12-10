import test from 'node:test';
import assert from 'node:assert/strict';
import { createStore, INTENTS, sceneErrors } from '../src/tx/tx.js';
import { resolveFrame, createOutput } from '../src/topology/outputs.js';

function desktop() {
  const st = createStore();
  st.dispatch({ type: 'output.add', output: { id: 'main', rect: { x: 0, y: 0, w: 1920, h: 1080 } } });
  st.dispatch({ type: 'output.add', output: { id: 'side', rect: { x: 1968, y: 0, w: 1080, h: 1920 }, rail: 'right' } });
  st.dispatch({ type: 'entity.add', entity: { id: 'bar', kind: 'bar', output: 'main', reserves: true } });
  st.dispatch({ type: 'entity.add', entity: { id: 'deck', kind: 'deck', output: 'main', edge: 'bottom' } });
  for (const [i, app] of ['files', 'terminal', 'code'].entries())
    st.dispatch({ type: 'entity.add', entity: { id: 'c' + (i + 1), kind: 'card', output: 'main', within: 'deck', app, title: app } });
  st.dispatch({ type: 'entity.add', entity: { id: 'w1', kind: 'window', output: 'main', title: 'files' } });
  return st;
}

test('a thousand title and focus changes never touch the topology', () => {
  const st = desktop();
  const rev = st.topologyRevision, frame = st.frame('main');
  for (let i = 0; i < 1000; i++) {
    st.dispatch({ type: 'entity.set', id: 'w1', patch: { title: 'files — ' + i } });
    st.dispatch({ type: 'entity.set', id: 'c' + (1 + i % 3), patch: { title: 't' + i, armed: i % 2 === 0 } });
    st.dispatch({ type: 'focus.set', id: i % 2 ? 'w1' : 'c1' });
  }
  assert.equal(st.topologyRevision, rev, 'no topology revision');
  assert.equal(st.frame('main'), frame, 'the frame is the cached one');
  assert.deepEqual(st.violations, []);
  assert.equal(st.revision, desktop().revision + 3000);
});

test('a topological change is one revision, and an unchanged one is none', () => {
  const st = desktop();
  const rev = st.topologyRevision;
  st.dispatch({ type: 'output.set', id: 'main', patch: { rail: 'top' } });
  assert.equal(st.topologyRevision, rev + 1);
  assert.deepEqual(st.frame('main').insets, { left: 10, top: 60, right: 10, bottom: 10 });
  st.dispatch({ type: 'output.set', id: 'main', patch: { rail: 'top' } });
  assert.equal(st.topologyRevision, rev + 1, 'the same value again is no revision');
});

test('a paint intent that changes the topology is caught as a violation', () => {
  const st = desktop();
  // simulate a misdeclared intent: a "paint" patch carrying a size
  st.dispatch({ type: 'entity.set', id: 'c1', patch: { title: 'x', size: { w: 90, h: 120 } } });
  assert.deepEqual(st.violations, [], 'entity.set classifies by its fields: size is topology');
  // a deliberately misdeclared intent: says paint, changes a reservation
  INTENTS['test.badPaint'] = { cls: 'paint', apply: (sc, i) => ({ ...sc, entities: { ...sc.entities, bar: { ...sc.entities.bar, reserves: i.on } } }) };
  try {
    const r0 = st.topologyRevision;
    st.dispatch({ type: 'test.badPaint', on: false });
    assert.deepEqual(st.violations, [{ type: 'test.badPaint', cls: 'paint' }]);
    assert.equal(st.topologyRevision, r0 + 1, 'the shape is still recomputed');
    assert.equal(st.frame('main').insets.left, 10);
  } finally { delete INTENTS['test.badPaint']; }
  const rev = st.topologyRevision;
  st.dispatch({ type: 'lang.set', lang: 'en' });
  assert.equal(st.topologyRevision, rev, 'a language change alone is semantics');
});

test('a scene that breaks containment is refused whole', () => {
  const st = desktop();
  const before = st.scene;
  const r = st.dispatch({ type: 'entity.add', entity: { id: 'c9', kind: 'card', output: 'side', within: 'deck' } });
  assert.equal(r.ok, false);
  assert.equal(st.scene, before);
  assert.equal(st.dispatch({ type: 'entity.add', entity: { id: 's1', kind: 'sheet', output: 'main', attachedTo: 'bar' } }).ok, false, 'a sheet comes out of a card');
  assert.equal(st.dispatch({ type: 'entity.add', entity: { id: 's1', kind: 'sheet', output: 'main', attachedTo: 'c1' } }).ok, true);
});

test('crossing to another output carries what is within and attached, in one transaction', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'deck2', kind: 'deck', output: 'side', edge: 'bottom' } });
  st.dispatch({ type: 'entity.add', entity: { id: 's1', kind: 'sheet', output: 'main', attachedTo: 'c1' } });
  // a card alone cannot leave its deck's output
  assert.equal(st.dispatch({ type: 'entity.cross', id: 'c1', to: 'side' }).ok, false);
  // moved with a re-parent in the same transaction it can
  const r = st.dispatch({ type: 'entity.set', id: 'c1', patch: { within: 'deck2', output: 'side' } });
  assert.equal(r.ok, false, 'its sheet would be left on the other output');
  st.dispatch({ type: 'entity.remove', id: 's1' });
  assert.equal(st.dispatch({ type: 'entity.set', id: 'c1', patch: { within: 'deck2', output: 'side' } }).ok, true);
  // a whole deck crosses with its cards
  st.dispatch({ type: 'entity.add', entity: { id: 's2', kind: 'sheet', output: 'main', attachedTo: 'c2' } });
  assert.equal(st.dispatch({ type: 'entity.cross', id: 'deck', to: 'side' }).ok, true);
  for (const id of ['deck', 'c2', 'c3', 's2']) assert.equal(st.scene.entities[id].output, 'side');
});

test('a card placed by the hand takes its slot, and may cross to another Deck in one transaction', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'deck2', kind: 'deck', output: 'side', edge: 'bottom' } });
  st.dispatch({ type: 'entity.add', entity: { id: 'c4', kind: 'card', output: 'side', within: 'deck2', app: 'music', order: 0 } });
  const rev = st.topologyRevision;
  st.dispatch({ type: 'hand.place', id: 'c1', to: 'main', deck: 'deck', at: 2 });
  assert.equal(st.topologyRevision, rev + 1);
  assert.equal(st.scene.entities.c1.order, 2);
  assert.deepEqual(['c2', 'c3'].map(id => st.scene.entities[id].order), [0, 1]);
  st.dispatch({ type: 'hand.place', id: 'c1', to: 'side', deck: 'deck2', at: 0 });
  assert.equal(st.scene.entities.c1.output, 'side');
  assert.equal(st.scene.entities.c1.within, 'deck2');
  assert.deepEqual(['c1', 'c4'].map(id => st.scene.entities[id].order), [0, 1]);
  assert.deepEqual(sceneErrors(st.scene), []);
  assert.deepEqual(st.violations, []);
});

test('the common hand keeps one order on every Deck; a local card stays last', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'deck2', kind: 'deck', output: 'side', edge: 'bottom' } });
  for (const [id, out, deck, app, order] of [
    ['f1', 'side', 'deck2', 'files', 0], ['t1', 'side', 'deck2', 'terminal', 1], ['p1', 'side', 'deck2', 'photos', 2],
    ['f2', 'main', 'deck', 'files', 3], ['t2', 'main', 'deck', 'terminal', 4],
  ]) st.dispatch({ type: 'entity.add', entity: { id, kind: 'card', output: out, within: deck, app, order, scope: app === 'photos' ? 'local' : 'common' } });
  st.dispatch({ type: 'hand.place', id: 't1', to: 'side', deck: 'deck2', at: 0 });
  const order = (deck, out) => Object.values(st.scene.entities)
    .filter(e => e.kind === 'card' && e.within === deck && e.output === out)
    .sort((a, b) => a.order - b.order).map(e => e.app);
  assert.deepEqual(order('deck2', 'side'), ['terminal', 'files', 'photos']);
  assert.deepEqual(order('deck', 'main'), ['terminal', 'files', 'files', 'terminal', 'code']);
  assert.equal(st.scene.entities.p1.order, 2, 'the local card follows the common ones');
  assert.deepEqual(sceneErrors(st.scene), []);
  assert.deepEqual(st.violations, []);
});

test('removing an entity removes what lives within it or comes out of it', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 's1', kind: 'sheet', output: 'main', attachedTo: 'c1' } });
  st.dispatch({ type: 'focus.set', id: 's1' });
  st.dispatch({ type: 'entity.remove', id: 'deck' });
  for (const id of ['deck', 'c1', 'c2', 'c3', 's1']) assert.ok(!st.scene.entities[id]);
  assert.equal(st.scene.focus, null);
});

test('reservations: a hover Bar overlays, a reserving one insets; drawers avoid the rail', () => {
  const out = createOutput({ id: 'o', rect: { x: 0, y: 0, w: 1280, h: 800 }, rail: 'left' });
  const over = resolveFrame(out, { bar: { id: 'bar', kind: 'bar', output: 'o', reserves: false } });
  assert.deepEqual(over.insets, { left: 10, top: 10, right: 10, bottom: 10 });
  const res = resolveFrame(out, {
    bar: { id: 'bar', kind: 'bar', output: 'o', reserves: true },
    deck: { id: 'deck', kind: 'deck', output: 'o', reserves: { edge: 'bottom', thickness: 96 } },
  });
  assert.deepEqual(res.insets, { left: 60, top: 10, right: 10, bottom: 96 });
  assert.deepEqual(res.workArea, { x: 60, y: 10, w: 1210, h: 694 });
  assert.equal(res.drawerEdge('left'), 'right');
  assert.equal(res.drawerEdge('top'), 'top');
  // per output: another output's reservations do not count
  const other = resolveFrame({ ...out, id: 'p' }, { bar: { id: 'bar', kind: 'bar', output: 'o', reserves: true } });
  assert.equal(other.insets.left, 10);
});

test('a panel’s page is paint; reopening it at another size is topology', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'set', kind: 'panel', output: 'main', attachedTo: 'deck', page: 'bar', size: { w: 900, h: 500 } } });
  const rev = st.topologyRevision;
  st.dispatch({ type: 'entity.set', id: 'set', patch: { page: 'audio' } });
  assert.equal(st.topologyRevision, rev);
  st.dispatch({ type: 'entity.set', id: 'set', patch: { size: { w: 700, h: 900 } } });
  assert.equal(st.topologyRevision, rev + 1);
  assert.deepEqual(st.violations, []);
});

test('arming a common app puts it on every Deck, before the local cards', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'deck2', kind: 'deck', output: 'side', edge: 'bottom' } });
  st.dispatch({ type: 'entity.add', entity: { id: 'f2', kind: 'card', output: 'side', within: 'deck2', app: 'files', scope: 'common', order: 0 } });
  st.dispatch({ type: 'entity.add', entity: { id: 'p2', kind: 'card', output: 'side', within: 'deck2', app: 'photos', scope: 'local', order: 1 } });
  const rev = st.topologyRevision;
  const r = st.dispatch({ type: 'hand.arm', app: 'notes', label: 'Notes', scope: 'common', output: 'main' });
  assert.equal(r.ok, true);
  assert.equal(st.topologyRevision, rev + 1, 'one transaction');
  for (const o of ['main', 'side']) {
    const cards = Object.values(st.scene.entities).filter(e => e.kind === 'card' && e.output === o).sort((a, b) => a.order - b.order);
    const i = cards.findIndex(e => e.app === 'notes');
    assert.ok(i >= 0, `${o}: the card exists`);
    assert.ok(cards.slice(i + 1).every(e => e.scope !== 'common'), `${o}: the common cards stay before the local ones`);
    if (o === 'side') assert.ok(i > cards.findIndex(e => e.app === 'files'), 'side: the new common follows the old ones');
  }
  assert.equal(st.scene.entities.p2.order, 2, 'the local card follows');
  assert.deepEqual(sceneErrors(st.scene), []);
  assert.deepEqual(st.violations, []);
});

test('arming a local app only makes one card; arming it common replaces the local one', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'deck2', kind: 'deck', output: 'side', edge: 'bottom' } });
  st.dispatch({ type: 'hand.arm', app: 'notes', label: 'Notes', scope: 'local', output: 'side' });
  const local = Object.values(st.scene.entities).filter(e => e.kind === 'card' && e.app === 'notes');
  assert.equal(local.length, 1);
  assert.equal(local[0].output, 'side');
  assert.equal(local[0].scope, 'local');
  st.dispatch({ type: 'hand.arm', app: 'notes', label: 'Notes', scope: 'common', output: 'main' });
  const now = Object.values(st.scene.entities).filter(e => e.kind === 'card' && e.app === 'notes');
  assert.equal(now.length, 2);
  assert.ok(now.every(e => e.scope === 'common'));
  assert.deepEqual(sceneErrors(st.scene), []);
});

test('disarming a common card removes it everywhere; a local one only on its output', () => {
  const st = desktop();
  st.dispatch({ type: 'entity.add', entity: { id: 'deck2', kind: 'deck', output: 'side', edge: 'bottom' } });
  st.dispatch({ type: 'entity.add', entity: { id: 'f2', kind: 'card', output: 'side', within: 'deck2', app: 'files', scope: 'common', order: 0 } });
  st.dispatch({ type: 'entity.add', entity: { id: 'p2', kind: 'card', output: 'side', within: 'deck2', app: 'photos', scope: 'local', order: 1 } });
  const rev = st.topologyRevision;
  st.dispatch({ type: 'hand.disarm', id: 'c1' });   // a common card (no scope set is local in this fixture)
  assert.equal(st.topologyRevision, rev + 1);
  st.dispatch({ type: 'hand.disarm', id: 'p2' });
  assert.equal(st.scene.entities.p2, undefined);
  // the fixture's c1 has no scope: it is a local card, so only it goes
  assert.equal(st.scene.entities.c1, undefined);
  assert.equal(st.scene.entities.f2.output, 'side');
  assert.deepEqual(sceneErrors(st.scene), []);
});

// found by the fuzz (tranche 8e)
function hands() {
  const st = createStore();
  for (const o of ['main', 'side']) {
    st.dispatch({ type: 'output.add', output: { id: o, rect: { x: o === 'main' ? 0 : 2000, y: 0, w: 1920, h: 1080 } } });
    st.dispatch({ type: 'entity.add', entity: { id: `deck.${o}`, kind: 'deck', output: o, edge: 'bottom' } });
  }
  for (const app of ['files', 'code', 'mail']) st.dispatch({ type: 'hand.arm', app, scope: 'common' });
  st.dispatch({ type: 'hand.arm', app: 'photos', scope: 'local', output: 'side' });
  st.dispatch({ type: 'hand.arm', app: 'notes', scope: 'local', output: 'side' });
  return st;
}
const deckApps = (st, o) => Object.values(st.scene.entities).filter(e => e.kind === 'card' && e.within === `deck.${o}`).sort((a, b) => a.order - b.order).map(e => `${e.app}:${e.order}`).join(' ');

test('a local card dropped among the common ones lands after them', () => {
  const st = hands();
  st.dispatch({ type: 'hand.place', id: 'card.side.app.photos', to: 'main', at: 0 });
  assert.equal(deckApps(st, 'main'), 'files:0 code:1 mail:2 photos:3');
});

test('the Deck a card leaves closes its gap', () => {
  const st = hands();
  st.dispatch({ type: 'hand.place', id: 'card.side.app.photos', to: 'main' });
  assert.equal(deckApps(st, 'side'), 'files:0 code:1 mail:2 notes:3');
});

test('a local card dropped where its app already is becomes one card there', () => {
  const st = hands();
  st.dispatch({ type: 'hand.arm', app: 'notes', scope: 'local', output: 'main' });
  st.dispatch({ type: 'entity.add', entity: { id: 'sheet.x', kind: 'sheet', output: 'side', attachedTo: 'card.side.app.notes' } });
  assert.equal(st.dispatch({ type: 'hand.place', id: 'card.side.app.notes', to: 'main', at: 3 }).ok, true);
  assert.equal(deckApps(st, 'main'), 'files:0 code:1 mail:2 notes:3');
  assert.equal(deckApps(st, 'side'), 'files:0 code:1 mail:2 photos:3');
  assert.ok(!st.scene.entities['sheet.x']);
});
