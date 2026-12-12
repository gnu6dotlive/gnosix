// The shell's material: one shape cut out of the screen.
//
// The hole the windows live in is a rounded rectangle whose four sides can each
// carry a profile H(u): how far the material reaches inward at u. The Deck's side
// carries the Deck (the inflated envelope of its cards) and its extrusions; the
// Bar's side carries the Bar's popovers.
//
// Deck envelope (decision Q1, P1): each card is a rotated rounded box; inflated by
// the margin m it stays a convex shape (the Minkowski sum of its inner rectangle and
// a disc of radius r + m). The Deck's top at u is the highest point of those shapes
// over u, joined smoothly; under it the material is a column down to the frame, with
// a concave fillet where it meets the frame. Every point of the contour is therefore
// at least m away from every card.

const clamp = (x, a, b) => Math.min(b, Math.max(a, x));

// ---------- one card ----------
// card: { u, v, a, b, r, th } — centre (u along the edge, v inward), half extents
// (a along its own width, b along its own height), corner radius, rotation (rad,
// counter-clockwise in the (u, v) plane).
function cardGeometry(card, m) {
  const r = Math.min(card.r, card.a, card.b);
  const R = r + m, ia = card.a - r, ib = card.b - r;
  const c = Math.cos(card.th), s = Math.sin(card.th);
  const P = (x, y) => [card.u + x * c - y * s, card.v + x * s + y * c];
  const corners = [P(-ia, -ib), P(ia, -ib), P(ia, ib), P(-ia, ib)];
  return { R, corners };
}

// The top of the inflated card over u, or -Infinity when u misses it.
export function inflatedTop(card, m, u) {
  const { R, corners } = cardGeometry(card, m);
  let top = -Infinity;
  for (const [cx, cy] of corners) {
    const d = u - cx;
    if (Math.abs(d) <= R) top = Math.max(top, cy + Math.sqrt(R * R - d * d));
  }
  // The inner rectangle's edges, pushed out by R along their outward normals.
  for (let i = 0; i < 4; i++) {
    const [px, py] = corners[i], [qx, qy] = corners[(i + 1) % 4];
    let nx = qy - py, ny = -(qx - px);
    const len = Math.hypot(nx, ny);
    if (len < 1e-9) continue;
    nx /= len; ny /= len;
    // Outward: away from the card's centre.
    const mx = (px + qx) / 2 - card.u, my = (py + qy) / 2 - card.v;
    if (nx * mx + ny * my < 0) { nx = -nx; ny = -ny; }
    const ax = px + nx * R, ay = py + ny * R, bx = qx + nx * R, by = qy + ny * R;
    const lo = Math.min(ax, bx), hi = Math.max(ax, bx);
    if (u < lo - 1e-9 || u > hi + 1e-9 || Math.abs(bx - ax) < 1e-9) continue;
    top = Math.max(top, ay + (by - ay) * (u - ax) / (bx - ax));
  }
  // Inside the inner rectangle's own span (a thin card rotated steeply) the top is
  // covered by the circles and the edges above; nothing else to add.
  return top;
}

export function inflatedSpan(card, m) {
  const { R, corners } = cardGeometry(card, m);
  return [Math.min(...corners.map(p => p[0])) - R, Math.max(...corners.map(p => p[0])) + R];
}

// Signed distance from (x, y) to the card's rounded box (negative inside).
export function cardDistance(card, x, y) {
  const r = Math.min(card.r, card.a, card.b);
  const c = Math.cos(-card.th), s = Math.sin(-card.th);
  const dx = x - card.u, dy = y - card.v;
  const lx = Math.abs(dx * c - dy * s) - (card.a - r), ly = Math.abs(dx * s + dy * c) - (card.b - r);
  const ox = Math.max(lx, 0), oy = Math.max(ly, 0);
  return Math.hypot(ox, oy) + Math.min(Math.max(lx, ly), 0) - r;
}

// Polynomial smooth maximum: never below max(a, b), so the margin still holds.
export function smax(a, b, k) {
  if (!(k > 0)) return Math.max(a, b);
  if (a === -Infinity) return b;
  if (b === -Infinity) return a;
  const h = Math.max(k - Math.abs(a - b), 0) / k;
  return Math.max(a, b) + h * h * k * 0.25;
}

