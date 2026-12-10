// Transactions (review v3 · 04, minimal transactions). Every change to the
// scene is an intent; its reducer returns the next scene, and its class says
// what must be recomputed:
//   topology  — membership, outputs, reservations, measured sizes, the rail
//   motion    — animated positions (the shape follows, nothing renegotiates)
//   paint     — title, focus, icon, armed state: nothing topological
//   semantics — language, non-geometric settings (may lead to a remeasure)
//
// topologyRevision moves only when a topology transaction changed a
// topological input. A transaction declared otherwise that changes one is
// recorded as a violation (and still recomputes, so the shape is never stale).

import { PAINT_FIELDS, entityErrors } from '../scene/kinds.js';
import { createOutput, resolveFrame } from '../topology/outputs.js';

export const CLASSES = ['topology', 'motion', 'paint', 'semantics'];

export function emptyScene() {
  return { outputs: {}, entities: {}, focus: null, lang: 'fr' };
}

const topoView = e => Object.fromEntries(Object.entries(e).filter(([k]) => !PAINT_FIELDS.includes(k)).sort());
export function topologyKey(scene) {
  const ents = Object.keys(scene.entities).sort().map(id => topoView(scene.entities[id]));
  const outs = Object.keys(scene.outputs).sort().map(id => {
    const { id: oid, rect, scale, rail, metrics } = scene.outputs[id];
    return { oid, rect, scale, rail, metrics };
  });
  return JSON.stringify([outs, ents]);
}

const withEntity = (s, e) => ({ ...s, entities: { ...s.entities, [e.id]: e } });

// Each intent: its class (or a function of the intent), and its reducer.
export const INTENTS = {
  'output.add': { cls: 'topology', apply: (s, i) => ({ ...s, outputs: { ...s.outputs, [i.output.id]: createOutput(i.output) } }) },
  'output.set': { cls: 'topology', apply: (s, i) => ({ ...s, outputs: { ...s.outputs, [i.id]: { ...s.outputs[i.id], ...i.patch } } }) },
  'output.remove': { cls: 'topology', apply: (s, i) => {
    const outputs = { ...s.outputs }; delete outputs[i.id];
    const entities = Object.fromEntries(Object.entries(s.entities).filter(([, e]) => e.output !== i.id));
    return { ...s, outputs, entities };
  } },
  'entity.add': { cls: 'topology', apply: (s, i) => withEntity(s, { ...i.entity }) },
  'entity.remove': { cls: 'topology', apply: (s, i) => {
    // what lives within it or comes out of it goes with it
    const gone = new Set([i.id]);
    let grew = true;
    while (grew) { grew = false; for (const e of Object.values(s.entities)) if (!gone.has(e.id) && (gone.has(e.within) || gone.has(e.attachedTo))) { gone.add(e.id); grew = true; } }
    return { ...s, entities: Object.fromEntries(Object.entries(s.entities).filter(([id]) => !gone.has(id))), focus: gone.has(s.focus) ? null : s.focus };
  } },
  'entity.set': {
    cls: i => Object.keys(i.patch).every(k => PAINT_FIELDS.includes(k)) ? 'paint' : 'topology',
    apply: (s, i) => withEntity(s, { ...s.entities[i.id], ...i.patch }),
  },
  // a card placed by the hand: it may cross to another output's Deck, and it
  // takes its slot there. One transaction: the move, the re-parent and both
  // orders, so the shape is never computed between two half-states.
  'hand.place': { cls: 'topology', apply: (s, i) => {
    const e = s.entities[i.id];
    if (!e || e.kind !== 'card') return s;
    const to = i.to ?? e.output, deck = i.deck ?? `deck.${to}`;
    if (!s.entities[deck] || s.entities[deck].kind !== 'deck') return s;
    const entities = { ...s.entities, [i.id]: { ...e, output: to, within: deck } };
    const placed = entities[i.id], common = placed.scope === 'common';
    const list = Object.values(entities)
      .filter(x => x.kind === 'card' && x.within === deck && x.output === to && x.id !== i.id)
      .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
    // a common card keeps its place among the common ones: the local cards
    // always follow them (J10), whichever Deck the hand let it go on
    let at = Math.max(0, Math.min(i.at ?? list.length, list.length));
    if (common) at = Math.min(at, list.filter(x => x.scope === 'common').length);
    list.splice(at, 0, placed);
    list.forEach((c, k) => { entities[c.id] = { ...entities[c.id], order: k }; });
    // the common hand is one order on every output: the other Decks follow
    if (common) {
      const seq = list.filter(x => x.scope === 'common').map(x => x.app);
      for (const [id, host] of Object.entries(entities)) {
        if (host.kind !== 'deck' || id === deck) continue;
        const mine = Object.values(entities)
          .filter(x => x.kind === 'card' && x.within === id && x.output === host.output && x.scope === 'common')
          .sort((a, b) => seq.indexOf(a.app) - seq.indexOf(b.app));
        const locals = Object.values(entities)
          .filter(x => x.kind === 'card' && x.within === id && x.output === host.output && x.scope !== 'common')
          .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
        [...mine, ...locals].forEach((c, k) => { entities[c.id] = { ...entities[c.id], order: k }; });
      }
    }
    return { ...s, entities };
  } },
  // a crossing to another output: the entity and everything within it or
  // attached to it move together (one transaction, no swapped globals)
  'entity.cross': { cls: 'topology', apply: (s, i) => {
    const moving = new Set([i.id]);
    let grew = true;
    while (grew) { grew = false; for (const e of Object.values(s.entities)) if (!moving.has(e.id) && (moving.has(e.within) || moving.has(e.attachedTo))) { moving.add(e.id); grew = true; } }
    const entities = { ...s.entities };
    for (const id of moving) entities[id] = { ...entities[id], output: i.to };
    return { ...s, entities };
  } },
  'focus.set': { cls: 'paint', apply: (s, i) => ({ ...s, focus: i.id }) },
  'lang.set': { cls: 'semantics', apply: (s, i) => ({ ...s, lang: i.lang }) },
};

