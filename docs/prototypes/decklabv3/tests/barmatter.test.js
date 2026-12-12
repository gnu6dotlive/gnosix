// 10 · M4: the Bar beyond the v2 — bumps, direct manipulation, buds, drops.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { bumpTargets, bumpContributor, budSpots, dialLevel, dragAxis, dropStages, BUMP, OSD_DEPTH, DROP, PULSE, PULSE_MS, BUD, BUD_GAP, BUD_PARTS } from '../src/render/barmatter.js';
import { sideProfile, regularityErrors, valueAt, bandContributor } from '../src/topology/profile.js';

const FEET = [{ id: 'm.clock', kind: 'module', module: 'clock' }, { id: 'm.status', kind: 'module', module: 'status' }, { id: 'tray.x.music', kind: 'trayitem' }, { id: 'm.notifs', kind: 'module', module: 'notifs' }];

test('every track off: no module swells (the v2 as it was)', () => {
  const t = bumpTargets(FEET, { hover: 'm.clock', open: 'm.status' });
  for (const f of FEET) assert.equal(t.get(f.id).depth, 0);
});

test('bumps: the module hovered and the one open swell, the others not', () => {
  const t = bumpTargets(FEET, { on: { bumps: true }, hover: 'm.clock', open: 'm.status' });
  assert.equal(t.get('m.clock').depth, BUMP);
  assert.equal(t.get('m.status').depth, BUMP);
  assert.equal(t.get('m.notifs').depth, 0);
});

test('direct: the OSD is the status module grown, deeper than any bump', () => {
  const t = bumpTargets(FEET, { on: { bumps: true }, hover: 'm.status', osd: 'm.status' });
  assert.equal(t.get('m.status').depth, OSD_DEPTH);
  assert.ok(OSD_DEPTH > BUMP + PULSE);
});

test('drops: a tray app hangs round; a drop that arrives swells its module for a moment', () => {
  const t = bumpTargets(FEET, { on: { drops: true }, pulse: { 'm.notifs': 1000 }, now: 1100 });
  assert.deepEqual(t.get('tray.x.music'), { depth: DROP, round: true });
  assert.equal(t.get('m.notifs').depth, BUMP + PULSE);
  assert.equal(bumpTargets(FEET, { on: { drops: true }, pulse: { 'm.notifs': 1000 }, now: 1000 + PULSE_MS + 1 }).get('m.notifs').depth, 0);
});

test('a bump is matter of the one shape: regular, under the module, past the band', () => {
  const d = 40, band = bandContributor(900, d);
  for (const round of [false, true]) {
    const c = bumpContributor({ u: 300, half: 20 }, d, round ? DROP : BUMP, round);
    const p = sideProfile([band, c], { fillet: 24, round: 8, len: 900 });
    assert.deepEqual(regularityErrors(p.v, { fillet: 24, round: 8 }), []);
    assert.ok(valueAt(p.v, 300) >= d + (round ? DROP : BUMP) - 0.75);
    assert.ok(Math.abs(valueAt(p.v, 700) - d) < 0.01, 'the band elsewhere is untouched');
  }
});

test('buds: one per part, apart enough to stay round, kept on the side', () => {
  const s = budSpots(400, 1000);
  assert.equal(s.length, BUD_PARTS.length);
  for (let i = 1; i < s.length; i++) assert.ok(Math.abs(s[i].a - s[i - 1].b - BUD_GAP) < 1e-9);
  const mid = (s[0].a + s.at(-1).b) / 2;
  assert.ok(Math.abs(mid - 400) < 1e-9, 'centred on the module');
  const near = budSpots(10, 1000);
  assert.ok(near[0].a >= 18 + 24, 'a corner and a fillet to spare');
  const far = budSpots(990, 1000);
  assert.ok(far.at(-1).b <= 1000 - 18 - 24);
  // apart enough: the regularised side keeps a dip between two buds
  const p = sideProfile(s.map(b => bumpContributor({ u: (b.a + b.b) / 2, half: BUD / 2 }, 0, b.depth, true)), { fillet: 24, round: 8, len: 1000 });
  const gap = (s[0].b + s[1].a) / 2;
  assert.ok(valueAt(p.v, gap) < s[0].depth / 2, `between two buds the matter dips (${valueAt(p.v, gap).toFixed(1)})`);
});

test('the dial: travel sets the level, clamped; the axis decides dial or carry', () => {
  assert.equal(dialLevel(50, 20), 60);
  assert.equal(dialLevel(50, -400), 0);
  assert.equal(dialLevel(90, 100), 100);
  assert.equal(dragAxis(12, 3), 'along');
  assert.equal(dragAxis(-2, 9), 'across');
});

test('a drop gathers round where it was, then goes to its module', () => {
  const [g, home] = dropStages({ a: 600, b: 820 }, { u: 120 });
  assert.equal((g.a + g.b) / 2, 710);
  assert.equal(g.b - g.a, g.depth, 'as deep as it is wide: round');
  assert.equal((home.a + home.b) / 2, 120);
  assert.equal(home.depth, 0);
});
