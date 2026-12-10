import test from 'node:test';
import assert from 'node:assert/strict';
import { press, step, showsToken, resolveDrop, CARD_PREFS } from '../src/cards.js';

const deckSrc = { pile: 'deck', group: 'hand', index: 3 };
const stashSrc = { pile: 'deck', group: 'stash', index: 0 };
const app = (o = {}) => ({ kind: 'app', id: 'firefox', armed: true, ...o });
const folded = { kind: 'folded', id: 'firefox', win: 'w7' };

test('a quick press is a click', () => {
  let g = press(deckSrc, 100, 100, 0);
  g = step(g, { type: 'move', x: 102, y: 101, t: 50 });
  g = step(g, { type: 'release', x: 102, y: 101, t: 90 });
  assert.equal(g.result.kind, 'click');
});

test('holding lifts the card; moving early in the Deck reorders; breakout grabs', () => {
  let g = press(deckSrc, 100, 100, 0);
  g = step(g, { type: 'tick', t: 200 });
  assert.equal(g.phase, 'grabbed');
  g = press(deckSrc, 100, 100, 0);
  g = step(g, { type: 'move', x: 130, y: 100, t: 60, outside: 0 });
  assert.equal(g.phase, 'reorder');
  g = step(g, { type: 'move', x: 130, y: 20, t: 120, outside: 80 });
  assert.equal(g.phase, 'grabbed');
});

test('from the AppStack an early move grabs at once', () => {
  let g = press({ pile: 'appstack', index: 0 }, 0, 0, 0);
  g = step(g, { type: 'move', x: 20, y: 0, t: 30 });
  assert.equal(g.phase, 'grabbed');
});

test('the ghost token only shows away from the piles', () => {
  let g = step(press(deckSrc, 0, 0, 0), { type: 'tick', t: 300 });
  for (const [kind, want] of [['deck', false], ['appstack', false], ['desktop', true], ['workspace', true], ['discard', true]]) {
    g = step(g, { type: 'move', x: 10, y: 10, t: g.t + 16, target: { kind } });
    assert.equal(showsToken(g), want, kind);
  }
  const fromStack = step(press({ pile: 'appstack', index: 0 }, 0, 0, 0), { type: 'move', x: 50, y: 0, t: 20, target: { kind: 'desktop' } });
  assert.equal(showsToken(fromStack), false);
});

test('discard needs a dwell', () => {
  let g = step(press(deckSrc, 0, 0, 0), { type: 'tick', t: 300 });
  g = step(g, { type: 'move', x: 1, y: 1, t: 400, target: { kind: 'discard' } });
  assert.equal(g.armed, false);
  g = step(g, { type: 'move', x: 1, y: 1, t: 400 + CARD_PREFS.discardDwellMs + 10, target: { kind: 'discard' } });
  assert.equal(g.armed, true);
  g = step(g, { type: 'move', x: 1, y: 1, t: 1300, target: { kind: 'desktop' } });
  assert.equal(g.armed, false);
});

test('drop resolution: the hand arms, disarms, launches', () => {
  const desk = { kind: 'desktop', ws: 1, hint: {} };
  assert.deepEqual(resolveDrop(app(), deckSrc, { kind: 'deck', group: 'hand', index: 0 }), { action: 'reorder', group: 'hand', to: 0 });
  assert.equal(resolveDrop(app(), deckSrc, { kind: 'deck', group: 'stash', index: 0 }).action, 'return', 'a card never goes into the stash');
  assert.equal(resolveDrop(app({ armed: false }), { pile: 'appstack' }, { kind: 'deck', group: 'hand', index: 2 }).action, 'arm');
  assert.equal(resolveDrop(app(), deckSrc, { kind: 'appstack' }).action, 'disarm');
  assert.deepEqual([resolveDrop(app(), deckSrc, desk).action, resolveDrop(app(), deckSrc, desk).token], ['launch', 'card']);
  assert.equal(resolveDrop(app({ armed: false }), { pile: 'appstack' }, desk).token, 'vanish');
  assert.equal(resolveDrop({ kind: 'joker', id: 'm1', armed: true }, deckSrc, desk).action, 'run-macro');
  assert.equal(resolveDrop(app(), deckSrc, { kind: 'discard' }, {}, CARD_PREFS, false).action, 'return');
  assert.equal(resolveDrop(app(), deckSrc, { kind: 'discard' }, {}, CARD_PREFS, true).action, 'disarm', 'the Deck never closes apps');
  assert.equal(resolveDrop({ kind: 'module', id: 'settings' }, { pile: 'deck', group: 'modules' }, desk).action, 'return');
  assert.equal(resolveDrop(app(), deckSrc, null).action, 'return');
});

test('drop resolution: the stash draws, reorders, closes an instance', () => {
  assert.deepEqual(resolveDrop(folded, stashSrc, { kind: 'desktop', ws: 2, hint: { dwindle: null } }), { action: 'draw', id: 'w7', ws: 2, hint: { dwindle: null }, silent: false });
  assert.equal(resolveDrop(folded, stashSrc, { kind: 'workspace', ws: 4 }).silent, true);
  assert.deepEqual(resolveDrop(folded, stashSrc, { kind: 'deck', group: 'stash', index: 1 }), { action: 'reorder', group: 'stash', to: 1 });
  assert.equal(resolveDrop(folded, stashSrc, { kind: 'deck', group: 'hand', index: 1 }).action, 'return');
  assert.equal(resolveDrop(folded, stashSrc, { kind: 'discard' }, {}, CARD_PREFS, true).action, 'close-instance');
  assert.equal(resolveDrop(folded, stashSrc, { kind: 'appstack' }).action, 'return');
});

test('only an armed card of the hand leaves a ghost token', () => {
  const g = step(press(stashSrc, 0, 0, 0), { type: 'tick', t: 300 });
  assert.equal(showsToken(step(g, { type: 'move', x: 9, y: 9, t: 320, target: { kind: 'desktop' } })), false);
});
