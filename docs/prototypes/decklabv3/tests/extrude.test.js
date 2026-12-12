// 10 · M2: every surface grows out of its module and goes back into it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createExtrusion, retarget, stepExtrusion, contentClip, current, velocity, EXTRUDE_STYLES } from '../src/render/extrude.js';

const K = { along: ['a', 'b'], depth: 'top' };
const SRC = { a: 100, b: 148, top: 70 }, DST = { a: 40, b: 260, top: 300 };
const run = (x, style, n = 600, each = () => {}) => { let r; for (let i = 0; i < n; i++) { r = stepExtrusion(x, 1 / 60, { style }); each(r, i); if (r.settled) break; } return r; };

test('opening: the neck starts at the module, the depth at the edge, and both land on the surface', () => {
  const x = createExtrusion(SRC, DST, K, 'net');
  assert.deepEqual(current(x), SRC);
  const r = run(x, 'pousse');
  assert.ok(r.grown && r.a === 40 && r.b === 260 && r.top === 300);
});

test('« tige »: the depth rises at the module\'s width before the neck widens; « nappe » the reverse', () => {
  const t = createExtrusion(SRC, DST, K, 'net'); let early;
  run(t, 'tige', 600, (r, i) => { if (i === 3) early = r; });
  assert.ok(early.top > 120 && early.b - early.a < 60, JSON.stringify(early));
  const n = createExtrusion(SRC, DST, K, 'net'); let e2;
  run(n, 'nappe', 600, (r, i) => { if (i === 3) e2 = r; });
  assert.ok(e2.b - e2.a > 100 && e2.top < 90, JSON.stringify(e2));
});

test('closing goes back into the module and only then is gone; an interruption turns without a jump', () => {
  for (const style of EXTRUDE_STYLES) {
    const x = createExtrusion(SRC, DST, K, 'souple');
    for (let i = 0; i < 8; i++) stepExtrusion(x, 1 / 60, { style });
    const before = current(x), v = velocity(x).top;
    retarget(x, { closing: true });
    assert.deepEqual(current(x), before, `${style}: no jump at the turn`);
    const r1 = stepExtrusion(x, 1 / 60, { style });
    assert.ok(Math.abs(r1.top - before.top) < Math.abs(v) / 60 + 30, `${style}: continuous`);
    const r = run(x, style);
    assert.ok(r.gone && r.a === SRC.a && r.b === SRC.b && r.top === SRC.top, `${style}: ${JSON.stringify(r)}`);
  }
});

test('migration: a new module and a new size keep the motion; reduced motion lands at once', () => {
  const x = createExtrusion(SRC, DST, K, 'vif');
  for (let i = 0; i < 10; i++) stepExtrusion(x, 1 / 60);
  const at = current(x);
  retarget(x, { src: { a: 400, b: 448, top: 70 }, dst: { a: 330, b: 560, top: 280 } });
  assert.deepEqual(current(x), at);
  const r = run(x, 'pousse');
  assert.ok(r.a === 330 && r.b === 560 && r.top === 280);
  const y = createExtrusion(SRC, DST, K, 'lourd'), q = stepExtrusion(y, 1 / 60, { reduced: true });
  assert.ok(q.grown && q.top === 300);
});

test('the content is clipped to the drawn matter, uncovered in place or carried by its edge', () => {
  const box = { a: 50, b: 250, bottom: 80, top: 290 }, drawn = { a: 100, b: 200, top: 200 };
  const d = contentClip(box, drawn, 10, false);
  assert.deepEqual(d, { shift: 0, a: 60, b: 60, top: 100, bottom: 0 });
  const c = contentClip(box, drawn, 10, true);
  assert.equal(c.shift, -100); assert.equal(c.top, 0); assert.equal(c.bottom, 100, 'never below its foot');
});
