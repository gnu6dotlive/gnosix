import test from 'node:test';
import assert from 'node:assert/strict';
import { deckTargets, deckGeometry, cardAt, DECK } from '../src/render/deck-layout.js';
import { approach } from '../src/render/ease.js';

test('without a pointer the row is centred and symmetric', () => {
  const g = deckGeometry(deckTargets(5, 1000, null), 1000);
  assert.ok(Math.abs(g[2].u - 500) < 1e-9);
  assert.ok(Math.abs((g[0].u - 500) + (g[4].u - 500)) < 1e-9);
  assert.ok(Math.abs(g[0].th + g[4].th) < 1e-12 && g[2].th === 0);
  assert.ok(g[2].v > g[0].v, 'the centre is lifted');
});

test('the hovered card is the largest and its neighbours are pushed apart', () => {
  const rest = deckGeometry(deckTargets(7, 1000, null), 1000);
  const t = deckTargets(7, 1000, rest[3].u);
  assert.equal(t[3].s, DECK.magnify);
  assert.ok(t[2].s > 1 && t[2].s < t[3].s && t[6].s === 1);
  const g = deckGeometry(t, 1000);
  for (let i = 1; i < 7; i++) assert.ok(g[i].u - g[i].a >= g[i - 1].u + g[i - 1].a + DECK.gap - 1e-9, 'no overlap');
  assert.equal(cardAt(g, g[3].u, g[3].v), 3);
  assert.equal(cardAt(g, -50, 10), -1);
});

test('approach lands on the target in reduced motion and converges otherwise', () => {
  assert.equal(approach(0, 1, 16, 80, true), 1);
  let x = 0; for (let i = 0; i < 60; i++) x = approach(x, 1, 16, 80);
  assert.ok(Math.abs(1 - x) < 1e-4);
});
