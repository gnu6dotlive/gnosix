// The matter in WebGL (10 · M3): one fragment shader evaluates the hole's
// field (topology/field.js, the same law the polygon projects) at every pixel
// and paints the matter and its edge, anti-aliased by the field's own
// derivative (fwidth). Since M5 it composes the matter whole: the wallpaper
// seen through it, the tint, the rim's light, the grain, the glass, the law
// of render/material-law.js written a second time. It reads the four sides' profiles in the shared format
// ({ u0, u1, step, points }) from a float texture: it does not know which
// engine made them. No WebGL 2: createMatterGL returns null and the view keeps
// its SVG paint.

const VERT = `#version 300 es
in vec2 p;
void main() { gl_Position = vec4(p, 0.0, 1.0); }`;

// Two programs from one source: NORMAL 0 has no normal at all (the light and
// the glass off, the default), NORMAL 1 has it where a term reads it. A branch
// on a uniform is not enough: a software renderer (SwiftShader, headless
// Chrome) runs the four extra fields anyway, four times the frame.
const frag = normal => `#version 300 es
#define NORMAL ${normal ? 1 : 0}
precision highp float;
precision highp int;
uniform sampler2D uProf;
uniform vec4 uRect;          // x0 y0 x1 y1, in the canvas's pixels (y down)
uniform float uR, uP, uH, uW;
uniform float uU0[4], uStep[4];
uniform int uN[4];           // samples per side, 0 when the side has no profile
uniform vec4 uEdge;          // premultiplied
uniform vec4 uTint, uInk, uDot;   // straight; the tint's alpha is the opacity
uniform vec4 uWp[6];         // the wallpaper's six colours, straight
uniform float uBlur, uLight, uLightAngle, uGrain, uGlass;
out vec4 o;
float depth(int s, float u) {
  int n = uN[s];
  if (n < 2) return 0.0;
  float x = (u - uU0[s]) / uStep[s], i = floor(x);
  if (i < 0.0 || i + 1.0 >= float(n)) return 0.0;
  float a = texelFetch(uProf, ivec2(int(i), s), 0).r, b = texelFetch(uProf, ivec2(int(i) + 1, s), 0).r;
  return mix(a, b, x - i);
}
// the hole's field (topology/field.js): f < 0 in the hole, f > 0 in the matter
float field(vec2 q) {
  float t[4];
  t[0] = depth(0, q.x - uRect.x) - (q.y - uRect.y);
  t[1] = depth(1, q.y - uRect.y) - (uRect.z - q.x);
  t[2] = depth(2, q.x - uRect.x) - (uRect.w - q.y);
  t[3] = depth(3, q.y - uRect.y) - (q.x - uRect.x);
  float a = -1e9, b = -1e9;
  for (int i = 0; i < 4; i++) { if (t[i] > a) { b = a; a = t[i]; } else if (t[i] > b) b = t[i]; }
  vec2 k = max(vec2(a, b) + uR, 0.0);
  float n = uP == 2.0 ? length(k) : pow(pow(k.x, uP) + pow(k.y, uP), 1.0 / uP);
  return n + min(a + uR, 0.0) - uR;
}
// 10 · M5: the second writing of render/material-law.js, term for term
vec3 pool(vec3 under, vec2 q, vec2 at, vec2 size, float stop, vec4 c) {
  vec2 d = (q - at * vec2(uW, uH)) / (size * vec2(uW, uH));
  float a = c.a * (1.0 - clamp(length(d) / stop, 0.0, 1.0));
  return c.rgb * a + under * (1.0 - a);
}
vec3 wallpaper(vec2 q) {
  float th = radians(160.0), dx = sin(th), dy = -cos(th), L = abs(uW * dx) + abs(uH * dy);
  float t = clamp(((q.x - uW * 0.5) * dx + (q.y - uH * 0.5) * dy) / L + 0.5, 0.0, 1.0);
  vec3 rgb = t < 0.6 ? mix(uWp[3].rgb, uWp[4].rgb, t / 0.6) : mix(uWp[4].rgb, uWp[5].rgb, (t - 0.6) / 0.4);
  rgb = pool(rgb, q, vec2(0.55, 0.2), vec2(0.4, 0.4), 0.7, uWp[2]);
  rgb = pool(rgb, q, vec2(0.8, 0.7), vec2(0.5, 0.6), 0.65, uWp[1]);
  rgb = pool(rgb, q, vec2(0.18, 0.3), vec2(0.6, 0.7), 0.6, uWp[0]);
  vec2 cell = vec2(22.0, 26.0), m = mod(q, cell) - cell * 0.5;
  float sharp = 1.0 - clamp((length(m) - 1.4) / 0.2, 0.0, 1.0);
  float mean = 3.141592653589793 * 2.25 / (22.0 * 26.0);
  float da = uDot.a * mix(mean, sharp, clamp(1.0 - uBlur / 3.0, 0.0, 1.0));
  return uDot.rgb * da + rgb * (1.0 - da);
}
vec3 saturate3(vec3 c) {
  float s = 1.2;
  return clamp(vec3(
    (0.213 + 0.787 * s) * c.r + (0.715 - 0.715 * s) * c.g + (0.072 - 0.072 * s) * c.b,
    (0.213 - 0.213 * s) * c.r + (0.715 + 0.285 * s) * c.g + (0.072 - 0.072 * s) * c.b,
    (0.213 - 0.213 * s) * c.r + (0.715 - 0.715 * s) * c.g + (0.072 + 0.928 * s) * c.b), 0.0, 1.0);
}
uint pcg(uint v) {
  uint state = v * 747796405u + 2891336453u;
  uint word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
  return (word >> 22u) ^ word;
}
float grainAt(ivec2 p) { return float(pcg(uint(p.x) + pcg(uint(p.y)))) / 4294967295.0 * 2.0 - 1.0; }
void main() {
  vec2 q = vec2(gl_FragCoord.x, uH - gl_FragCoord.y);
  float f = field(q);
  float w = max(fwidth(f), 1e-4);
  float cover = clamp(0.5 + f / w, 0.0, 1.0);                 // the matter, f > 0
  float line = clamp(0.5 + (0.5 - abs(f)) / w, 0.0, 1.0);    // a one-pixel edge on f = 0
  vec4 c = vec4(0.0);
  if (cover > 0.0) {
    // the normal costs four more fields: only where a term reads it (the light
    // fades out by f = 8, the glass by f = 18; elsewhere both weigh exactly 0)
    vec2 n = vec2(0.0);
#if NORMAL
    if (f < 18.0) {
      vec2 g = vec2(field(q + vec2(1.0, 0.0)) - field(q - vec2(1.0, 0.0)), field(q + vec2(0.0, 1.0)) - field(q - vec2(0.0, 1.0))) * 0.5;
      float gn = length(g);
      n = gn > 1e-9 ? -g / gn : vec2(0.0);
    }
#endif
    float rim = clamp(1.0 - f / 18.0, 0.0, 1.0), gr = rim * rim * uGlass;
    vec3 rgb = saturate3(wallpaper(q + n * gr));
    rgb = uTint.rgb * uTint.a + rgb * (1.0 - uTint.a);
    float th = radians(uLightAngle), face = max(0.0, n.x * sin(th) - n.y * cos(th));
    rgb = mix(rgb, uInk.rgb, 0.5 * uLight * face * clamp(1.0 - f / 8.0, 0.0, 1.0));
    rgb = clamp(rgb + grainAt(ivec2(floor(q))) * uGrain, 0.0, 1.0);
    c = vec4(rgb * cover, cover);
  }
  vec4 e = uEdge * line;
  o = e + c * (1.0 - e.a);
}`;

