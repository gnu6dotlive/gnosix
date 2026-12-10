// decklabv3's page: one store (the scene), one wm (the windows), one view per
// output. The loop draws; it never decides. Everything a test needs is on
// window.decklab.
import { createStore, sceneErrors } from '../tx/tx.js';
import { createWM, exportLayout, openWindow, focusWindow, stashWindow, drawWindow, stashList } from '../wm/wm.js';
import { defaultContracts } from '../motion/motion.js';
import { appName, appIcon } from './seed.js';
import { seed } from './seed.js';
import { createView, SHAPE } from './view.js';
import { key as a11yKey, surfaceStack, regions } from '../a11y/a11y.js';
import { applyTokens } from './tokens.js';

applyTokens(document.documentElement);

const store = createStore();
const wm = createWM({ layout: 'dwindle', gapsIn: 6, gapsOut: 12 });
seed(store, wm);

const holder = document.getElementById('holder');
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const motion = defaultContracts();
// the lab's settings (the Réglages edit them)
const prefs = {
  barReveal: 'hover', barRevealReserves: false, barHideMs: 450,
  barPanels: 'envelope', barPanelOpen: 'hover', barPanelDwellMs: 180,
};
const emit = intents => apply(intents);
const views = Object.keys(store.scene.outputs).map(id => createView(store, wm, id, holder, { motion, overrides: () => ({}), reduced: () => reduced.matches, prefs, emit }));
// a setting that changes a reservation is a topology transaction on the bars
function applyPrefs() {
  for (const v of views) {
    const id = `bar.${v.id}`, reserves = prefs.barReveal === 'always' || prefs.barRevealReserves;
    if (store.scene.entities[id] && store.scene.entities[id].reserves !== reserves) store.dispatch({ type: 'entity.set', id, patch: { reserves } });
  }
  for (const e of Object.values(store.scene.entities)) if (e.kind === 'envelope') views.find(v => v.id === e.output)?.renderEnvelope(e);
  afterTopology();
  repaintPanels();
}
// a page shows the live values: after a change it is drawn again, and the
// keyboard stays on the control it was on
function repaintPanels() {
  for (const e of Object.values(store.scene.entities)) {
    if (e.kind !== 'panel') continue;
    const had = document.activeElement?.dataset?.entity;
    viewOf(e.output)?.renderPage(e);
    if (had && document.querySelector(`#holder [data-entity="${CSS.escape(had)}"]`)) focusEntity(had);
  }
}
function setPref(k, val) { prefs[k] = val; applyPrefs(); }
const viewOf = out => views.find(v => v.id === out);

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
  if (n) { n.closest('[inert]')?.removeAttribute('inert'); n.tabIndex = 0; n.focus(); }
}
function apply(intents) { for (const i of intents) store.dispatch(i); afterTopology(); }
const KEYS = new Set(['Tab', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'Escape']);
document.addEventListener('keydown', ev => {
  if (!KEYS.has(ev.key)) return;
  const ae = document.activeElement;
  // a range keeps its own keys along its axis; a radio group moves its
  // selection with them (the ARIA radio pattern)
  if (ae?.type === 'range' && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(ev.key)) return;
  if (ae?.getAttribute('role') === 'radio' && (ev.key === 'ArrowLeft' || ev.key === 'ArrowRight')) {
    ev.preventDefault();
    const radios = [...ae.parentElement.querySelectorAll('[role=radio]')], i = radios.indexOf(ae);
    const next = radios[(i + (ev.key === 'ArrowRight' ? 1 : -1) + radios.length) % radios.length];
    if (next.getAttribute('aria-disabled') !== 'true') { panelAct(next); focusEntity(next.dataset.entity); }
    return;
  }
  const v = views.find(x => x.id === kbOut);
  // the keyboard state follows the element that really has the focus (a click
  // may have moved it): its region and index come from the same model
  const cur = document.activeElement?.dataset?.entity;
  if (cur) {
    const reg = regions(store.scene, v.id, { items: v.items(), axes: axesOf(v.id) }).find(r => r.items.includes(cur));
    if (reg) kb[v.id] = { ...kb[v.id], region: reg.region, index: reg.items.indexOf(cur) };
  }
  const k = ev.key === 'Tab' && ev.shiftKey ? 'Shift+Tab' : ev.key;
  const r = a11yKey(store.scene, v.id, kb[v.id], k, { items: v.items(), axes: axesOf(v.id) });
  ev.preventDefault();
  kb[v.id] = r.state;
  apply(r.intents);
  focusEntity(r.focus);
});

