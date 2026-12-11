import test from 'node:test';
import assert from 'node:assert/strict';
import { deckTargets, deckGeometry, cardAt, DECK, cardDims, deckOptions } from '../src/render/deck-layout.js';
import { approach } from '../src/render/ease.js';

test('without a pointer the row is centred, symmetric and straight (Q-20: a row by default)', () => {
  const g = deckGeometry(deckTargets(5, 1000, null), 1000);
  assert.ok(Math.abs(g[2].u - 500) < 1e-9);
  assert.ok(Math.abs((g[0].u - 500) + (g[4].u - 500)) < 1e-9);
  assert.ok(g.every(c => c.th === 0 && c.v === g[0].v), 'no tilt, no lift');
});

test('8v V1: the fan tilts and lifts the hand only, symmetric over the hand', () => {
  const O = deckOptions({ composition: 'fan' }), hand = [true, true, true, true, true, false, false];
  const g = deckGeometry(deckTargets(7, 1200, null, O, null, hand), 1200, O);
  assert.ok(Math.abs(g[0].th + g[4].th) < 1e-12 && g[2].th === 0 && g[0].th !== 0);
  assert.ok(g[2].v > g[0].v, 'the hand\'s centre is lifted');
  assert.ok(g[5].th === 0 && g[6].th === 0 && g[5].v === deckGeometry(deckTargets(7, 1200, null, deckOptions({}), null, hand), 1200, deckOptions({}))[5].v, 'modules and cache stay straight');
});

test('8v V2: the forms\' dimensions (the v2\'s cardDims) and the options from the settings', () => {
  assert.deepEqual(cardDims('tile', 48), [48, 48]);
  assert.deepEqual(cardDims('playing', 48), [48, 67]);
  assert.deepEqual(cardDims('tarot', 44), [44, 77]);
  assert.deepEqual(cardDims(), [DECK.ta, DECK.na], 'the default is the v3\'s 48×67');
  const o = deckOptions({ cardForm: 'tarot', cardSize: 44, magnify: 1.35 });
  assert.deepEqual([o.ta, o.na, o.magnify, o.fan], [44, 77, 1.35, false]);
  assert.equal(deckOptions({ cardForm: 'tile' }).radius, 12);
  const g = deckGeometry(deckTargets(3, 600, null, o), 600, o);
  assert.ok(g.every(c => c.a === 22 && c.b === 38.5));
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

test('between the Deck\'s groups (8l): a named space the matter bridges, or a shallow groove; never a line', async () => {
  const { groupGaps, GROUP_SPACE } = await import('../src/render/deck-layout.js');
  const { sideProfile, cardsContributor, regularityErrors } = await import('../src/topology/profile.js');
  const shape = { fillet: 24, margin: 6, round: 8 };
  const kinds = ['card', 'card', 'card', 'deckmodule', 'deckmodule', 'stash'];
  const space = groupGaps(kinds, 'space', shape), groove = groupGaps(kinds, 'groove', shape);
  assert.deepEqual(space, [DECK.gap, DECK.gap, DECK.gap + GROUP_SPACE, DECK.gap, DECK.gap + GROUP_SPACE]);
  assert.ok(groove[2] > space[2] && groove[0] === DECK.gap, 'only the breaks between groups widen');
  const depthAt = (gaps, i = 2) => {
    const g = deckGeometry(deckTargets(kinds.length, 1200, null, DECK, gaps), 1200, DECK, gaps);
    const prof = sideProfile([cardsContributor(g, shape.margin)], { fillet: shape.fillet, round: shape.round, len: 1200 });
    const mid = (g[i].u + g[i].a + g[i + 1].u - g[i + 1].a) / 2, top = Math.min(prof.H(g[i].u + g[i].a - 2), prof.H(g[i + 1].u - g[i + 1].a + 2));
    assert.deepEqual(regularityErrors(prof.v, shape), [], 'the contour stays regular');
    return top - prof.H(mid);
  };
  const ordinary = depthAt(space, 0);
  assert.ok(depthAt(space) < 3, `a space is bridged like the gap between two cards (${depthAt(space)} vs ${ordinary})`);
  const d = depthAt(groove);
  assert.ok(d > 7 && d < 16, `a groove is a shallow valley (depth ${d} vs ${ordinary})`);
});