function compile(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src); gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) || 'shader');
  return s;
}

const SIDE_INDEX = { top: 0, right: 1, bottom: 2, left: 3 };

export function createMatterGL(canvas) {
  const gl = canvas.getContext('webgl2', { premultipliedAlpha: true, preserveDrawingBuffer: true, antialias: false });
  if (!gl) return null;
  // one program per variant, the attribute bound to location 0 in both
  function build(normal) {
    const prog = gl.createProgram();
    gl.attachShader(prog, compile(gl, gl.VERTEX_SHADER, VERT));
    gl.attachShader(prog, compile(gl, gl.FRAGMENT_SHADER, frag(normal)));
    gl.bindAttribLocation(prog, 0, 'p');
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) || 'link');
    const U = n => gl.getUniformLocation(prog, n);
    return { prog, u: { prof: U('uProf'), rect: U('uRect'), r: U('uR'), p: U('uP'), h: U('uH'), w: U('uW'), u0: U('uU0'), step: U('uStep'), n: U('uN'), tint: U('uTint'), edge: U('uEdge'), ink: U('uInk'), dot: U('uDot'), wp: U('uWp'),
      blur: U('uBlur'), light: U('uLight'), lightAngle: U('uLightAngle'), grain: U('uGrain'), glass: U('uGlass') } };
  }
  let progs;
  try { progs = [build(false), build(true)]; } catch { return null; }
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  let texW = 0;

  // frame: { w, h, R, r, p, sides: { top?, right?, bottom?, left? } shared profiles };
  // colours (straight [r, g, b, a]): tint (alpha = opacity), edge, ink, dot, wp (six);
  // params: the material's (material-law.js MATERIAL_PARAMS, by key)
  function draw({ w, h, R, r, p, sides, tint, edge, ink, dot, wp, params = {} }) {
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    gl.viewport(0, 0, w, h);
    const width = Math.max(2, ...Object.values(sides).filter(Boolean).map(S => S.points.length));
    const data = new Float32Array(width * 4), u0 = [0, 0, 0, 0], step = [1, 1, 1, 1], n = [0, 0, 0, 0];
    for (const [name, S] of Object.entries(sides)) {
      if (!S || !(name in SIDE_INDEX)) continue;
      const i = SIDE_INDEX[name];
      data.set(S.points, i * width); u0[i] = S.u0; step[i] = S.step; n[i] = S.points.length;
    }
    gl.bindTexture(gl.TEXTURE_2D, tex);
    if (width !== texW) { gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, width, 4, 0, gl.RED, gl.FLOAT, data); texW = width; }
    else gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, width, 4, gl.RED, gl.FLOAT, data);
    const pre = c => [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
    const { prog, u } = progs[(params.matLight ?? 0) > 0 || (params.matGlass ?? 0) > 0 ? 1 : 0];
    gl.useProgram(prog);
    gl.uniform1i(u.prof, 0);
    gl.uniform4f(u.rect, R.x0, R.y0, R.x1, R.y1);
    gl.uniform1f(u.r, Math.max(0, Math.min(r, (R.x1 - R.x0) / 2, (R.y1 - R.y0) / 2)));
    gl.uniform1f(u.p, p); gl.uniform1f(u.h, h);
    gl.uniform1fv(u.u0, u0); gl.uniform1fv(u.step, step); gl.uniform1iv(u.n, n);
    gl.uniform1f(u.w, w);
    gl.uniform4fv(u.tint, tint); gl.uniform4fv(u.edge, pre(edge)); gl.uniform4fv(u.ink, ink); gl.uniform4fv(u.dot, dot);
    gl.uniform4fv(u.wp, wp.flat());
    gl.uniform1f(u.blur, params.matBlur ?? 22); gl.uniform1f(u.light, params.matLight ?? 0); gl.uniform1f(u.lightAngle, params.matLightAngle ?? 315);
    gl.uniform1f(u.grain, params.matGrain ?? 0); gl.uniform1f(u.glass, params.matGlass ?? 0);
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  // the painted alpha at a canvas pixel (x, y down): the lab's QA reads it
  function probe(x, y) {
    const px = new Uint8Array(4);
    gl.readPixels(Math.floor(x), canvas.height - 1 - Math.floor(y), 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    return px[3] / 255;
  }
  // the painted pixel, premultiplied, in 0–255 (M5's parity with the law)
  function pixel(x, y) {
    const px = new Uint8Array(4);
    gl.readPixels(Math.floor(x), canvas.height - 1 - Math.floor(y), 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    return [...px];
  }
  return { draw, probe, pixel };
}

// a computed CSS colour as straight [r, g, b, a] in 0–1 (the rgb, rgba and srgb notations)
export function parseColor(s) {
  let m = s.match(/^rgba?\(([^)]+)\)/);
  if (m) { const [r, g, b, a = 1] = m[1].split(/[\s,/]+/).filter(Boolean).map(Number); return [r / 255, g / 255, b / 255, a]; }
  m = s.match(/^color\(srgb\s+([^)]+)\)/);
  if (m) { const [r, g, b, a = 1] = m[1].split(/[\s/]+/).filter(Boolean).map(Number); return [r, g, b, a]; }
  return [0, 0, 0, 0];
}