// ---------- extrusions (name tab, sheet, panel, discard, Bar popovers) ----------
// A flat-topped block [a, b] reaching `top`, its top corners rounded by rc and its
// feet joined to `base(u)` by concave fillets of radius rf.
export function block(f, u, base) {
  const din = Math.min(u - f.a, f.b - u);
  if (din >= 0) {
    let h = f.top;
    const rc = Math.max(0, Math.min(f.rc, (h - base(u)) * 0.5, (f.b - f.a) / 2));
    if (din < rc) h = h - rc + Math.sqrt(rc * rc - (rc - din) ** 2);
    return h;
  }
  const d = -din, b0 = base(u), rr = Math.max(0, Math.min(f.rf, (f.top - b0) * 0.5));
  if (d < rr) return b0 + rr - Math.sqrt(rr * rr - (rr - d) ** 2);
  return -Infinity;
}

// ---------- the Deck's profile ----------
// cards: inflatable boxes; opts: { m, k (smoothing), fillet, drop (hide offset) };
// blocks: extrusions on top of the Deck.
export function deckProfile(cards, opts, blocks = []) {
  const m = opts.m, k = opts.k ?? 0, fillet = opts.fillet ?? 0, drop = opts.drop ?? 0;
  const spans = cards.map(c => inflatedSpan(c, m));
  const lo = spans.length ? Math.min(...spans.map(s => s[0])) : 0;
  const hi = spans.length ? Math.max(...spans.map(s => s[1])) : 0;
  const column = u => {
    if (!cards.length || u < lo || u > hi) return -Infinity;
    let h = -Infinity;
    for (let i = 0; i < cards.length; i++) {
      if (u < spans[i][0] || u > spans[i][1]) continue;
      h = smax(h, inflatedTop(cards[i], m, u), k);
    }
    // Between two inflated cards that do not meet (a wide gap), keep the column
    // continuous at the lower of their tops rather than dropping to the frame.
    if (h === -Infinity) {
      let left = -Infinity, right = -Infinity;
      for (let i = 0; i < cards.length; i++) {
        if (spans[i][1] < u) left = Math.max(left, inflatedTop(cards[i], m, spans[i][1] - 1e-6) );
        if (spans[i][0] > u) right = Math.max(right, inflatedTop(cards[i], m, spans[i][0] + 1e-6));
      }
      h = Math.min(left, right);
      if (!isFinite(h)) h = Math.max(left, right);
    }
    return h;
  };
  const edgeL = cards.length ? column(lo + 1e-6) : 0, edgeR = cards.length ? column(hi - 1e-6) : 0;
  const body = u => {
    const c = column(u);
    if (c > -Infinity) return c - drop;
    // concave fillets at the feet
    const d = u < lo ? lo - u : u - hi, wall = (u < lo ? edgeL : edgeR) - drop;
    const rr = Math.max(0, Math.min(fillet, wall * 0.5));
    if (d < rr) return rr - Math.sqrt(rr * rr - (rr - d) ** 2);
    return -Infinity;
  };
  const base = u => Math.max(0, body(u));
  const H = u => {
    let h = Math.max(0, body(u));
    for (const f of blocks) h = Math.max(h, block({ ...f, top: f.top - drop }, u, base));
    return h;
  };
  let a = lo - fillet - 2, b = hi + fillet + 2;
  for (const f of blocks) { a = Math.min(a, f.a - (f.rf ?? 0) - 2); b = Math.max(b, f.b + (f.rf ?? 0) + 2); }
  return { H, base, lo: a, hi: b, deckLo: lo, deckHi: hi };
}

// A side carrying only blocks (the Bar's popovers).
export function blocksProfile(blocks) {
  if (!blocks.length) return null;
  const zero = () => 0;
  const H = u => { let h = 0; for (const f of blocks) h = Math.max(h, block(f, u, zero)); return h; };
  return { H, lo: Math.min(...blocks.map(f => f.a - f.rf - 2)), hi: Math.max(...blocks.map(f => f.b + f.rf + 2)) };
}