// the envelope's arrows go every way (tabs in a row, panel items in a column)
const axesOf = out => Object.fromEntries(Object.values(store.scene.entities).filter(e => e.output === out && e.kind === 'envelope').map(e => [e.id, 'both']));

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
  // opened from the keyboard (a click with no pointer), a surface takes the
  // focus on its first item (the menu-button pattern); from the mouse it does not
  const before = new Set(Object.keys(store.scene.entities));
  onClick(n);
  if (ev.detail === 0) {
    const opened = Object.values(store.scene.entities).find(e => !before.has(e.id) && (e.kind === 'sheet' || e.kind === 'envelope' || e.kind === 'panel'));
    if (opened) {
      const v = viewOf(opened.output), first = v.items()[opened.id]?.[0];
      if (first) { kb[v.id] = { ...kb[v.id], region: 'surface', index: 0 }; focusEntity(first); }
    }
  }
});
function onClick(n) {
  const e = store.scene.entities[n.dataset.entity];
  if (e?.kind === 'card') { openSheet(e.id); return; }
  if (e?.kind === 'stash') { openSheet(e.id); return; }
  // a Bar module opens the envelope on its tab (or switches it, or closes it)
  if (e?.kind === 'module') {
    const v = viewOf(e.output), env = store.scene.entities[`env.${e.output}`];
    if (!env) apply([v.openEnvelope(e.module)]);
    else if (env.tab !== e.module) apply([{ type: 'entity.set', id: env.id, patch: { tab: e.module, size: null } }]);
    else apply([{ type: 'entity.remove', id: env.id }]);
    return;
  }
  const envId = n.closest('.envelope')?.dataset.entity;
  if (envId) { envelopeAct(envId, n); return; }
  if (n.closest('.panel')) { panelAct(n); return; }
  if (n.getAttribute('role') === 'menuitem') {
    const sheet = n.closest('.sheet')?.dataset.entity, back = store.scene.entities[sheet]?.attachedTo;
    const action = n.dataset.action;
    apply([{ type: 'entity.remove', id: sheet }]);
    act(back, action);
    if (back) focusEntity(back);
  }
}

// the envelope: a tab switches the content (a remeasure: topology); a panel
// control acts on the wm or repaints a module's state (paint)
function envelopeAct(envId, n) {
  const env = store.scene.entities[envId], v = viewOf(env.output);
  if (n.dataset.tab) { if (n.dataset.tab !== env.tab) apply([{ type: 'entity.set', id: envId, patch: { tab: n.dataset.tab, size: null } }]); focusEntity(`${envId}.tab.${n.dataset.tab}`); return; }
  const [group, what] = (n.dataset.action || '').split('.');
  if (group === 'ws') {
    const out = store.scene.outputs[env.output];
    apply([{ type: 'output.set', id: env.output, patch: { ws: { ...out.ws, previous: out.ws.active, active: +what } } }]);
  } else if (group === 'status') {
    const id = `mod.${env.output}.status`, st = { ...store.scene.entities[id].state };
    if (what === 'wifi') st.wifi = st.wifi ? null : 'gnu6-lab';
    if (what === 'bt') st.bt = !st.bt;
    if (what === 'voldown') st.volume = Math.max(0, st.volume - 5);
    if (what === 'volup') st.volume = Math.min(100, st.volume + 5);
    store.dispatch({ type: 'entity.set', id, patch: { state: st } });
  } else return;
  v.renderEnvelope(store.scene.entities[envId]);
  focusEntity(n.dataset.entity);
}

// ---- the Réglages: a panel out of the Deck (DECK-PANEL-01) ----
// It opens from the Réglages card (its "Ouvrir"), above that card; Escape and
// the close button give the focus back to the card. One per output.
let lastPage = 'bar';
function openSettings(cardId) {
  const card = store.scene.entities[cardId], id = `panel.${card.output}.settings`;
  if (store.scene.entities[id]) return id;
  apply([{ type: 'entity.add', entity: { id, kind: 'panel', output: card.output, attachedTo: `deck.${card.output}`, anchor: cardId, returnTo: cardId, page: lastPage, openedAt: store.revision, label: 'Réglages' } }]);
  return id;
}
function panelAct(n) {
  const pid = n.closest('.panel')?.dataset.entity, p = store.scene.entities[pid];
  if (!p || n.getAttribute('aria-disabled') === 'true' || n.disabled) return;
  if (n.dataset.close !== undefined) { apply([{ type: 'entity.remove', id: pid }]); focusEntity(p.returnTo); return; }
  // a page is paint: the panel was measured over every page at open
  if (n.dataset.page) { lastPage = n.dataset.page; if (p.page !== n.dataset.page) store.dispatch({ type: 'entity.set', id: pid, patch: { page: n.dataset.page } }); focusEntity(n.dataset.entity); return; }
  const val = n.dataset.value ?? (n.getAttribute('role') === 'switch' ? n.getAttribute('aria-checked') !== 'true' : n.value);
  setting(p, n.dataset, val);
}
// one control, one change: a lab pref, an output's field, a module's state
// (paint), the wm's layout, or the shape's own radii
function setting(p, ds, val, repaint = true) {
  if (ds.pref) { const cur = prefs[ds.pref]; setPref(ds.pref, typeof cur === 'number' ? +val : val); return; }
  if (ds.out) { const out = store.scene.outputs[p.output]; if (out[ds.out] !== val) apply([{ type: 'output.set', id: p.output, patch: { [ds.out]: val } }]); }
  else if (ds.state) {
    const [mod, k] = ds.state.split('.'), id = `mod.${p.output}.${mod}`, st = { ...store.scene.entities[id].state };
    st[k] = k === 'wifi' ? (val ? 'gnu6-lab' : null) : k === 'volume' ? +val : val;
    store.dispatch({ type: 'entity.set', id, patch: { state: st } });
    for (const e of Object.values(store.scene.entities)) if (e.kind === 'envelope') viewOf(e.output)?.renderEnvelope(e);
  } else if (ds.wm) wm.cfg[ds.wm.split('.')[1]] = val;
  else if (ds.shape) SHAPE[ds.shape] = +val;
  if (repaint) repaintPanels();
}
// a range acts as it moves: its value is shown, its change applied
document.getElementById('holder').addEventListener('input', ev => {
  const n = ev.target;
  if (n.type !== 'range' || !n.closest('.panel')) return;
  const unit = n.dataset.unit || '';
  n.nextElementSibling.textContent = n.value + unit;
  n.setAttribute('aria-valuetext', n.value + unit);
  const p = store.scene.entities[n.closest('.panel').dataset.entity];
  if (n.dataset.pref) prefs[n.dataset.pref] = +n.value;
  else if (n.dataset.shape) SHAPE[n.dataset.shape] = +n.value;
  else if (n.dataset.state) setting(p, n.dataset, n.value, false);
});

