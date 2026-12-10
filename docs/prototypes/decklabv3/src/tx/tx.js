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

// ---- modules (8j) ----
const MODULE_KINDS = ['module', 'deckmodule'];
// a Deck's modules sit after its hand and before its cache
export const DECKMODULE_ORDER = 90;
// the cache's piles follow the module cards (8q)
export const STASH_ORDER = 100;
// (the AppStack's Deck card keeps its seed id, card.<out>.module.apps)
export const moduleId = (out, m, kind) => kind === 'module' ? `mod.${out}.${m}` : `card.${out}.module.${m === 'appstack' ? 'apps' : m}`;
// a module of an output, wherever it is (the Bar or the Deck)
export const moduleEntity = (scene, out, m) => Object.values(scene.entities).find(e => MODULE_KINDS.includes(e.kind) && e.output === out && e.module === m) || null;
// the place of an output's modules, as kept between sessions: the Bar's
// modules and the Deck's module cards, each list in its order
export function moduleLayout(scene, out) {
  const of = kind => Object.values(scene.entities).filter(e => e.kind === kind && e.output === out)
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id)).map(e => e.module);
  return { bar: of('module'), deck: of('deckmodule') };
}
// the intents that put an output's modules back where a kept layout says: a
// module it names is placed (or converted) at its rank, one it does not name
// stays where it is, after them; an unknown or repeated name is ignored
export function restoreModules(scene, out, layout) {
  if (!layout || !Array.isArray(layout.bar) || !Array.isArray(layout.deck)) return [];
  const kind = {};
  for (const e of Object.values(scene.entities)) if (MODULE_KINDS.includes(e.kind) && e.output === out) kind[e.module] = e.kind;
  const seen = new Set(), intents = [];
  for (const [to, k, names] of [['bar', 'module', layout.bar], ['deck', 'deckmodule', layout.deck]]) {
    let at = 0;
    for (const m of names) {
      if (typeof m !== 'string' || !kind[m] || seen.has(m)) continue;
      seen.add(m);
      const id = moduleId(out, m, kind[m]);
      intents.push(kind[m] === k ? { type: 'module.place', id, at } : { type: 'module.convert', id, to, at });
      kind[m] = k; at++;
    }
  }
  return intents;
}
const modulesIn = (entities, within, kind) => Object.values(entities).filter(x => x.kind === kind && x.within === within)
  .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
