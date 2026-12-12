// 10 · M1: the lab's spring is the shell's (GPUI's spring.rs), its own tests ported.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SPRINGS, canonical, propagator, step, stepRamp, isSettled, createSpring, springConfig } from '../src/motion/spring.js';

const close = (a, b, e, m) => assert.ok(Math.abs(a - b) < e, `${m}: ${a} vs ${b}`);
const mul = (a, b) => [[a[0][0] * b[0][0] + a[0][1] * b[1][0], a[0][0] * b[0][1] + a[0][1] * b[1][1]], [a[1][0] * b[0][0] + a[1][1] * b[1][0], a[1][0] * b[0][1] + a[1][1] * b[1][1]]];

test('GPUI: propagators compose and have the expected determinant (every regime)', () => {
  for (const z of [0.4, 1.0, 1.5]) {
    const w = 12, c = { stiffness: w * w, damping: 2 * z * w, mass: 1 };
    const comb = mul(propagator(c, 0.021), propagator(c, 0.013)), direct = propagator(c, 0.034);
    for (let r = 0; r < 2; r++) for (let k = 0; k < 2; k++) close(comb[r][k], direct[r][k], 2e-4, `ζ ${z}`);
    close(direct[0][0] * direct[1][1] - direct[0][1] * direct[1][0], Math.exp(-2 * z * w * 0.034), 2e-4, `det ζ ${z}`);
  }
});

test('GPUI: a step keeps the semigroup for every damping regime', () => {
  const s = { position: -3, velocity: 5 };
  for (const damping of [4, 20, 40]) {
    const c = { stiffness: 100, damping, mass: 1 }, a = step(c, step(c, s, 7, 0.013), 7, 0.021), b = step(c, s, 7, 0.034);
    close(a.position, b.position, 2e-4, 'x'); close(a.velocity, b.velocity, 2e-4, 'v');
  }
});

test('GPUI: the ramp tracks its steady-state lag', () => {
  const w = 10, z = 0.8, tv = 3, c = { stiffness: w * w, damping: 2 * z * w, mass: 1 }, lag = -2 * z * tv / w;
  const n = stepRamp(c, { position: lag, velocity: tv }, 0, tv, 0.25);
  close(n.position, tv * 0.25 + lag, 1e-5, 'x'); close(n.velocity, tv, 1e-5, 'v');
});

test('GPUI: settling requires a low velocity', () => {
  const c = { stiffness: 100, damping: 10, mass: 1 };
  assert.equal(isSettled(c, { position: 1, velocity: 1 }, 1, 0.01), false);
  assert.equal(isSettled(c, { position: 1.005, velocity: 0.05 }, 1, 0.01), true);
});

test('the step is independent of the frame rate: 60 Hz and 120 Hz land on the same curve', () => {
  const c = SPRINGS.souple, a = createSpring(c, 0).to(100), b = createSpring(c, 0).to(100);
  for (let i = 0; i < 12; i++) a.advance(1 / 60);
  for (let i = 0; i < 24; i++) b.advance(1 / 120);
  close(a.value, b.value, 1e-6, 'x at 0.2 s');
});

test('an interruption keeps position and velocity: retargeting never restarts', () => {
  const sp = createSpring(SPRINGS.net, 0).to(200);
  for (let i = 0; i < 5; i++) sp.advance(1 / 60);
  const x = sp.value, v = sp.velocity;
  sp.to(0);
  assert.equal(sp.value, x); assert.equal(sp.velocity, v);
  sp.advance(1 / 60);
  assert.ok(sp.value > x, 'still carried outward by its speed one frame later');
});

test('a spring lands exactly and rests; reduced motion lands at once', () => {
  const sp = createSpring(SPRINGS.vif, 0).to(1);
  let n = 0; while (!sp.settled && n++ < 600) sp.advance(1 / 60);
  assert.ok(sp.settled && sp.value === 1 && n < 120, `settled in ${n} frames`);
  const r = createSpring(SPRINGS.lourd, 0).to(50).advance(1 / 60, true);
  assert.ok(r.settled && r.value === 50);
});

test('the named springs: net and lourd critical, souple and vif under-damped; settings always valid', () => {
  assert.ok(Math.abs(canonical(SPRINGS.net)[1] - 1) < 0.01 && Math.abs(canonical(SPRINGS.lourd)[1] - 1) < 0.01);
  assert.ok(canonical(SPRINGS.souple)[1] < 0.85 && canonical(SPRINGS.vif)[1] < 0.75);
  assert.deepEqual(springConfig('vif'), SPRINGS.vif);
  assert.deepEqual(springConfig({ stiffness: -1, damping: 1, mass: 1 }), SPRINGS.net);
  assert.deepEqual(springConfig({ stiffness: 300, damping: 0, mass: 1 }), { stiffness: 300, damping: 0, mass: 1 });
});