export function sceneErrors(s) {
  const errors = [];
  for (const e of Object.values(s.entities)) {
    errors.push(...entityErrors(e, s.entities));
    if (!s.outputs[e.output]) errors.push(`${e.id}: output ${e.output} does not exist`);
  }
  if (s.focus !== null && !s.entities[s.focus]) errors.push(`focus: ${s.focus} does not exist`);
  return errors;
}

export function createStore(scene = emptyScene()) {
  const store = {
    scene, revision: 0, topologyRevision: 0, violations: [], log: [],
    frames: new Map(), framesAt: -1,
    dispatch(intent) {
      const def = INTENTS[intent.type];
      if (!def) throw new Error(`unknown intent ${intent.type}`);
      const cls = typeof def.cls === 'function' ? def.cls(intent) : def.cls;
      const next = def.apply(store.scene, intent);
      const errors = sceneErrors(next);
      // refused whole: the scene stays as it was
      if (errors.length) { store.log.push({ type: intent.type, cls, refused: errors }); return { ok: false, errors }; }
      const before = topologyKey(store.scene), after = topologyKey(next);
      const changed = before !== after;
      if (changed && cls !== 'topology') store.violations.push({ type: intent.type, cls });
      store.scene = next;
      store.revision++;
      if (changed) store.topologyRevision++;
      store.log.push({ type: intent.type, cls, topology: changed });
      return { ok: true, cls, topology: changed };
    },
    // The frame of an output, recomputed only after a topology revision.
    frame(outputId) {
      if (store.framesAt !== store.topologyRevision) { store.frames.clear(); store.framesAt = store.topologyRevision; }
      if (!store.frames.has(outputId)) store.frames.set(outputId, resolveFrame(store.scene.outputs[outputId], store.scene.entities));
      return store.frames.get(outputId);
    },
  };
  return store;
}