const renumber = (entities, list, kind) => list.forEach((x, k) => { entities[x.id] = { ...entities[x.id], order: (kind === 'deckmodule' ? DECKMODULE_ORDER : 0) + k }; });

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
    // the other Deck already holds this app: the two cards become one (as
    // v2's carryHandCard), the one already there takes the slot
    const twin = Object.values(s.entities).find(x => x.kind === 'card' && x.within === deck && x.app === e.app && x.id !== i.id);
    if (twin) {
      delete entities[i.id];
      for (const x of Object.values(entities)) if (x.attachedTo === i.id || x.anchor === i.id) delete entities[x.id];
    }
    const placed = twin ? entities[twin.id] : entities[i.id], common = placed.scope === 'common';
    const list = Object.values(entities)
      .filter(x => x.kind === 'card' && x.within === deck && x.output === to && x.id !== placed.id)
      .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
    // a common card keeps its place among the common ones: the local cards
    // always follow them (J10), whichever Deck the hand let it go on
    let at = Math.max(0, Math.min(i.at ?? list.length, list.length));
    // and a local card always follows them, wherever it was dropped
    const nCommon = list.filter(x => x.scope === 'common').length;
    if (common) at = Math.min(at, nCommon);
    else at = Math.max(at, nCommon);
    list.splice(at, 0, placed);
    list.forEach((c, k) => { entities[c.id] = { ...entities[c.id], order: k }; });
    // the Deck it left closes the gap
    if (e.within !== deck) Object.values(entities)
      .filter(x => x.kind === 'card' && x.within === e.within && x.output === e.output)
      .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id))
      .forEach((c, k) => { entities[c.id] = { ...entities[c.id], order: k }; });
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
  // the hand: arming an app makes a card. A common card is on every output's
  // Deck (one common hand, J10); a local card only on the output asked for.
  'hand.arm': { cls: 'topology', apply: (s, i) => {
    const label = i.label || i.app;
    // the Deck of an output is found by its kind and output, never by a name
    const deckOf = o => Object.values(s.entities).find(e => e.kind === 'deck' && e.output === o)?.id;
    const outs = Object.keys(s.outputs).filter(o => deckOf(o));
    const targets = i.scope === 'common' ? outs : [i.output].filter(o => deckOf(o));
    if (!targets.length) return s;
    const entities = { ...s.entities };
    const cards = () => Object.values(entities).filter(e => e.kind === 'card');
    if (i.scope === 'common') {
      // one common hand: a local arming of the same app becomes redundant
      for (const e of cards()) if (e.app === i.app && e.scope !== 'common') delete entities[e.id];
      if (cards().some(e => e.app === i.app && e.scope === 'common')) return { ...s, entities };
    } else if (cards().some(e => e.app === i.app && e.output === i.output && e.scope !== 'common')) return s;
    if (cards().some(e => e.app === i.app && e.scope === 'common')) return s;
    // the card's mode (join or launch, 8q) belongs to the app: a new card of
    // an app already in a hand takes it
    const mode = Object.values(s.entities).find(e => e.kind === 'card' && e.app === i.app && e.state?.mode)?.state.mode;
    // a joker (8o) is keyed joker:<macro> and carries its macro
    const macro = String(i.app).startsWith('joker:') ? i.app.slice(6) : null;
    for (const o of targets) {
      const id = `card.${o}.app.${String(i.app).replace(':', '.')}`;
      if (!entities[id]) entities[id] = { id, kind: 'card', output: o, within: deckOf(o), app: i.app, label, scope: i.scope, order: 1e9, ...(mode ? { state: { mode } } : {}), ...(macro ? { macro } : {}) };
    }
    // renumber every Deck: the common cards first, the local ones after
    for (const o of outs) {
      const deck = deckOf(o);
      const mine = Object.values(entities).filter(e => e.kind === 'card' && e.within === deck && e.output === o);
      const common = mine.filter(e => e.scope === 'common').sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
      const local = mine.filter(e => e.scope !== 'common').sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
      [...common, ...local].forEach((e, k) => { entities[e.id] = { ...entities[e.id], order: k }; });
    }
    return { ...s, entities };
  } },
  'hand.disarm': { cls: 'topology', apply: (s, i) => {
    const card = s.entities[i.id];
    if (!card || card.kind !== 'card') return s;
    // a common card leaves the common hand everywhere; a local one only here
    const gone = card.scope === 'common'
      ? new Set(Object.values(s.entities).filter(e => e.kind === 'card' && e.app === card.app && e.scope === 'common').map(e => e.id))
      : new Set([card.id]);
    const entities = { ...s.entities };
    for (const id of gone) delete entities[id];
    for (const e of Object.values(entities)) {
      if ((e.kind === 'sheet' && gone.has(e.attachedTo)) || (e.kind === 'panel' && gone.has(e.anchor))) delete entities[e.id];
    }
    const outs = new Set(Object.values(s.entities).filter(e => gone.has(e.id)).map(e => e.output));
    const deckOf = o => Object.values(s.entities).find(e => e.kind === 'deck' && e.output === o)?.id;
    for (const o of outs) {
      const deck = deckOf(o);
      const mine = Object.values(entities).filter(e => e.kind === 'card' && e.within === deck && e.output === o)
        .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
      mine.forEach((e, k) => { entities[e.id] = { ...entities[e.id], order: k }; });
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
  // ---- the Gnosix modules, between the Bar and the Deck (Q-07 B, 8j) ----
  // Two kinds: a Bar module (`module`, within the Bar) and a Deck module
  // (`deckmodule`, within the Deck, after the hand). A module moves and
  // reorders inside its container (module.place), and passes from one to the
  // other by a conversion (module.convert): the entity of the other kind takes
  // its place, with its module, label and state; what pointed at it (a
  // surface's opener, the focus) follows. Never the hold ring: that is the
  // cards' and the windows'.
  'module.place': { cls: 'topology', apply: (s, i) => {
    const e = s.entities[i.id];
    if (!e || !MODULE_KINDS.includes(e.kind)) return s;
    const entities = { ...s.entities };
    const list = modulesIn(entities, e.within, e.kind).filter(x => x.id !== e.id);
    list.splice(Math.max(0, Math.min(list.length, i.at ?? list.length)), 0, e);
    renumber(entities, list, e.kind);
    return { ...s, entities };
  } },
  'module.convert': { cls: 'topology', apply: (s, i) => {
    const e = s.entities[i.id], to = i.to === 'bar' ? 'module' : i.to === 'deck' ? 'deckmodule' : null;
    if (!e || !MODULE_KINDS.includes(e.kind) || !to || to === e.kind) return s;
    const host = Object.values(s.entities).find(x => x.kind === (to === 'module' ? 'bar' : 'deck') && x.output === e.output);
    if (!host) return s;
    const id = moduleId(e.output, e.module, to);
    const next = { id, kind: to, output: e.output, within: host.id, module: e.module, label: e.label, ...(e.state ? { state: e.state } : {}), ...(e.app ? { app: e.app } : {}) };
    const entities = {};
    for (const [k, x] of Object.entries(s.entities)) {
      if (k === e.id) continue;
      const r = { ...x };
      for (const f of ['returnTo', 'anchor', 'attachedTo']) if (r[f] === e.id) r[f] = id;
      entities[k] = r;
    }
    entities[id] = next;
    const from = modulesIn(entities, e.within, e.kind);
    renumber(entities, from, e.kind);
    const list = modulesIn(entities, host.id, to).filter(x => x.id !== id);
    list.splice(Math.max(0, Math.min(list.length, i.at ?? list.length)), 0, next);
    renumber(entities, list, to);
    return { ...s, entities, focus: s.focus === e.id ? id : s.focus };
  } },
  // the cache's piles on a Deck (8q, Q-15): a change of the set of piles is
  // a topology (a card comes or goes); a count or a top card is a paint
  // (entity.set state). The piles take the place of the cache's cards, in
  // order after the module cards; a sheet of a pile that went goes with it.
  'stash.piles': { cls: 'topology', apply: (s, i) => {
    const deck = Object.values(s.entities).find(e => e.kind === 'deck' && e.output === i.output);
    if (!deck || !Array.isArray(i.piles) || !i.piles.length) return s;
    const entities = { ...s.entities }, keep = new Set(i.piles.map(p => p.id)), base = STASH_ORDER;
    const old = Object.values(s.entities).filter(e => e.kind === 'stash' && e.within === deck.id);
    for (const e of old) if (!keep.has(e.id)) delete entities[e.id];
    for (const e of Object.values(entities)) if (e.kind === 'sheet' && s.entities[e.attachedTo]?.kind === 'stash' && !entities[e.attachedTo]) delete entities[e.id];
    i.piles.forEach((p, k) => {
      const was = s.entities[p.id];
      entities[p.id] = { ...(was || {}), id: p.id, kind: 'stash', output: i.output, within: deck.id, order: base + k, label: 'Cache', title: p.title ?? null, state: p.state || { count: 0 } };
    });
    return { ...s, entities, focus: entities[s.focus] ? s.focus : null };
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

// The hand's invariants (J10), on the whole scene: one common hand, the same
// apps in the same order on every output that has a Deck; local cards after
// the common ones, never an app twice on one Deck; each Deck's order is 0..n-1;
// a surface comes out of something that exists.
export function handErrors(s) {
  const errors = [];
  const decks = Object.values(s.entities).filter(e => e.kind === 'deck');
  let seq = null;
  for (const d of decks) {
    const cards = Object.values(s.entities).filter(e => e.kind === 'card' && e.within === d.id)
      .sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
    const orders = cards.map(c => c.order);
    if (orders.some((o, k) => o !== k)) errors.push(`${d.id}: orders ${orders.join(',')}`);
    const apps = cards.map(c => c.app);
    if (new Set(apps).size !== apps.length) errors.push(`${d.id}: an app twice (${apps.join(',')})`);
    const firstLocal = cards.findIndex(c => c.scope !== 'common');
    if (firstLocal >= 0 && cards.slice(firstLocal).some(c => c.scope === 'common')) errors.push(`${d.id}: a common card after a local one`);
    const mine = cards.filter(c => c.scope === 'common').map(c => c.app).join(',');
    if (seq === null) seq = mine;
    else if (seq !== mine) errors.push(`${d.id}: common hand ${mine} ≠ ${seq}`);
  }
  for (const e of Object.values(s.entities)) {
    if (e.anchor && !s.entities[e.anchor]) errors.push(`${e.id}: anchor ${e.anchor} gone`);
  }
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
      store.log.push({ type: intent.type, cls, topology: changed, id: intent.id ?? intent.entity?.id ?? null });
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

// The modules' invariants (8j): a module is on one output once, in its Bar or
// its Deck, never both; a Bar's modules are ordered 0..n-1, a Deck's from
// DECKMODULE_ORDER, below its cache.
export function moduleErrors(s) {
  const errors = [], seen = new Map();
  for (const e of Object.values(s.entities)) {
    if (!MODULE_KINDS.includes(e.kind)) continue;
    const k = `${e.output}:${e.module}`;
    if (seen.has(k)) errors.push(`${k}: twice (${seen.get(k)}, ${e.id})`);
    seen.set(k, e.id);
    if (e.id !== moduleId(e.output, e.module, e.kind)) errors.push(`${e.id}: not the id of a ${e.kind} ${e.module}`);
  }
  for (const c of Object.values(s.entities).filter(e => e.kind === 'bar' || e.kind === 'deck')) {
    const kind = c.kind === 'bar' ? 'module' : 'deckmodule', base = kind === 'module' ? 0 : DECKMODULE_ORDER;
    const orders = modulesIn(s.entities, c.id, kind).map(x => x.order);
    if (orders.some((o, k) => o !== base + k)) errors.push(`${c.id}: module orders ${orders.join(',')}`);
    const stash = Object.values(s.entities).find(e => e.kind === 'stash' && e.within === c.id);
    if (stash && orders.some(o => o >= stash.order)) errors.push(`${c.id}: a module after the cache`);
  }
  return errors;
}

