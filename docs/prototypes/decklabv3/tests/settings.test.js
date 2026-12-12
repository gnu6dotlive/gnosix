import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SET_CATS, LAB_PAGES, PAGES, WAITS, pageHTML, settingsHTML } from '../src/render/settings.js';
import { createWM } from '../src/wm/wm.js';
import { defaultContracts } from '../src/motion/motion.js';
import { createStore } from '../src/tx/tx.js';
import { defaultRegistry, writeBlock } from '../src/controls/controls.js';

const ctx = () => {
  const store = createStore();
  store.dispatch({ type: 'output.add', output: { id: 'main', desc: 'Moniteur', rect: { x: 0, y: 0, w: 1920, h: 1080 } } });
  store.dispatch({ type: 'entity.add', entity: { id: 'bar.main', kind: 'bar', output: 'main' } });
  store.dispatch({ type: 'entity.add', entity: { id: 'mod.main.status', kind: 'module', output: 'main', within: 'bar.main', module: 'status', state: { wifi: null, bt: true, volume: 40 } } });
  return { prefs: { barReveal: 'always', barRevealReserves: false, barHideMs: 450, barPanelOpen: 'click', barPanelDwellMs: 180, borderA: '#ff6a00', borderB: '#ff8e40', borderAngle: 45, borderInactive: '#30373e', shapeFillet: 24, shapeRound: 8, shapeMargin: 6, shapeHole: 18, deckPad: 10 },
    scene: store.scene, wm: createWM(), output: 'main', motion: defaultContracts(), shape: { fillet: 24, round: 8, margin: 6, holeRadius: 18 }, pid: 'panel.main.settings',
    controls: (() => { const reg = defaultRegistry(); return { reg, conf: writeBlock(reg, '', []), config: [], lab: new Set(), hand: new Set() }; })() };
};

test('the shell’s structure: 5 categories, its 20 pages plus the lab’s, each page once', () => {
  assert.equal(SET_CATS.length, 5);
  assert.equal(PAGES.length, 20 + LAB_PAGES.length);
  assert.deepEqual(LAB_PAGES, ['windows', 'motion', 'controls', 'lab']);
  assert.equal(new Set(PAGES).size, PAGES.length);
  for (const p of LAB_PAGES) assert.ok(PAGES.includes(p), p);
});

test('every page has a title and either controls or what it waits for', () => {
  for (const p of PAGES) {
    const h = pageHTML(p, ctx());
    assert.match(h, /class="ptitle" id="panel\.main\.settings\.title"/, p);
    assert.ok(/data-(pref|out|state|wm|shape|ctl)=/.test(h) || /Attend :/.test(h) || /contracts|about/.test(h), `${p}: empty page`);
  }
});

test('every control is named by its row, and ids are unique on a page', () => {
  for (const p of PAGES) {
    const h = pageHTML(p, ctx());
    const ids = [...h.matchAll(/ id="([^"]+)"/g)].map(m => m[1]);
    assert.equal(new Set(ids).size, ids.length, `${p}: duplicate id`);
    for (const m of h.matchAll(/aria-labelledby="([^"]+)"/g)) assert.ok(ids.includes(m[1]), `${p}: ${m[1]} names nothing`);
    for (const m of h.matchAll(/<(button|input)[^>]*(role="switch"|type="range")[^>]*>/g)) assert.match(m[0], /aria-labelledby=/, `${p}: unnamed control`);
  }
});

test('a row that does not apply stays in place, disabled (the page keeps its size)', () => {
  const c = ctx();
  const always = pageHTML('bar', c), hover = pageHTML('bar', { ...c, prefs: { ...c.prefs, barReveal: 'hover', barPanelOpen: 'hover' } });
  const rows = h => (h.match(/class="srow"/g) || []).length;
  assert.equal(rows(always), rows(hover));
  assert.match(always, /data-pref="barRevealReserves" aria-disabled="true"/);
  assert.doesNotMatch(hover, /aria-disabled/);
});

test('the nav marks one current page, and every entity id is the panel’s', () => {
  const h = settingsHTML('panel.main.settings', 'audio', ctx());
  assert.equal((h.match(/aria-current="page"/g) || []).length, 1);
  for (const m of h.matchAll(/data-entity="([^"]+)"/g)) assert.ok(m[1].startsWith('panel.main.settings.'), m[1]);
});

test('only the lab’s pages (Fenêtres, Mouvements, Contrôles, Labo) use the Instrument voice', () => {
  for (const page of PAGES) {
    const h = settingsHTML('panel.main.settings', page, ctx());
    assert.match(h, new RegExp(`data-page="${page}" data-voice="${LAB_PAGES.includes(page) ? 'instrument' : 'matter'}"`), page);
  }
});

test('8t T4: every « Attend : » entry is shown by its page, and every page under construction has one (DL-009)', () => {
  const shown = PAGES.filter(p => /Attend :/.test(pageHTML(p, ctx())));
  assert.deepEqual(Object.keys(WAITS).sort(), shown.sort());
  for (const [p, w] of Object.entries(WAITS)) assert.ok(w.length > 12 && w.endsWith('.'), `${p}: ${w}`);
});
