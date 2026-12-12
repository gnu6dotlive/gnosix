// The port campaign (2026-12-11): the v2 content v3 lacked, its pure parts.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { deckOptions, cardDims, deckTargets, deckGeometry, moduleForm, tokenSize, TOKEN_MIN } from '../src/render/deck-layout.js';
import { regions } from '../src/a11y/a11y.js';
import { cleanMotion, cleanPrefs, POLICIES } from '../src/lab/presets.js';
import { createRegistry, defaultContracts, resolveContract } from '../src/motion/motion.js';
import { windowFace } from '../src/render/wincontent.js';
import { step, press, DRAG } from '../src/gesture/drag.js';

test('on a side edge the cards stay upright: their height runs along the side', () => {
  const [w, h] = cardDims('playing', 48), H = deckOptions({ cardForm: 'playing', cardSize: 48 }), V = deckOptions({ cardForm: 'playing', cardSize: 48 }, true);
  assert.deepEqual([H.ta, H.na], [w, h]);
  assert.deepEqual([V.ta, V.na], [h, w]);
});

test('the wave reaches as far as the setting says', () => {
  assert.equal(deckOptions({ reach: 4 }).reach, 4);
  assert.equal(deckOptions({}).reach, 2.5);
});

test('a contract tuned in Mouvements lies over the declared one; a broken tuning is refused whole', () => {
  const reg = defaultContracts(createRegistry());
  const key = 'desktop.window->deck.stash.card';
  assert.equal(resolveContract(reg, 'desktop.window', 'deck.stash.card', { [key]: { dur: 600 } }).dur, 600);
  assert.equal(resolveContract(reg, 'desktop.window', 'deck.stash.card', { [key]: { turn: 'spin' } }).turn, 'fold');
});

test('a stored tuning keeps only durations, paths and turns the motion system knows', () => {
  const m = cleanMotion({ 'desktop.window->deck.stash.card': { dur: 600, path: 'arc', turn: 'flipY', ease: 'x' }, 'bad key': { dur: 300 }, 'a->b': { dur: 5 } });
  assert.deepEqual(m, { 'desktop.window->deck.stash.card': { dur: 600, path: 'arc', turn: 'flipY' } });
  assert.deepEqual(cleanPrefs({ motion: { 'held.card->bar.ws': { dur: 400 } } }, { motion: {} }), { motion: { 'held.card->bar.ws': { dur: 400 } } });
});

test('a surface policy is one of four, and a stored stranger is dropped', () => {
  assert.deepEqual(POLICIES, ['outside', 'leave', 'idle', 'persist']);
  assert.deepEqual(cleanPrefs({ polPanel: 'leave', polSheet: 'never' }, { polPanel: 'outside', polSheet: 'outside' }), { polPanel: 'leave' });
});

test('the gesture follows its settings: a longer hold, a wider slop', () => {
  const o = { ...DRAG, holdMs: 400, slop: 12 };
  let g = press({ pile: 'deck', group: 'hand', index: 0 }, 0, 0, 0);
  assert.equal(step(g, { type: 'tick', t: 200 }, o).phase, 'pressed');
  assert.equal(step(g, { type: 'tick', t: 200 }).phase, 'grabbed');
  assert.equal(step(g, { type: 'move', x: 10, y: 0, t: 10 }, o).phase, 'pressed');
});

test('every application has a face, and an unknown one a page', () => {
  for (const app of ['terminal', 'code', 'files', 'music', 'chat', 'mail', 'calc', 'photos', 'notes', 'browser', 'settings', 'whatever']) assert.ok(windowFace(app).length > 40, app);
  assert.match(windowFace('terminal'), /cargo xtask ci/);
});

test('the modules\' form (Q-33): tokens by default, « selon la place » turns to the menu once the Deck is crowded', () => {
  const o = deckOptions({});
  assert.equal(moduleForm({}), 'tokens');
  assert.equal(moduleForm({ moduleForm: 'cards' }, 99, 10, o), 'cards');
  assert.equal(moduleForm({ moduleForm: 'context' }, 4, 1000, o), 'tokens');
  assert.equal(moduleForm({ moduleForm: 'context' }, 12, 1000, o), 'menu');
  assert.equal(moduleForm({ moduleForm: 'context', ctxShare: 0.9 }, 12, 1000, o), 'tokens');
});

test('a token is round, v2 0.66 of the card\'s smaller side, never under the minimum target', () => {
  const o = deckOptions({ cardSize: 64 });
  assert.equal(tokenSize({}, o), Math.round(64 * 0.66));
  assert.equal(tokenSize({ tokScale: 0.4 }, deckOptions({ cardSize: 36 })), TOKEN_MIN);
  const sizes = [null, [42, 42, true], null], O = { ...o, sizes };
  const t = deckTargets(3, 600, null, O), g = deckGeometry(t, 600, O);
  assert.equal(g[1].a * 2, 42); assert.equal(g[1].b * 2, 42); assert.equal(g[1].r, 21);
  assert.equal(g[0].a * 2, o.ta);
  // the row stays centred with the token's own width
  const total = 2 * o.ta + 42 + 2 * o.gap;
  assert.ok(Math.abs(g[0].u - g[0].a - (600 - total) / 2) < 1e-9);
});

test('a module the menu token stands for leaves the keyboard\'s path', () => {
  const scene = { outputs: { main: { id: 'main' } }, entities: {
    'deck.main': { id: 'deck.main', kind: 'deck', output: 'main' },
    a: { id: 'a', kind: 'card', output: 'main', within: 'deck.main', order: 1 },
    m: { id: 'm', kind: 'deckmodule', output: 'main', within: 'deck.main', order: 90, inMenu: true },
    'modmenu.main': { id: 'modmenu.main', kind: 'modmenu', output: 'main', within: 'deck.main', order: 89.5 },
  } };
  const r = regions(scene, 'main');
  assert.deepEqual(r.find(x => x.region === 'deck').items, ['a', 'modmenu.main']);
});
