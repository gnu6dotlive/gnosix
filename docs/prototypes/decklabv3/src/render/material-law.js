// 10 · M5: the material. The canvas composes the background and the matter:
// the wallpaper (seen through the matter, blurred), the tint, the light on
// the rim, the grain, the glass (the rim bends what it shows). This module is
// the law's reference, pure and exact: the WebGL shader (matter-gl.js) is a
// second writing of it, held to it pixel by pixel by the QA, and the shell's
// GPUI primitive (G2, G6) is to be a third, on the same parameters.
//
// MATERIAL_PARAMS is that contract: the lab's setting, the shader's uniform,
// the range and the unit. The shell has no matter shader yet (G1 vendored the
// engine only, 2026-12-12): the parity is written here first.
//
// Everything is in sRGB, straight colours in 0–1, as CSS composes them; a
// point is in the output's pixels (y down). Pure: no DOM.

import { holeField } from '../topology/field.js';

export const MATERIAL_PARAMS = Object.freeze([
  { key: 'matOpacity', uniform: 'opacity', range: [0.3, 1], unit: '', def: 0.84, says: 'how much of the tint covers what the matter shows' },
  { key: 'matBlur', uniform: 'blur', range: [0, 48], unit: 'px', def: 22, says: 'the blur of the background seen through the matter' },
  { key: 'edgeLight', uniform: 'edge_light', range: [0, 1], unit: '', def: 0.36, says: 'the one-pixel light on the contour' },
  { key: 'matLight', uniform: 'light', range: [0, 1], unit: '', def: 0, says: 'the light on the rim that faces it' },
  { key: 'matLightAngle', uniform: 'light_angle', range: [0, 360], unit: 'deg', def: 315, says: 'where the light comes from (0 up, clockwise)' },
  { key: 'matGrain', uniform: 'grain', range: [0, 0.12], unit: '', def: 0, says: 'the grain of the matter, fixed to the pixel' },
  { key: 'matGlass', uniform: 'glass', range: [0, 24], unit: 'px', def: 0, says: 'how far the rim bends what it shows' },
]);
// the rim's widths: the light's, the glass's (px into the matter)
export const LIGHT_RIM = 8;
export const GLASS_RIM = 18;
export const SATURATE = 1.2;
// the v2's wallpaper (template.html .out): three pools over a slanted ramp, and its dots
export const WALLPAPER = Object.freeze({
  pools: [{ at: [0.18, 0.3], size: [0.6, 0.7], stop: 0.6 }, { at: [0.8, 0.7], size: [0.5, 0.6], stop: 0.65 }, { at: [0.55, 0.2], size: [0.4, 0.4], stop: 0.7 }],
  ramp: { deg: 160, stops: [0, 0.6, 1] },
  dots: { cell: [22, 26], r0: 1.4, r1: 1.6 },
});

const clamp01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const mix = (a, b, t) => a + (b - a) * t;

