// The port campaign (2026-12-11): the v2 content v3 lacked, its pure parts.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { deckOptions, cardDims } from '../src/render/deck-layout.js';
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
