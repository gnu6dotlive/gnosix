import test from 'node:test';
import assert from 'node:assert/strict';
import { deckProfile } from '../src/topology/material.js';
import * as PR from '../src/topology/profile.js';
import { negotiate } from '../src/topology/negotiate.js';

// The v2 defaults: margin 6, smooth 8, shoulder (fillet) 24, pad 10, card 48 wide.
const M = 6, FILLET = 24, ROUND = 8;
// A row of playing cards with the hover wave on the second card: the first card
// stays a tier lower (the stepped contour of review v3 · 02).
function row({ hovered = 1, n = 7 } = {}) {
  const cards = [];
  for (let i = 0; i < n; i++) {
    const d = Math.abs(i - hovered), s = d === 0 ? 1.5 : d === 1 ? 1.22 : 1;
    const a = 24 * s, b = 34 * s, rot = (i - (n - 1) / 2) * 2.5 * Math.PI / 180;
    cards.push({ u: 200 + i * 58, v: 10 + b + (d === 0 ? 14 : d === 1 ? 6 : 0), a, b, r: 5 * s, th: -rot });
  }
  return cards;
}

test('the v2 Deck profile has the stepped contour: a sharp concave corner the check finds', () => {
  const p2 = deckProfile(row(), { m: M, k: 8, fillet: FILLET });
  const sampled = PR.sample(p2.H, p2.lo, p2.hi);
  const errs = PR.regularityErrors(sampled, { fillet: FILLET, round: ROUND });
  const notch = errs.find(e => e.startsWith('notch'));
  assert.ok(notch, 'v2 fails: ' + errs.join('; '));
  // the worst one is a real step (several pixels), beside the hovered card
  const [, u, px] = notch.match(/u=([\d.]+) \(([\d.]+) px\)/).map(Number);
  assert.ok(px > 4, notch);
  const cards = row();
  assert.ok(u > cards[0].u && u < cards[3].u, 'between the first and the fourth card: ' + notch);
});

test('the one shape is regular, keeps the margin over every card, and has its feet', () => {
  for (const hovered of [0, 1, 3, 6]) {
    const cards = row({ hovered });
    const side = PR.sideProfile([PR.cardsContributor(cards, M)], { fillet: FILLET, round: ROUND, len: 1900 });
    assert.deepEqual(PR.regularityErrors(side.v, { fillet: FILLET, round: ROUND }), [], 'regular, hover ' + hovered);
    assert.deepEqual(PR.marginErrors(side.v, cards, M), [], 'margin, hover ' + hovered);
    // concave feet: the contour leaves the frame gradually, not with a wall
    const lo = Math.min(...cards.map(c => c.u - c.a)) - M;
    assert.ok(side.H(lo - FILLET / 2) > 0 && side.H(lo - FILLET / 2) < side.H(lo + 4), 'a fillet at the foot');
  }
});

test('a tier narrower than a fillet is filled, never left as a notch', () => {
  // two tall cards with a short one between them
  const cards = [
    { u: 100, v: 60, a: 24, b: 50, r: 5, th: 0 },
    { u: 150, v: 30, a: 20, b: 20, r: 5, th: 0 },
    { u: 200, v: 60, a: 24, b: 50, r: 5, th: 0 },
  ];
  const side = PR.sideProfile([PR.cardsContributor(cards, M)], { fillet: FILLET, round: ROUND });
  const raw = side.raw, reg = side.v;
  assert.ok(PR.valueAt(reg, 150) - PR.valueAt(raw, 150) > 20, 'the notch is filled');
  assert.deepEqual(PR.regularityErrors(reg, { fillet: FILLET, round: ROUND }), []);
});

test('an extrusion and the cards make one shape that contains the extrusion content', () => {
  const cards = row();
  const sheet = { a: 180, b: 420, top: 260 };
  const side = PR.sideProfile([PR.cardsContributor(cards, M), PR.blockContributor({ ...sheet, rc: ROUND + 2 })], { fillet: FILLET, round: ROUND });
  assert.deepEqual(PR.regularityErrors(side.v, { fillet: FILLET, round: ROUND }), []);
  // the content box inside the sheet (inset by the round radius) is contained
  assert.deepEqual(PR.containErrors(side.v, { a: sheet.a + ROUND, b: sheet.b - ROUND, top: sheet.top - ROUND }), []);
  // and a box wider than the sheet is caught
  assert.equal(PR.containErrors(side.v, { a: sheet.a - 40, b: sheet.b, top: sheet.top - ROUND }).length, 1);
});

