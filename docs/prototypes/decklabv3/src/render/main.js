// decklabv3's page: one store (the scene), one wm (the windows), one view per
// output. The loop draws; it never decides. Everything a test needs is on
// window.decklab.
import { createStore, sceneErrors } from '../tx/tx.js';
import { createWM, exportLayout } from '../wm/wm.js';
import { seed } from './seed.js';
import { createView } from './view.js';
import { key as a11yKey, surfaceStack, regions } from '../a11y/a11y.js';
import { applyTokens } from './tokens.js';

applyTokens(document.documentElement);

const store = createStore();
const wm = createWM({ layout: 'dwindle', gapsIn: 6, gapsOut: 12 });
seed(store, wm);

const holder = document.getElementById('holder');
const views = Object.keys(store.scene.outputs).map(id => createView(store, wm, id, holder));
const reduced = matchMedia('(prefers-reduced-motion: reduce)');

// place the outputs as they are arranged, scaled to the stage
function fit() {
  const outs = Object.values(store.scene.outputs);
  const x0 = Math.min(...outs.map(o => o.rect.x)), y0 = Math.min(...outs.map(o => o.rect.y));
  const x1 = Math.max(...outs.map(o => o.rect.x + o.rect.w)), y1 = Math.max(...outs.map(o => o.rect.y + o.rect.h));
  const st = document.getElementById('stage').getBoundingClientRect();
  const k = Math.min((st.width - 32) / (x1 - x0), (st.height - 32) / (y1 - y0));
  holder.style.width = (x1 - x0) * k + 'px'; holder.style.height = (y1 - y0) * k + 'px';
  for (const v of views) {
    const o = store.scene.outputs[v.id];
    Object.assign(v.root.style, { left: (o.rect.x - x0) * k + 'px', top: (o.rect.y - y0) * k + 'px', transform: `scale(${k})` });
  }
}
addEventListener('resize', fit);

// the clock: its text is a paint; its measured size is topology, and only
// when it changes (a narrower or wider time), never on every tick
function clock() {
  const now = new Date(), text = now.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  for (const v of views) {
    const id = `mod.${v.id}.clock`, e = store.scene.entities[id];
    if (!e) continue;
    if (e.title !== text) store.dispatch({ type: 'entity.set', id, patch: { title: text } });
    const n = v.root.querySelector(`[data-entity="${id}"]`);
    if (!n) continue;
    n.textContent = text;
    const size = { w: Math.ceil(n.scrollWidth), h: Math.ceil(n.scrollHeight) };
    if (!e.size || e.size.w !== size.w || e.size.h !== size.h) store.dispatch({ type: 'entity.set', id, patch: { size } });
  }
}

// ---- the keyboard: one model (a11y.js), applied here ----
// The output the keyboard works on: the last one the pointer entered.
let kbOut = 'main';
const kb = {};  // output → keyboard state
for (const v of views) { kb[v.id] = { region: null, index: 0 }; v.root.addEventListener('pointerenter', () => { kbOut = v.id; }); }
function focusEntity(id) {
  for (const n of document.querySelectorAll('#holder [data-entity]')) if (n.tabIndex === 0 && n.dataset.entity !== id) n.tabIndex = -1;
  const n = id && document.querySelector(`#holder [data-entity="${CSS.escape(id)}"]`);
  if (n) { n.tabIndex = 0; n.focus(); }
}
function apply(intents) { for (const i of intents) store.dispatch(i); afterTopology(); }
const KEYS = new Set(['Tab', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'Escape']);
document.addEventListener('keydown', ev => {
  if (!KEYS.has(ev.key)) return;
  const v = views.find(x => x.id === kbOut);
  // the keyboard state follows the element that really has the focus (a click
  // may have moved it): its region and index come from the same model
  const cur = document.activeElement?.dataset?.entity;
  if (cur) {
    const reg = regions(store.scene, v.id, { items: v.items() }).find(r => r.items.includes(cur));
    if (reg) kb[v.id] = { ...kb[v.id], region: reg.region, index: reg.items.indexOf(cur) };
  }
  const k = ev.key === 'Tab' && ev.shiftKey ? 'Shift+Tab' : ev.key;
  const r = a11yKey(store.scene, v.id, kb[v.id], k, { items: v.items() });
  ev.preventDefault();
  kb[v.id] = r.state;
  apply(r.intents);
  focusEntity(r.focus);
});

