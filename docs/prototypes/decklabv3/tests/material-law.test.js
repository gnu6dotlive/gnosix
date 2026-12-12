// 10 · M5: the material's law (the reference the shader is held to).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { MATERIAL_PARAMS, wallpaperAt, saturate, pcg, grainAt, fieldAndNormal, matterColor, GLASS_RIM, LIGHT_RIM } from '../src/render/material-law.js';
import { RANGES } from '../src/lab/presets.js';

const WP = [[1, 0, 0, 1], [0, 1, 0, 1], [0, 0, 1, 1], [0.1, 0.1, 0.1, 1], [0.5, 0.5, 0.5, 1], [0.9, 0.9, 0.9, 1]];
const COLORS = { wp: WP, dot: [0, 0, 0, 0.18], tint: [0.2, 0.2, 0.25, 0.84], edge: [1, 1, 1, 0.1], ink: [1, 1, 1, 1] };
const FRAME = { w: 400, h: 300, R: { x0: 20, y0: 20, x1: 380, y1: 280 }, r: 18, p: 2, sides: {} };
const close = (a, b, e = 1e-9) => a.every((x, i) => Math.abs(x - b[i]) <= e);

test('the contract: every parameter is a setting the lab keeps in range, with its uniform and unit', () => {
  const keys = MATERIAL_PARAMS.map(p => p.key);
  assert.deepEqual(keys, ['matOpacity', 'matBlur', 'edgeLight', 'matLight', 'matLightAngle', 'matGrain', 'matGlass']);
  for (const p of MATERIAL_PARAMS) {
    assert.deepEqual(RANGES[p.key], p.range, p.key);
    assert.ok(p.def >= p.range[0] && p.def <= p.range[1], p.key);
    assert.match(p.uniform, /^[a-z_]+$/);
    assert.equal(typeof p.says, 'string');
  }
  assert.equal(new Set(MATERIAL_PARAMS.map(p => p.uniform)).size, MATERIAL_PARAMS.length);
});

test('the wallpaper: each pool is its colour at its centre, the ramp runs from its first colour to its last', () => {
  const none = { ...COLORS, dot: [0, 0, 0, 0] };
  assert.ok(close(wallpaperAt(0.18 * 400, 0.3 * 300, 400, 300, none), [1, 0, 0]));
  assert.ok(close(wallpaperAt(0.8 * 400, 0.7 * 300, 400, 300, none), [0, 1, 0]));
  // far from every pool, the ramp: at 160° the top-left corner is its start, the bottom-right its end
  const only = { ...none, wp: [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], ...WP.slice(3)] };
  assert.ok(close(wallpaperAt(0, 0, 400, 300, only), [0.1, 0.1, 0.1], 0.08));
  assert.ok(close(wallpaperAt(400, 300, 400, 300, only), [0.9, 0.9, 0.9], 0.08));
});

test('the dots: sharp without a blur, their faint mean once blurred', () => {
  const only = { ...COLORS, wp: WP.map(() => [1, 1, 1, 0]).map((c, i) => i >= 3 ? [1, 1, 1, 1] : c) };
  const onDot = wallpaperAt(11, 13, 400, 300, only, 0)[0], offDot = wallpaperAt(2, 2, 400, 300, only, 0)[0];
  assert.ok(onDot < 0.85 && offDot === 1, `${onDot} ${offDot}`);
  const blurred = wallpaperAt(11, 13, 400, 300, only, 22)[0];
  assert.ok(blurred > 0.99 && blurred < 1, `${blurred}`);
});

test('saturate is CSS\'s filter: 1 leaves a colour, more pushes it from grey', () => {
  assert.ok(close(saturate([0.3, 0.5, 0.7], 1), [0.3, 0.5, 0.7], 1e-12));
  const s = saturate([0.3, 0.5, 0.7], 1.2);
  assert.ok(s[2] > 0.7 && s[0] < 0.3);
});

test('the grain: the same 32-bit hash every time, centred on zero, in [-1, 1]', () => {
  assert.equal(pcg(0), pcg(0));
  assert.notEqual(pcg(1), pcg(2));
  let sum = 0, lo = 1, hi = -1;
  for (let y = 0; y < 64; y++) for (let x = 0; x < 64; x++) { const g = grainAt(x, y); sum += g; lo = Math.min(lo, g); hi = Math.max(hi, g); }
  assert.ok(Math.abs(sum / 4096) < 0.05 && lo >= -1 && hi <= 1 && hi - lo > 1.8);
});

test('the field and its normal: in the frame left of the hole, f > 0 and the normal points into the hole', () => {
  const { f, n } = fieldAndNormal(10.5, 150.5, FRAME);
  assert.ok(Math.abs(f - 9.5) < 1e-6 && close(n, [1, 0], 1e-9), JSON.stringify({ f, n }));
});

test('the matter: the tint over the saturated wallpaper; light, glass and grain only where they say', () => {
  const plain = matterColor(16.5, 150.5, FRAME, COLORS, {});
  const wp = saturate(wallpaperAt(16.5, 150.5, 400, 300, COLORS, 22));
  assert.ok(close(plain, wp.map((c, j) => COLORS.tint[j] * 0.84 + c * 0.16), 1e-12));
  // the light from the right lights the rim facing the hole; from the left, not
  const lit = matterColor(16.5, 150.5, FRAME, COLORS, { matLight: 1, matLightAngle: 90 });
  assert.ok(lit[0] > plain[0] + 0.02);
  assert.ok(close(matterColor(16.5, 150.5, FRAME, COLORS, { matLight: 1, matLightAngle: 270 }), plain, 1e-12));
  // deeper than the rim: no light
  const deep = { ...FRAME, R: { x0: 60, y0: 20, x1: 380, y1: 280 } };
  assert.ok(close(matterColor(16.5, 150.5, deep, COLORS, { matLight: 1, matLightAngle: 90 }), matterColor(16.5, 150.5, deep, COLORS, {}), 1e-12), `${LIGHT_RIM}`);
  // the glass shows the background from farther out, only on its rim
  const glass = matterColor(16.5, 150.5, FRAME, COLORS, { matGlass: 24 });
  assert.ok(!close(glass, plain, 1e-6));
  assert.ok(close(matterColor(16.5, 150.5, deep, COLORS, { matGlass: 24 }), matterColor(16.5, 150.5, deep, COLORS, {}), 1e-12), `${GLASS_RIM}`);
  // the grain moves every channel by the same amount, fixed to the pixel
  const g = matterColor(16.5, 150.5, FRAME, COLORS, { matGrain: 0.1 }), d = g[0] - plain[0];
  assert.ok(Math.abs(d) > 0 && Math.abs(d) <= 0.1 && Math.abs(g[1] - plain[1] - d) < 1e-12);
  assert.ok(close(g, matterColor(16.5, 150.5, FRAME, COLORS, { matGrain: 0.1 }), 0));
});
