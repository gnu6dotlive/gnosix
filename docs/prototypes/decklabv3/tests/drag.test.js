import test from 'node:test';
import assert from 'node:assert/strict';
import { press, step, slotAt, DRAG } from '../src/gesture/drag.js';

const deckSrc = { pile: 'deck', group: 'hand', index: 3 };
const stashSrc = { pile: 'deck', group: 'stash', index: 0 };

test('a quick press is a click', () => {
  let g = press(deckSrc, 100, 100, 0);
  g = step(g, { type: 'move', x: 102, y: 101, t: 50 });
  g = step(g, { type: 'release', x: 102, y: 101, t: 90 });
  assert.equal(g.result.kind, 'click');
});

test('holding lifts the card; an early move in the Deck reorders; a breakout grabs', () => {
  let g = press(deckSrc, 100, 100, 0);
  g = step(g, { type: 'tick', t: DRAG.holdMs + 20 });
  assert.equal(g.phase, 'grabbed');
  g = press(deckSrc, 100, 100, 0);
  g = step(g, { type: 'move', x: 130, y: 100, t: 60, outside: 0 });
  assert.equal(g.phase, 'reorder');
  g = step(g, { type: 'move', x: 130, y: 20, t: 120, outside: 80 });
  assert.equal(g.phase, 'grabbed');
});

test('the stash card follows the same gesture', () => {
  let g = press(stashSrc, 0, 0, 0);
  g = step(g, { type: 'move', x: 20, y: 0, t: 30, outside: 0 });
  assert.equal(g.phase, 'reorder');
  g = step(g, { type: 'release', x: 20, y: 0, t: 90 });
  assert.equal(g.result.kind, 'reorder');
});

test('a release after a grab is a drop; cancel always returns', () => {
  let g = step(press(deckSrc, 0, 0, 0), { type: 'tick', t: 300 });
  g = step(g, { type: 'move', x: 40, y: 40, t: 320 });
  g = step(g, { type: 'release', x: 40, y: 40, t: 400 });
  assert.equal(g.result.kind, 'drop');
  g = step(press(deckSrc, 0, 0, 0), { type: 'cancel', t: 50 });
  assert.equal(g.result.kind, 'cancel');
});

test('the insertion index counts the cards left of the pointer, never the carried one', () => {
  const cards = [{ id: 'a', u: 20 }, { id: 'b', u: 60 }, { id: 'c', u: 100 }];
  assert.equal(slotAt(cards, 10), 0);
  assert.equal(slotAt(cards, 40), 1);
  assert.equal(slotAt(cards, 200), 3);
  assert.equal(slotAt(cards, 200, 'b'), 2);
});
