// The matter in WebGL (10 · M3): one fragment shader evaluates the hole's
// field (topology/field.js, the same law the polygon projects) at every pixel
// and paints the matter's tint and its edge, anti-aliased by the field's own
// derivative (fwidth). It reads the four sides' profiles in the shared format
// ({ u0, u1, step, points }) from a float texture: it does not know which
// engine made them. No WebGL 2: createMatterGL returns null and the view keeps
// its SVG paint.

const VERT = `#version 300 es
in vec2 p;
void main() { gl_Position = vec4(p, 0.0, 1.0); }`;

const FRAG = `#version 300 es
precision highp float;
uniform sampler2D uProf;
uniform vec4 uRect;          // x0 y0 x1 y1, in the canvas's pixels (y down)
uniform float uR, uP, uH;
uniform float uU0[4], uStep[4];
uniform int uN[4];           // samples per side, 0 when the side has no profile
uniform vec4 uTint, uEdge;   // premultiplied
out vec4 o;
float depth(int s, float u) {
  int n = uN[s];
  if (n < 2) return 0.0;
  float x = (u - uU0[s]) / uStep[s], i = floor(x);
  if (i < 0.0 || i + 1.0 >= float(n)) return 0.0;
  float a = texelFetch(uProf, ivec2(int(i), s), 0).r, b = texelFetch(uProf, ivec2(int(i) + 1, s), 0).r;
  return mix(a, b, x - i);
}
void main() {
  vec2 q = vec2(gl_FragCoord.x, uH - gl_FragCoord.y);
  // each side's term, in its own frame (u along it, v into the frame): top, right, bottom, left
  float t[4];
  t[0] = depth(0, q.x - uRect.x) - (q.y - uRect.y);
  t[1] = depth(1, q.y - uRect.y) - (uRect.z - q.x);
  t[2] = depth(2, q.x - uRect.x) - (uRect.w - q.y);
  t[3] = depth(3, q.y - uRect.y) - (q.x - uRect.x);
  float a = -1e9, b = -1e9;
  for (int i = 0; i < 4; i++) { if (t[i] > a) { b = a; a = t[i]; } else if (t[i] > b) b = t[i]; }
  vec2 k = max(vec2(a, b) + uR, 0.0);
  float n = uP == 2.0 ? length(k) : pow(pow(k.x, uP) + pow(k.y, uP), 1.0 / uP);
  float f = n + min(a + uR, 0.0) - uR;
  float w = max(fwidth(f), 1e-4);
  float cover = clamp(0.5 + f / w, 0.0, 1.0);                 // the matter, f > 0
  float line = clamp(0.5 + (0.5 - abs(f)) / w, 0.0, 1.0);    // a one-pixel edge on f = 0
  vec4 c = uTint * cover;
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
  let prog;
  try {
    prog = gl.createProgram();
    gl.attachShader(prog, compile(gl, gl.VERTEX_SHADER, VERT));
    gl.attachShader(prog, compile(gl, gl.FRAGMENT_SHADER, FRAG));
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) || 'link');
  } catch { return null; }
  gl.useProgram(prog);
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const loc = gl.getAttribLocation(prog, 'p');
  gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  const U = n => gl.getUniformLocation(prog, n);
  const u = { prof: U('uProf'), rect: U('uRect'), r: U('uR'), p: U('uP'), h: U('uH'), u0: U('uU0'), step: U('uStep'), n: U('uN'), tint: U('uTint'), edge: U('uEdge') };
  let texW = 0;

  // frame: { w, h, R, r, p, sides: { top?, right?, bottom?, left? } shared profiles, tint, edge: [r, g, b, a] straight }
  function draw({ w, h, R, r, p, sides, tint, edge }) {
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
    gl.uniform1i(u.prof, 0);
    gl.uniform4f(u.rect, R.x0, R.y0, R.x1, R.y1);
    gl.uniform1f(u.r, Math.max(0, Math.min(r, (R.x1 - R.x0) / 2, (R.y1 - R.y0) / 2)));
    gl.uniform1f(u.p, p); gl.uniform1f(u.h, h);
    gl.uniform1fv(u.u0, u0); gl.uniform1fv(u.step, step); gl.uniform1iv(u.n, n);
    gl.uniform4fv(u.tint, pre(tint)); gl.uniform4fv(u.edge, pre(edge));
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  // the painted alpha at a canvas pixel (x, y down): the lab's QA reads it
  function probe(x, y) {
    const px = new Uint8Array(4);
    gl.readPixels(Math.floor(x), canvas.height - 1 - Math.floor(y), 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    return px[3] / 255;
  }
  return { draw, probe };
}

// a computed CSS colour as straight [r, g, b, a] in 0–1 (the rgb, rgba and srgb notations)
export function parseColor(s) {
  let m = s.match(/^rgba?\(([^)]+)\)/);
  if (m) { const [r, g, b, a = 1] = m[1].split(/[\s,/]+/).filter(Boolean).map(Number); return [r / 255, g / 255, b / 255, a]; }
  m = s.match(/^color\(srgb\s+([^)]+)\)/);
  if (m) { const [r, g, b, a = 1] = m[1].split(/[\s/]+/).filter(Boolean).map(Number); return [r, g, b, a]; }
  return [0, 0, 0, 0];
}