// colours: { wp: [six straight rgba], dot: rgba, tint: rgba (alpha = opacity), edge: rgba, ink: rgba }
// the wallpaper at a point, the dots as seen through a blur of `blur` px
export function wallpaperAt(x, y, W, H, colors, blur = 0) {
  const { ramp, pools, dots } = WALLPAPER;
  // the ramp: CSS's linear-gradient(160deg, …): its line through the centre
  const th = ramp.deg * Math.PI / 180, dx = Math.sin(th), dy = -Math.cos(th), L = Math.abs(W * dx) + Math.abs(H * dy);
  const t = clamp01(((x - W / 2) * dx + (y - H / 2) * dy) / L + 0.5);
  const [c4, c5, c6] = [colors.wp[3], colors.wp[4], colors.wp[5]], k = t < ramp.stops[1] ? 0 : 1;
  const s = k ? (t - ramp.stops[1]) / (ramp.stops[2] - ramp.stops[1]) : t / ramp.stops[1];
  let rgb = [0, 1, 2].map(i => k ? mix(c5[i], c6[i], s) : mix(c4[i], c5[i], s));
  // the pools, bottom to top (CSS paints the first layer on top), each fading
  // to transparent in premultiplied space: its colour over what is under
  for (let i = pools.length - 1; i >= 0; i--) {
    const P = pools[i], c = colors.wp[i];
    const u = (x - P.at[0] * W) / (P.size[0] * W), v = (y - P.at[1] * H) / (P.size[1] * H);
    const a = c[3] * (1 - clamp01(Math.hypot(u, v) / P.stop));
    rgb = rgb.map((ch, j) => c[j] * a + ch * (1 - a));
  }
  // the dots: sharp without a blur, their mean once blurred past a few px
  const [cw, chh] = dots.cell, mx = ((x % cw) + cw) % cw - cw / 2, my = ((y % chh) + chh) % chh - chh / 2;
  const sharp = 1 - clamp01((Math.hypot(mx, my) - dots.r0) / (dots.r1 - dots.r0));
  const mean = Math.PI * ((dots.r0 + dots.r1) / 2) ** 2 / (cw * chh), seen = mix(mean, sharp, clamp01(1 - blur / 3));
  const da = colors.dot[3] * seen;
  return rgb.map((ch, j) => colors.dot[j] * da + ch * (1 - da));
}

// CSS's saturate(): the filter's matrix
export function saturate([r, g, b], s = SATURATE) {
  return [
    clamp01((0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * b),
    clamp01((0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * b),
    clamp01((0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * b),
  ];
}

// the grain's hash: PCG on the pixel's integer coordinates (the same 32-bit
// arithmetic in GLSL), to [-1, 1]
export function pcg(v) {
  const state = (Math.imul(v >>> 0, 747796405) + 2891336453) >>> 0;
  const word = Math.imul(((state >>> (((state >>> 28) + 4) >>> 0)) ^ state) >>> 0, 277803737) >>> 0;
  return ((word >>> 22) ^ word) >>> 0;
}
export const grainAt = (ix, iy) => pcg((ix + pcg(iy)) >>> 0) / 4294967295 * 2 - 1;

// the field and its outward normal (toward the hole), by central differences
// of one pixel: the shader takes the same differences
export function fieldAndNormal(x, y, frame) {
  const F = (a, b) => holeField(frame.R, frame.r, frame.sides, a, b, frame.p);
  const f = F(x, y), gx = (F(x + 1, y) - F(x - 1, y)) / 2, gy = (F(x, y + 1) - F(x, y - 1)) / 2, g = Math.hypot(gx, gy);
  // f grows into the hole (f < 0 is the hole's inside in field.js): the hole
  // is where f < 0, so the matter is f > 0 and its outward normal is −∇f
  return { f, n: g > 1e-9 ? [-gx / g, -gy / g] : [0, 0] };
}

// the matter's colour at a pixel centre (x, y), before its coverage and its
// contour line: what the canvas paints where the matter is whole
export function matterColor(x, y, frame, colors, params) {
  const P = { ...Object.fromEntries(MATERIAL_PARAMS.map(p => [p.key, p.def])), ...params };
  const { f, n } = fieldAndNormal(x, y, frame);
  // the glass: the rim shows the background a little farther out
  const gr = clamp01(1 - f / GLASS_RIM) ** 2 * P.matGlass;
  let rgb = saturate(wallpaperAt(x + n[0] * gr, y + n[1] * gr, frame.w, frame.h, colors, P.matBlur));
  // the tint over it (color-mix with transparent: premultiplied)
  const ta = colors.tint[3];
  rgb = rgb.map((c, j) => colors.tint[j] * ta + c * (1 - ta));
  // the light on the rim that faces it
  const th = P.matLightAngle * Math.PI / 180, face = Math.max(0, n[0] * Math.sin(th) - n[1] * Math.cos(th));
  const L = P.matLight * face * clamp01(1 - f / LIGHT_RIM);
  rgb = rgb.map((c, j) => mix(c, colors.ink[j], 0.5 * L));
  // the grain
  const gn = grainAt(Math.floor(x), Math.floor(y)) * P.matGrain;
  return rgb.map(c => clamp01(c + gn));
}
