// The scene under random intents (review v3 · parity with v2's fuzz): the
// hand (J10), the surfaces, crossings, paint, and the keyboard model. After
// every step the scene is coherent, the hand keeps its invariants, a paint
// never moves the topology, and the keyboard's focus is an item that exists.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { seed, APPS } from '../src/render/seed.js';
import { createStore, handErrors, sceneErrors, topologyKey } from '../src/tx/tx.js';
import { createWM } from '../src/wm/wm.js';
import { key, regions, surfaceStack } from '../src/a11y/a11y.js';

function rng(seed) { let s = seed >>> 0; return () => (s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32; }

for (const SEED of [7, 99, 2026]) test(`2 000 random intents keep the scene, the hand and the keyboard valid (seed ${SEED})`, () => {
  const r = rng(SEED), pick = a => a[Math.floor(r() * a.length)];
  const st = createStore(), wm = createWM();
  seed(st, wm, { outputs: ['main', 'side'] });
  const outs = Object.keys(st.scene.outputs);
  const apps = APPS.map(a => a[0]).filter(a => a !== 'settings' && a !== 'appstack');
  const of = kind => Object.values(st.scene.entities).filter(e => e.kind === kind);
  let kb = Object.fromEntries(outs.map(o => [o, { region: null, index: 0 }]));
  const ops = [
    () => st.dispatch({ type: 'hand.arm', app: pick(apps), scope: r() < 0.5 ? 'common' : 'local', output: pick(outs) }),
    () => { const c = pick(of('card')); c && st.dispatch({ type: 'hand.disarm', id: c.id }); },
    () => { const c = pick(of('card')); c && st.dispatch({ type: 'hand.place', id: c.id, to: c.scope === 'common' ? c.output : pick(outs), at: Math.floor(r() * 10) }); },
    () => { const c = pick([...of('card'), ...of('stash')]); if (!c) return; for (const s of surfaceStack(st.scene, c.output).filter(e => e.kind === 'sheet')) st.dispatch({ type: 'entity.remove', id: s.id }); st.dispatch({ type: 'entity.add', entity: { id: `sheet.${c.id}`, kind: 'sheet', output: c.output, attachedTo: c.id, openedAt: st.revision } }); },
    () => { const m = pick(of('deckmodule')); if (!m || st.scene.entities[`panel.${m.output}.settings`]) return; st.dispatch({ type: 'entity.add', entity: { id: `panel.${m.output}.settings`, kind: 'panel', output: m.output, attachedTo: `deck.${m.output}`, anchor: m.id, returnTo: m.id, page: 'bar', openedAt: st.revision, size: { w: 600, h: 400 } } }); },
    () => {
      // paint: a page, a title, a state, a focus — never a topology revision
      const t = st.topologyRevision, p = pick(of('panel')), c = pick(of('card'));
      if (p) st.dispatch({ type: 'entity.set', id: p.id, patch: { page: pick(['bar', 'audio', 'about']) } });
      if (c) st.dispatch({ type: 'entity.set', id: c.id, patch: { title: 'T' + Math.floor(r() * 9), state: { pinned: r() < 0.5 } } });
      if (c) st.dispatch({ type: 'focus.set', id: c.id });
      assert.equal(st.topologyRevision, t, 'a paint moved the topology');
    },
    () => { const o = pick(outs); st.dispatch({ type: 'output.set', id: o, patch: { rail: pick(['left', 'top', 'right']) } }); },
    () => {
      // the keyboard: a random key on a random output; Escape may close a surface
      const o = pick(outs), k = pick(['Tab', 'Shift+Tab', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'Escape']);
      const items = Object.fromEntries(surfaceStack(st.scene, o).map(s => [s.id, [`${s.id}.a`, `${s.id}.b`]]));
      const res = key(st.scene, o, kb[o], k, { items });
      for (const i of res.intents) st.dispatch(i);
      kb[o] = res.state;
      // the key's answer: a focus that is an item of the scene as it is now
      // (Escape returns to the host it closed, which is an entity)
      const after = Object.fromEntries(surfaceStack(st.scene, o).map(s => [s.id, [`${s.id}.a`, `${s.id}.b`]]));
      const all = regions(st.scene, o, { items: after }).flatMap(x => x.items);
      assert.ok(res.focus === null || all.includes(res.focus) || !!st.scene.entities[res.focus], `${o} ${k} → ${res.focus}`);
    },
  ];
  for (let i = 0; i < 2000; i++) {
    const k = Math.floor(r() * ops.length);
    ops[k]();
    const where = `step ${i}, op ${k}`;
    assert.deepEqual(sceneErrors(st.scene), [], where);
    assert.deepEqual(handErrors(st.scene), [], where);
    assert.deepEqual(st.violations, [], where);
  }
  // the topology key is a function of the scene alone (no hidden state)
  assert.equal(topologyKey(st.scene), topologyKey(JSON.parse(JSON.stringify(st.scene))));
});
