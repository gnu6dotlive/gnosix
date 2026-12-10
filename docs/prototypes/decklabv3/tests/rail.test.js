// The Rust tests of rail_topology.rs, translated: the same numbers must hold.
import test from 'node:test';
import assert from 'node:assert/strict';
import * as R from '../src/topology/rail.js';

const close = (a, b, eps = 1e-5) => Math.abs(a - b) < eps;

test('the rail is sixty wide and mirrors cleanly', () => {
  assert.equal(R.RAIL_WIDTH, 60);
  assert.equal(R.railRect('right', [1280, 800]).x, 1220);
  assert.deepEqual(R.insets('right'), [10, 60]);
  assert.equal(R.toRail('right', 1250, 0, [1280, 800])[0], 30);
  assert.equal(R.mirrorSpan('right', 60, 320, 1280), 900);
  assert.equal(R.mirrorSpan('left', 60, 320, 1280), 60);
  assert.equal(R.opposite('left'), 'right');
});

test('a horizontal rail routes in rail space and insets its edge', () => {
  const vp = [1280, 800];
  assert.ok(R.isHorizontal('top') && R.isHorizontal('bottom'));
  assert.deepEqual(R.railRect('top', vp), { x: 0, y: 0, w: 1280, h: 60 });
  assert.deepEqual(R.insets4('top'), { left: 10, top: 60, right: 10, bottom: 10 });
  assert.deepEqual(R.insets4('bottom'), { left: 10, top: 10, right: 10, bottom: 60 });
  assert.deepEqual(R.toRail('top', 400, 30, vp), [30, 400]);
  assert.ok(R.railContains('bottom', vp, 5, 760));
  assert.ok(!R.railContains('bottom', vp, 5, 700));
  assert.equal(R.railLength('bottom', vp), 1280);
  assert.equal(R.opposite('top'), 'bottom');
});

test('a retargeted leg starts where the interrupted one was', () => {
  const sides = ['left', 'top', 'right', 'bottom'];
  const places = [s => s === 'bottom', s => s === 'right', s => s === 'top'];
  for (const a of sides) for (const b of sides) for (const c of sides) {
    if (a === b || b === c) continue;
    for (let k = 0; k <= 20; k++) {
      const prior = new R.Relocation(a, b, k / 20);
      const start = R.Relocation.rebased(prior, c, 0), end = R.Relocation.rebased(prior, c, 1);
      assert.equal(start.side(), prior.side());
      assert.deepEqual(start.insets(), prior.insets());
      assert.ok(close(start.clearance(), prior.clearance()));
      assert.ok(close(end.clearance(), 0));
      assert.deepEqual(end.insets(), R.insets(c));
      for (const place of places) {
        assert.ok(close(prior.of(place), start.of(place)), `${a}->${b} at ${k}/20 then ${c}`);
        assert.ok(close(end.of(place), 0));
        let last = start.of(place);
        for (let j = 1; j <= 100; j++) {
          const r = R.Relocation.rebased(prior, c, j / 100).of(place);
          assert.ok(Math.abs(r - last) < 0.08, `${a}->${b}->${c}: step ${j}`);
          last = r;
        }
      }
    }
  }
});

test('a relocating surface goes in then comes out of its new edge', () => {
  const deckOnTop = s => s === 'bottom';
  const at = p => new R.Relocation('right', 'bottom', p);
  assert.equal(at(0).of(deckOnTop), 0);
  assert.equal(at(0.4).of(deckOnTop), 1);
  assert.equal(at(0.5).of(deckOnTop), 1);
  assert.equal(at(1).of(deckOnTop), 0);
  assert.equal(at(0.3).side(), 'right');
  assert.equal(at(0.7).side(), 'bottom');
  let prev = 0;
  for (let s = 0; s <= 40; s++) { const r = at(s / 100).retraction(); assert.ok(r >= prev); prev = r; }
  assert.equal(new R.Relocation('left', 'top', 0.5).of(deckOnTop), 0);
  assert.equal(new R.Relocation('left', 'top', NaN).progress, 1);
});