// ---- actions: the wm changes, the stash entity repaints, a contract flies ----
const faceOfCard = (v, id) => { const n = v.nodes.get(id); return [`<div class="card fc" style="--app:${n.style.getPropertyValue('--app')}">${n.innerHTML}</div>`, n.offsetWidth, n.offsetHeight]; };
const faceOfWindow = (wid, r) => [`<div class="win fw" style="--app:${getComputedStyle(document.documentElement).getPropertyValue('--primary')}"><div class="tb"><span class="dot"></span><span class="tt">${appName(wm.windows[wid].app)}</span></div></div>`, Math.max(1, r.w), Math.max(1, r.h)];
function syncStash() {
  const list = stashList(wm), e = store.scene.entities['stash.main'];
  if (!e) return;
  const top = list.length ? wm.windows[list.at(-1)].app : null;
  store.dispatch({ type: 'entity.set', id: 'stash.main', patch: { state: { count: list.length, top } } });
}
function act(hostId, action) {
  const host = store.scene.entities[hostId];
  if (!host) return;
  const v = viewOf(host.output), out = store.scene.outputs[host.output], ws = out.ws.active;
  if (host.kind === 'card') {
    const mine = Object.values(wm.windows).filter(w => w.app === host.app && w.ws === ws);
    if (action === 'pin') { store.dispatch({ type: 'entity.set', id: host.id, patch: { state: { ...(host.state || {}), pinned: !host.state?.pinned } } }); return; }
    if (action === 'stash') {
      const w = mine.find(x => x.id === wm.focus) || mine[0];
      if (!w) return;
      const from = v.winRect(w.id);
      stashWindow(wm, w.id);
      syncStash();
      if (from) v.flights.play(w.id, 'desktop.window', 'deck.stash.card', {
        source: from, target: () => v.cardRect('stash.main'), faces: [faceOfWindow(w.id, from), faceOfCard(v, 'stash.main')],
        entity: w.id, output: v.id,
      });
      return;
    }
    // the Réglages card opens its panel (the shell's Settings surface), not a window
    if (action === 'open' && host.app === 'settings') { openSettings(host.id); return; }
    // open: the app's window here, or a new one; new: always a new one
    let id = action === 'open' && mine[0]?.id;
    if (!id) id = openWindow(wm, host.app, { ws });
    focusWindow(wm, id);
    const from = v.cardRect(host.id);
    v.flights.play(id, 'deck.hand.card', 'desktop.window', {
      source: from, target: () => v.winRect(id), faces: [faceOfCard(v, host.id), faceOfWindow(id, v.winRect(id) || { w: 800, h: 500 })],
      hide: on => on ? v.hidden.add(id) : v.hidden.delete(id), entity: id, output: v.id,
    });
    return;
  }
  if (host.kind === 'stash' && action.startsWith('draw.')) {
    const id = action.slice(5), from = v.cardRect(host.id);
    drawWindow(wm, id, ws);
    syncStash();
    v.flights.play(id, 'deck.stash.card', 'desktop.window', {
      source: from, target: () => v.winRect(id), faces: [faceOfCard(v, host.id), faceOfWindow(id, v.winRect(id) || { w: 800, h: 500 })],
      hide: on => on ? v.hidden.add(id) : v.hidden.delete(id), entity: id, output: v.id,
    });
  }
}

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
  openSheet, act, prefs, setPref, openSettings, shape: SHAPE,
  barShow: id => viewOf(id).barShow,
  flights: () => views.flatMap(v => [...v.flights.live.values()].map(F => ({ output: v.id, key: F.key, ...F.flight.last }))),
};

// build every view before the first measure: the clock's size must be known
// at load, not discovered a second later
applyPrefs();
fit();
clock(); setInterval(clock, 1000);
requestAnimationFrame(loop);