// clicks: a card opens its sheet (one per output), a menu item acts and closes it
function openSheet(cardId) {
  const card = store.scene.entities[cardId];
  const open = surfaceStack(store.scene, card.output).filter(e => e.kind === 'sheet');
  const same = open.some(e => e.attachedTo === cardId);
  apply(open.map(e => ({ type: 'entity.remove', id: e.id })));
  if (!same) apply([{ type: 'entity.add', entity: { id: `sheet.${cardId}`, kind: 'sheet', output: card.output, attachedTo: cardId, openedAt: store.revision, label: 'Actions' } }]);
}
document.getElementById('holder').addEventListener('click', ev => {
  const n = ev.target.closest('[data-entity]');
  if (!n) return;
  const e = store.scene.entities[n.dataset.entity];
  if (e?.kind === 'card') { openSheet(e.id); return; }
  if (n.getAttribute('role') === 'menuitem') {
    const sheet = n.closest('.sheet')?.dataset.entity, back = store.scene.entities[sheet]?.attachedTo;
    apply([{ type: 'entity.remove', id: sheet }]);
    if (back) focusEntity(back);
  }
});

// after a topology change, the views measure what is new (a sheet's content)
function afterTopology() {
  for (const v of views) v.topology();
  for (const v of views) for (const i of v.measure()) store.dispatch(i);
}

let last = performance.now();
function loop(now) {
  const dt = Math.min(64, now - last); last = now;
  for (const v of views) v.frame(dt, reduced.matches);
  readout();
  requestAnimationFrame(loop);
}

function readout() {
  const ro = document.getElementById('ro');
  const avg = v => v.profileMs.length ? v.profileMs.reduce((a, b) => a + b, 0) / v.profileMs.length : 0;
  ro.textContent = `rév. ${store.revision} · topologie ${store.topologyRevision} · violations ${store.violations.length} · forme ${views.map(v => `${v.id} ${avg(v).toFixed(2)} ms`).join(' / ')}`;
}

window.decklab = {
  store, wm, views,
  scene: () => store.scene,
  layout: () => exportLayout(wm),
  profileMs: () => Object.fromEntries(views.map(v => [v.id, { avg: v.profileMs.reduce((a, b) => a + b, 0) / Math.max(1, v.profileMs.length), max: Math.max(0, ...v.profileMs) }])),
  checks: () => [
    { name: 'scène cohérente', errors: sceneErrors(store.scene) },
    { name: 'aucune transaction mal classée', errors: store.violations.map(x => `${x.type} déclaré ${x.cls}`) },
    ...views.flatMap(v => v.checks()),
  ],
  // the shell's open defect, measured here: n title changes and focus moves
  titleBench(n = 1000) {
    const before = store.topologyRevision, t0 = performance.now();
    for (let i = 0; i < n; i++) {
      store.dispatch({ type: 'entity.set', id: 'card.main.1', patch: { title: 'Fichiers — ' + i } });
      store.dispatch({ type: 'focus.set', id: i % 2 ? 'card.main.1' : 'card.main.2' });
    }
    return { revisions: store.topologyRevision - before, ms: performance.now() - t0 };
  },
  hover(outputId, u) { const v = views.find(x => x.id === outputId); v.hover = u; },
  keyboard: () => ({ output: kbOut, ...kb[kbOut] }),
  openSheet,
};

// build every view before the first measure: the clock's size must be known
// at load, not discovered a second later
afterTopology();
fit();
clock(); setInterval(clock, 1000);
requestAnimationFrame(loop);
