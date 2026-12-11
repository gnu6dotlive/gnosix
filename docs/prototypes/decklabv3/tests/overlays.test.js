import test from 'node:test';
import assert from 'node:assert/strict';
import { DRAWINGS, inflatedOutline, heatPoints, guidesSVG, heatSVG, graphSVG } from '../src/lab/overlays.js';
import { cardDistance } from '../src/topology/material.js';
import { sideProfile, cardsContributor } from '../src/topology/profile.js';

const card = (u, extra = {}) => ({ u, v: 30, a: 20, b: 28, th: 0, r: 6, ...extra });
const F = { o: [0, 1000], t: [1, 0], n: [0, -1], len: 1920 };

test('9a G1: the three drawings of the v2', () => assert.deepEqual(DRAWINGS, ['guides', 'heat', 'graph']));

test('9a G2: a card\'s guide is its outline at the margin, every point', () => {
  for (const c of [card(100), card(300, { th: 0.2 })]) {
    const pts = inflatedOutline(c, 6);
    assert.equal(pts.length, 32);
    for (const [u, v] of pts) assert.ok(Math.abs(cardDistance(c, u, v) - 6) < 0.01, `${u},${v}`);
  }
});

test('9a G3: the heat reads the one profile: a regular Deck is never under its margin; a contour pressed on a card is', () => {
  const cards = [card(100), card(150), card(200)];
  const prof = sideProfile([cardsContributor(cards, 6)], { fillet: 24, round: 8 });
  const h = heatPoints(prof.H, cards, 6);
  assert.ok(h.points.length > 10);
  assert.ok(h.points.every(p => p.cls !== 'bad'), 'the profile keeps the margin');
  assert.ok(h.worst >= 6 - 0.75);
  const low = heatPoints(() => 60, cards, 6);
  assert.ok(low.points.some(p => p.cls === 'bad') && low.worst < 6, 'a contour at 60 cuts into the margin (the cards reach 58)');
  assert.deepEqual(heatPoints(() => 0, [], 6), { points: [], worst: null });
});

test('9a G4: the SVG of each drawing: frame, area, outlines; dots and the shortest margin; nodes and arrows', () => {
  const g = guidesSVG({ R: { x0: 10, y0: 0, x1: 1910, y1: 1080 }, area: { x: 70, y: 0, w: 1840, h: 1080 }, cards: [card(100), card(150)], F, m: 6 });
  assert.equal((g.match(/class="g-frame"/g) || []).length, 1);
  assert.equal((g.match(/class="g-area"/g) || []).length, 1);
  assert.equal((g.match(/class="g-card"/g) || []).length, 2);
  const cards = [card(100)], prof = sideProfile([cardsContributor(cards, 6)], { fillet: 24, round: 8 });
  const hs = heatSVG({ H: prof.H, cards, F, m: 6, R: { x0: 10, y0: 0 }, label: (w, m) => `min ${w} / ${m}` });
  assert.match(hs, /<circle class="h-(ok|near)"/);
  assert.match(hs, /<text[^>]*>min \d+\.\d\d \/ 6<\/text>/);
  const r = (x, y) => ({ x, y, w: 40, h: 40 });
  const gr = graphSVG({ nodes: [r(0, 0), r(100, 0)], from: r(0, 0), to: { ArrowRight: r(100, 0), ArrowLeft: r(0, 0) } });
  assert.equal((gr.match(/class="f-node"/g) || []).length, 2);
  assert.equal((gr.match(/class="f-edge"/g) || []).length, 1, 'an arrow to itself is not drawn');
  assert.match(gr, />→</);
  assert.equal(graphSVG({ nodes: [], from: null }), '');
});