// ---------- the hole ----------
// R: the rectangle left free by the frame and the Bar; r: its corner radius.
// Each side's natural coordinate u runs left→right (top, bottom) or top→bottom
// (left, right) from R's corner, as the Deck's own row does.
export function sideFrame(R, side) {
  if (side === 'bottom') return { o: [R.x0, R.y1], t: [1, 0], n: [0, -1], len: R.x1 - R.x0 };
  if (side === 'top') return { o: [R.x0, R.y0], t: [1, 0], n: [0, 1], len: R.x1 - R.x0 };
  if (side === 'left') return { o: [R.x0, R.y0], t: [0, 1], n: [1, 0], len: R.y1 - R.y0 };
  return { o: [R.x1, R.y0], t: [0, 1], n: [-1, 0], len: R.y1 - R.y0 };
}
export const toScreen = (F, u, v) => [F.o[0] + F.t[0] * u + F.n[0] * v, F.o[1] + F.t[1] * u + F.n[1] * v];
export const toSide = (F, x, y) => {
  const dx = x - F.o[0], dy = y - F.o[1];
  return [dx * F.t[0] + dy * F.t[1], dx * F.n[0] + dy * F.n[1]];
};
// Screen rotation (degrees, CSS) of a box turned by th in the side's (u, v) plane.
export function screenRotation(F, th) {
  const map = (du, dv) => [F.t[0] * du + F.n[0] * dv, F.t[1] * du + F.n[1] * dv];
  const [x1, y1] = map(Math.cos(th), Math.sin(th)), [x0, y0] = map(1, 0);
  return (Math.atan2(y1, x1) - Math.atan2(y0, x0)) * 180 / Math.PI;
}

// The hole as a closed list of screen points (clockwise on screen), each side
// sampled every `step` px where its profile lives. Its corners are Lamé curves
// of exponent `corner`: 2 a circle, more a continuous corner (field.js holds
// the same law for the paint).
export function holePoints(R, r, profiles, step = 1.5, corner = 2) {
  r = clamp(r, 0, Math.min(R.x1 - R.x0, R.y1 - R.y0) / 2);
  const pts = [];
  // A profile may be flush with a corner: a block that runs into the corner at
  // depth flushA (its u = 0 end) or flushB (its u = len end). The corner's arc then
  // moves inward by that depth, and the neighbouring side starts after it: the
  // block meets the frame's other side squarely, with no rounding and no fillet.
  const dep = (name, end) => { const P = profiles[name]; return P ? Math.max(0, (end ? P.flushB : P.flushA) || 0) : 0; };
  const range = {
    top: [r + dep('left', 0), r + dep('right', 0)],
    right: [r + dep('top', 1), r + dep('bottom', 1)],
    bottom: [r + dep('left', 1), r + dep('right', 1)],
    left: [r + dep('top', 0), r + dep('bottom', 0)],
  };
  const side = (name, forward) => {
    const F = sideFrame(R, name), P = profiles[name];
    const a = range[name][0], b = F.len - range[name][1];
    const us = [];
    if (P) {
      const lo = clamp(P.lo, a, b), hi = clamp(P.hi, a, b);
      us.push(a);
      for (let u = lo; u <= hi; u += step) us.push(u);
      us.push(hi, b);
    } else us.push(a, b);
    if (!forward) us.reverse();
    for (const u of us) pts.push(toScreen(F, u, P ? P.H(u) : 0));
  };
  const lame = x => Math.sign(x) * Math.abs(x) ** (2 / corner);
  const arc = (cx, cy, a0, a1) => {
    const n = corner === 2 ? 8 : 16;
    for (let i = 1; i < n; i++) {
      const t = (a0 + (a1 - a0) * i / n) * Math.PI / 180;
      pts.push([cx + r * lame(Math.cos(t)), cy + r * lame(Math.sin(t))]);
    }
  };
  side('top', true); arc(R.x1 - r - dep('right', 0), R.y0 + r + dep('top', 1), 270, 360);
  side('right', true); arc(R.x1 - r - dep('right', 1), R.y1 - r - dep('bottom', 1), 0, 90);
  side('bottom', false); arc(R.x0 + r + dep('left', 1), R.y1 - r - dep('bottom', 0), 90, 180);
  side('left', false); arc(R.x0 + r + dep('left', 0), R.y0 + r + dep('top', 0), 180, 270);
  return pts;
}

// The material's clip: the screen's rectangle, then the hole counter-clockwise, so
// it is a hole under either fill rule.
export function materialPath(W, H, holePts) {
  const p = holePts.slice().reverse().map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`);
  return `M0 0 H${W} V${H} H0 Z M${p.join(' L')} Z`;
}
export function holeOutline(holePts) {
  return 'M' + holePts.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join(' L') + ' Z';
}