test('the one shape costs little per frame', () => {
  const cards = row({ n: 14 });
  const t0 = performance.now();
  for (let i = 0; i < 20; i++) PR.sideProfile([PR.cardsContributor(cards, M), PR.blockContributor({ a: 300, b: 600, top: 300, rc: ROUND })], { fillet: FILLET, round: ROUND, len: 1900 });
  const ms = (performance.now() - t0) / 20;
  assert.ok(ms < 8, `one side in ${ms.toFixed(2)} ms`);
});

test('negotiation: fit, then columns, then scroll, never clipped', () => {
  assert.deepEqual(negotiate({ w: 300, h: 200 }, { w: 800, h: 600 }), { w: 300, h: 200, mode: 'fit', columns: 1 });
  const c = negotiate({ w: 300, h: 1000 }, { w: 800, h: 600 });
  assert.equal(c.mode, 'columns'); assert.equal(c.columns, 2); assert.ok(c.h <= 600 && c.w <= 800);
  const s = negotiate({ w: 300, h: 3000 }, { w: 800, h: 600 });
  assert.equal(s.mode, 'scroll'); assert.ok(s.overflow.y);
  assert.equal(negotiate({ w: 300, h: 1000 }, { w: 800, h: 600 }, { mode: 'scroll' }).mode, 'scroll', 'scroll only, as a setting');
  assert.equal(negotiate({ w: 900, h: 100 }, { w: 800, h: 600 }).mode, 'scroll');
});

test('the regular side plugs into the hole of the material', async () => {
  const { holePoints } = await import('../src/topology/material.js');
  const side = PR.sideProfile([PR.cardsContributor(row(), M)], { fillet: FILLET, round: ROUND, len: 1880 });
  const R = { x0: 10, y0: 60, x1: 1910, y1: 1070 };
  const pts = holePoints(R, 18, { bottom: side });
  assert.ok(pts.length > 100);
  assert.ok(pts.every(([x, y]) => x >= R.x0 - 1e-6 && x <= R.x1 + 1e-6 && y >= R.y0 - 1e-6 && y <= R.y1 + 1e-6), 'inside the frame');
});

test('nothing rises outside the contributors: the frame stays flat beyond the feet', () => {
  const cards = row();
  const side = PR.sideProfile([PR.cardsContributor(cards, M)], { fillet: FILLET, round: ROUND, len: 1900 });
  const lo = Math.min(...cards.map(c => c.u - c.a - c.b)) - M - FILLET;
  const hi = Math.max(...cards.map(c => c.u + c.a + c.b)) + M + FILLET;
  for (let u = side.lo; u < lo; u += 0.5) assert.equal(side.H(u), 0, 'flat at u=' + u);
  for (let u = hi; u <= side.hi; u += 0.5) assert.equal(side.H(u), 0, 'flat at u=' + u);
});

test('the margin check still catches a contour that cuts under a card', () => {
  const cards = row();
  const flat = PR.sample(() => 20, 0, 1000);
  assert.ok(PR.marginErrors(flat, cards, M).length === cards.length, 'every card is reported');
  // and a contour lowered by 3 px under the margin is caught too
  const side = PR.sideProfile([PR.cardsContributor(cards, M)], { fillet: FILLET, round: ROUND });
  const low = { ...side.v, v: side.v.v.map(x => Math.max(0, x - 3)) };
  assert.ok(PR.marginErrors(low, cards, M).length > 0);
});

test('blocks anywhere on the grid stay regular when rounder than the check by a step', () => {
  const cards = row();
  for (let k = 0; k < 24; k++) {
    const a = 150 + k * 13.37, sheet = { a, b: a + 211.3, top: 230 + k };
    const side = PR.sideProfile([PR.cardsContributor(cards, M), PR.blockContributor({ ...sheet, rc: ROUND + 2 })], { fillet: FILLET, round: ROUND });
    assert.deepEqual(PR.regularityErrors(side.v, { fillet: FILLET, round: ROUND }), [], 'at a=' + a.toFixed(2));
  }
});
