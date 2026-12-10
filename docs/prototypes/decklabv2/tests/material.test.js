import test from 'node:test';
import assert from 'node:assert/strict';
import { deckProfile, cardDistance, inflatedTop, holePoints, sideFrame, toSide, screenRotation } from '../src/material.js';

// A Deck of seven 48 px cards, some magnified and fanned, on a row.
function deck(fan) {
  const cards = [];
  let u = 300;
  for (let i = 0; i < 7; i++) {
    const s = i === 3 ? 72 : i === 2 || i === 4 ? 60 : 48;
    const th = fan ? (i - 3) * 0.12 : 0;
    cards.push({ u: u + s / 2, v: 10 + s / 2 + (fan ? -Math.abs(i - 3) * 3 : 0) + 10, a: s / 2, b: s / 2 * (fan ? 1.4 : 1), r: s * 0.22, th });
    u += s + 8;
  }
  return cards;
}

for (const fan of [false, true]) for (const k of [0, 6, 16]) for (const m of [4, 10]) {
  test(`every contour point keeps the margin (fan=${fan} k=${k} m=${m})`, () => {
    const cards = deck(fan);
    const P = deckProfile(cards, { m, k, fillet: 24 });
    for (let u = P.lo; u <= P.hi; u += 0.25) {
      const v = P.H(u);
      for (const c of cards) {
        assert.ok(cardDistance(c, u, v) >= m - 0.05, `u=${u} v=${v} d=${cardDistance(c, u, v)}`);
      }
    }
  });
}

test('the envelope of a flat card is its top plus the margin', () => {
  const c = { u: 0, v: 30, a: 24, b: 24, r: 10, th: 0 };
  assert.equal(inflatedTop(c, 6, 0), 30 + 24 + 6);
});

test('the column never drops to the frame between cards', () => {
  const cards = deck(false);
  const P = deckProfile(cards, { m: 6, k: 0, fillet: 24 });
  for (let u = P.deckLo + 1; u < P.deckHi - 1; u += 0.5) assert.ok(P.H(u) > 20);
});

test('side frames round-trip and keep the Deck upright', () => {
  const R = { x0: 54, y0: 10, x1: 1910, y1: 1070 };
  for (const s of ['top', 'bottom', 'left', 'right']) {
    const F = sideFrame(R, s);
    const [x, y] = [F.o[0] + F.t[0] * 100 + F.n[0] * 20, F.o[1] + F.t[1] * 100 + F.n[1] * 20];
    assert.deepEqual(toSide(F, x, y).map(Math.round), [100, 20]);
    assert.ok(Number.isFinite(screenRotation(F, 0.2)));
  }
});

test('the hole is a closed clockwise polygon', () => {
  const R = { x0: 54, y0: 10, x1: 1910, y1: 1070 };
  const pts = holePoints(R, 25, { bottom: deckProfile(deck(false), { m: 6, fillet: 24 }) });
  let area = 0;
  for (let i = 0; i < pts.length; i++) {
    const [x0, y0] = pts[i], [x1, y1] = pts[(i + 1) % pts.length];
    area += x0 * y1 - x1 * y0;
  }
  assert.ok(area > 0, 'clockwise on screen (y down) has positive shoelace area');
});

test('a block flush with a corner meets the other side squarely', () => {
  const R = { x0: 44, y0: 10, x1: 1910, y1: 1070 }, r = 25, d = 220, span = 300;
  // a popover on the left side, from the top-left corner down to u = span
  const prof = { H: u => (u <= span ? d : 0), lo: 0, hi: span + 2, flushA: d };
  const pts = holePoints(R, r, { left: prof });
  // nothing of the hole above y0, and no point of the hole inside the block
  for (const [x, y] of pts) {
    assert.ok(y >= R.y0 - 1e-6);
    assert.ok(!(x < R.x0 + d - 1e-6 && y < R.y0 + span - 1e-6), `(${x}, ${y}) inside the block`);
  }
  // the top side now starts after the block: its first point is at x0 + d + r
  assert.ok(pts.some(([x, y]) => Math.abs(y - R.y0) < 1e-6 && Math.abs(x - (R.x0 + d + r)) < 1e-6));
});
