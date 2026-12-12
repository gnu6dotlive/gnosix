// 10 · M3: the polygon and the paint are two projections of one law. Every
// vertex of holePoints lies on the zero set of field.js, for a fanned Deck, a
// Bar with an envelope, a block flush with a corner, both corner styles.
import test from 'node:test';
import assert from 'node:assert/strict';
import { holePoints } from '../src/topology/material.js';
import { sideProfile, cardsContributor, blockContributor } from '../src/topology/profile.js';
import { holeField, join, shared, depthOf, CORNERS } from '../src/topology/field.js';

const SHAPE = { margin: 6, fillet: 24, round: 8 };
const R = { x0: 10, y0: 70, x1: 1910, y1: 1070 };
const fan = () => Array.from({ length: 7 }, (_, i) => {
  const d = Math.abs(i - 2), s = d === 0 ? 1.5 : d === 1 ? 1.22 : 1;
  return { u: 600 + i * 58, v: 10 + 34 * s + (d === 0 ? 14 : 0), a: 24 * s, b: 34 * s, r: 5 * s, th: (i - 3) * 0.04 };
});
// the Deck on the bottom, the Bar on the left with an envelope; `flush` runs a
// block on the top side into its far corner
function scene(flush) {
  const opt = len => ({ fillet: SHAPE.fillet, round: SHAPE.round, len });
  const W = R.x1 - R.x0, H = R.y1 - R.y0;
  const profiles = {
    bottom: sideProfile([cardsContributor(fan(), SHAPE.margin), blockContributor({ a: 900, b: 1240, top: 300, rc: 10 })], opt(W)),
    left: sideProfile([blockContributor({ a: 120, b: 420, top: 260, rc: 10 })], opt(H)),
  };
  if (flush) {
    // as the view does when a block runs past the end of its side (rc.flush)
    profiles.top = sideProfile([blockContributor({ a: W - 300, b: W + 40, top: 140, rc: 10 })], opt(W));
    profiles.top.flushB = 140;
  }
  return profiles;
}
const sidesOf = profiles => Object.fromEntries(Object.entries(profiles).map(([k, P]) => [k, shared(P)]));

for (const flush of [false, true]) for (const [name, p] of Object.entries(CORNERS)) {
  test(`every vertex of the hole lies on the field (${name} corners${flush ? ', a block flush with a corner' : ''})`, () => {
    const profiles = scene(flush), sides = sidesOf(profiles), pts = holePoints(R, 18, profiles, 1.5, p);
    let worst = 0;
    for (const [x, y] of pts) worst = Math.max(worst, Math.abs(holeField(R, 18, sides, x, y, p)));
    // a vertex is a sample of its side's profile or a point of a corner: on the zero set,
    // up to the profile's linear interpolation
    assert.ok(worst < 0.05, `worst |f| at a vertex: ${worst}`);
  });
}

test('the field is negative in the hole, positive in the matter and beyond the frame', () => {
  const sides = sidesOf(scene(true));
  assert.ok(holeField(R, 18, sides, 960, 500) < 0);
  assert.ok(holeField(R, 18, sides, 1000, 1060) > 0, 'over the Deck');
  assert.ok(holeField(R, 18, sides, 5, 500) > 0, 'beyond the frame');
  assert.ok(holeField(R, 18, sides, R.x0 + 2, R.y0 + 2) > 0, 'in a rounded corner');
});

test('the corners differ: a continuous corner holds less of the hole than a circle', () => {
  const sides = sidesOf(scene(false)), r = 18;
  // on the corner's diagonal, at the circle's own boundary
  const x = R.x0 + r - r / Math.SQRT2, y = R.y0 + r - r / Math.SQRT2;
  assert.ok(Math.abs(holeField(R, r, sides, x, y, CORNERS.circle)) < 1e-9);
  assert.ok(holeField(R, r, sides, x, y, CORNERS.continuous) < -1, 'the Lamé corner reaches closer to the frame');
});

test('join: one side alone is its own term; p = 2 is combineSides', () => {
  assert.equal(join(-5, -400, 18), -5);
  const a = 3, b = -2, r = 18, q = [a + r, b + r];
  assert.ok(Math.abs(join(a, b, r, 2) - (Math.hypot(Math.max(q[0], 0), Math.max(q[1], 0)) + Math.min(q[0], 0) - r)) < 1e-12);
});

test('the shared format: depth 0 outside the samples, linear between them', () => {
  const S = { u0: 10, u1: 13, step: 1.5, points: [0, 3, 6] };
  assert.equal(depthOf(S, 9.9), 0);
  assert.equal(depthOf(S, 10.75), 1.5);
  assert.equal(depthOf(S, 13.1), 0);
  assert.equal(depthOf(null, 50), 0);
});
