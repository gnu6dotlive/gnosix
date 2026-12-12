// in.gnu6 src/topology/matter.ts at bc7b91d3342c67b13034994dd263dafff5e66670, types stripped, imports to siblings. Do not edit: re-vendor (tools/vendor-in-gnu6.mjs).
                                             
                                                   

/**
 * The matter: a frame whose inner edge is cut by what touches it.
 *
 * Each side of the frame is one dimension: how deep the material runs at each
 * point of that edge. A side is sampled from the boxes that rest against it
 * (its contributors), then regularized by morphology: closed by the fillet,
 * so valleys narrower than the fillet's disk fill in, then opened by the round,
 * so peaks narrower than the round's disk lose their corners. The hole is the
 * free space the four profiles leave; content lives in it.
 *
 * Donor: the gnu6.live shell prototype (`public/gnu6/shell/matter/`), receipt in
 * `docs/provenance/donor-gnu6-live-shell-matter-cf2bc73.md`. The donor's
 * regularity gate re-regularized with zero radii, which is the identity; here the
 * gate re-applies the same radii.
 */

export const MATTER_STEP = 1.5;
const PROBES = [-0.5, -0.25, 0, 0.25, 0.5]         ;

                                                             
export const MATTER_SIDES                        = ["top", "right", "bottom", "left"];

/**
 * Chrome resting against a side: it spans [u0, u1] along the side and reaches
 * `edge` into the frame. MATTER-02: `round` rounds its two far corners (the
 * shape's own, margin included); without it the box is square, as in v1.
 */
                                    
             
             
               
                 
 

/**
 * MATTER-02: a card near a side — a rounded box of half extents `a` (along its
 * own width) and `b`, corner radius `r`, centred at (u, v) in the side's frame
 * (u along the side, v into the frame) and turned by `th` radians. Its matter is
 * the card inflated by the margin: a convex shape every point of which is the
 * margin away from the card, so the contour keeps that distance all around, not
 * only straight across.
 */
                             
               
            
            
            
            
            
             
 

                                                         

const isCard = (piece             )                      => (piece              ).kind === "card";

                                 
                                                                       
                 
                                                                      
                 
                                                                 
                
     
                                                                             
                                                                         
     
                 
     
                                                                             
                                                                               
     
                    
 

                              
             
             
               
                   
 

// ── MATTER-02: the pieces' depths ─────────────────────────────────────────────

/** A rounded box's depth at u: `top` flat, its far corners rounded by `round`. */
function boxDepth(u0        , u1        , top        , round        , u        )         {
  const inside = Math.min(u - u0, u1 - u);
  if (inside < 0) return Number.NEGATIVE_INFINITY;
  const r = Math.max(0, Math.min(round, (u1 - u0) / 2, top));
  if (inside >= r) return top;
  return top - r + Math.sqrt(r * r - (r - inside) ** 2);
}

function cardGeometry(card            , inflate        ) {
  const r = Math.min(card.r, card.a, card.b);
  const reach = r + inflate;
  const ia = card.a - r;
  const ib = card.b - r;
  const c = Math.cos(card.th);
  const s = Math.sin(card.th);
  const at = (x        , y        )                   => [
    card.u + x * c - y * s,
    card.v + x * s + y * c,
  ];
  return { reach, corners: [at(-ia, -ib), at(ia, -ib), at(ia, ib), at(-ia, ib)] };
}

/** The span [lo, hi] a card inflated by `inflate` covers along its side. */
export function cardSpan(card            , inflate        )                   {
  const { reach, corners } = cardGeometry(card, inflate);
  const us = corners.map((p) => p[0]);
  return [Math.min(...us) - reach, Math.max(...us) + reach];
}

/**
 * The top of a card inflated by `inflate` over u (the Minkowski sum of its inner
 * rectangle and a disk of radius r + inflate), or −∞ where u misses it.
 */
export function cardTop(card            , inflate        , u        )         {
  const { reach, corners } = cardGeometry(card, inflate);
  let top = Number.NEGATIVE_INFINITY;
  for (const [cx, cy] of corners) {
    const d = u - cx;
    if (Math.abs(d) <= reach) top = Math.max(top, cy + Math.sqrt(reach * reach - d * d));
  }
  for (let i = 0; i < 4; i += 1) {
    const [px, py] = corners[i]                    ;
    const [qx, qy] = corners[(i + 1) % 4]                    ;
    let nx = qy - py;
    let ny = -(qx - px);
    const length = Math.hypot(nx, ny);
    if (length < 1e-9) continue;
    nx /= length;
    ny /= length;
    if (nx * ((px + qx) / 2 - card.u) + ny * ((py + qy) / 2 - card.v) < 0) {
      nx = -nx;
      ny = -ny;
    }
    const ax = px + nx * reach;
    const ay = py + ny * reach;
    const bx = qx + nx * reach;
    const by = qy + ny * reach;
    if (Math.abs(bx - ax) < 1e-9 || u < Math.min(ax, bx) - 1e-9 || u > Math.max(ax, bx) + 1e-9)
      continue;
    top = Math.max(top, ay + ((by - ay) * (u - ax)) / (bx - ax));
  }
  return top;
}

/** Where a piece rests along its side. */
export function pieceSpan(piece             , margin        )                   {
  return isCard(piece) ? cardSpan(piece, margin) : [piece.u0, piece.u1];
}

/** How deep a piece's matter runs at u (margin included), or −∞ where it is not. */
export function pieceDepth(piece             , margin        , u        )         {
  if (isCard(piece)) return cardTop(piece, margin, u);
  if (u < piece.u0 || u > piece.u1) return Number.NEGATIVE_INFINITY;
  const top = margin + Math.max(0, piece.edge);
  return piece.round ? boxDepth(piece.u0, piece.u1, top, piece.round, u) : top;
}

// A piece with its span along the side, computed once per side: a probe outside
// the span (a hair's slack for the card's edge tolerance) skips the piece, which
// would give −∞ there anyway. Same depths, a fraction of the work.
                        
                     
             
             
 
const SPAN_SLACK = 1e-6;

const depthAt = (pieces                         , u        , margin        , bezel = margin) => {
  let depth = bezel;
  for (const { piece, lo, hi } of pieces) {
    if (u < lo || u > hi) continue;
    const value = pieceDepth(piece, margin, u);
    if (value > depth) depth = value;
  }
  return depth;
};

/**
 * Sample one side. Five probes per cell keep the sampled profile at or outside
 * the true one: a contributor's end between two samples is never missed.
 */
export function sampleSide(
  contributors                        ,
  span                            ,
  margin        ,
  step = MATTER_STEP,
  bezel = margin,
)              {
  const { u0, u1 } = span;
  const length = u1 - u0;
  if (!(length > 0)) throw new RangeError("a side needs a positive span");
  const cells = Math.max(1, Math.ceil(length / step));
  const pieces = contributors.map((piece)               => {
    const [lo, hi] = pieceSpan(piece, margin);
    return { piece, lo: lo - SPAN_SLACK, hi: hi + SPAN_SLACK };
  });
  const points = new Array        (cells + 1);
  for (let index = 0; index <= cells; index += 1) {
    const u = u0 + (length * index) / cells;
    let depth = 0;
    for (const probe of PROBES)
      depth = Math.max(depth, depthAt(pieces, u + probe, margin, bezel));
    points[index] = depth;
  }
  return { u0, u1, step: length / cells, points };
}

// A disk of radius r, restricted to one dimension, lifts a profile by the chord
// sqrt(r² - d²) at distance d. Dilating then eroding by it closes every valley
// narrower than the disk; eroding then dilating opens every peak narrower.
function morph(points                   , radius        , step        , sign        )           {
  const reach = Math.round(radius / step);
  if (reach < 1) return points.slice();
  const last = points.length - 1;
  return points.map((_, index) => {
    let best = sign > 0 ? Number.NEGATIVE_INFINITY : Number.POSITIVE_INFINITY;
    for (
      let other = Math.max(0, index - reach);
      other <= Math.min(last, index + reach);
      other += 1
    ) {
      const distance = (other - index) * step;
      const lift = Math.sqrt(Math.max(0, radius * radius - distance * distance));
      const value = (points[other]          ) + sign * lift;
      best = sign > 0 ? Math.max(best, value) : Math.min(best, value);
    }
    return best;
  });
}

export const closeProfile = (points                   , radius        , step        ) =>
  morph(morph(points, radius, step, 1), radius, step, -1);

export const openProfile = (points                   , radius        , step        ) =>
  morph(morph(points, radius, step, -1), radius, step, 1);

/**
 * Closing by the fillet, then opening by the round: the matter's own shape. A
 * depth never runs backwards. MATTER-02: with `keepRaw`, never below the
 * sampled side either (the opening may only shave sampling error off a piece
 * that is already round at the round's radius).
 */
export function regularize(
  points                   ,
  {
    fillet,
    round,
    step,
    keepRaw = false,
  }                                                                    ,
)           {
  return openProfile(closeProfile(points, fillet, step), round, step).map((value, index) =>
    Math.max(0, keepRaw ? Math.max(value, points[index]          ) : value),
  );
}

export function sideProfile(
  contributors                        ,
  span                            ,
  settings                ,
)              {
  const sampled = sampleSide(
    contributors,
    span,
    settings.margin,
    MATTER_STEP,
    settings.bezel ?? settings.margin,
  );
  return { ...sampled, points: regularize(sampled.points, { ...settings, step: sampled.step }) };
}

/** Depth of a profile at u, linear between samples, clamped at the ends. */
export function depthAlong(profile                         , u        )         {
  if (!profile || profile.points.length === 0) return 0;
  const last = profile.points.length - 1;
  const index = (u - profile.u0) / profile.step;
  const low = Math.max(0, Math.min(last, Math.floor(index)));
  const high = Math.min(last, low + 1);
  const t = Math.max(0, Math.min(1, index - low));
  return (profile.points[low]          ) * (1 - t) + (profile.points[high]          ) * t;
}

/**
 * Which boxes hold which side. A box flush with two sides belongs to the one it
 * is thinnest against; a box touching no side is content, not chrome.
 */
export function assignContributors(
  width        ,
  height        ,
  boxes                 ,
  tolerance = 1,
)                                          {
  const bySide                                          = {
    top: [],
    right: [],
    bottom: [],
    left: [],
  };
  for (const box of boxes) {
    const candidates                         = [];
    if (box.minY <= tolerance) candidates.push(["top", box.maxY]);
    if (box.maxY >= height - tolerance) candidates.push(["bottom", height - box.minY]);
    if (box.minX <= tolerance) candidates.push(["left", box.maxX]);
    if (box.maxX >= width - tolerance) candidates.push(["right", width - box.minX]);
    if (candidates.length === 0) continue;
    candidates.sort((a, b) => a[1] - b[1]);
    const [side, edge] = candidates[0]                        ;
    const horizontal = side === "top" || side === "bottom";
    bySide[side].push({
      u0: horizontal ? box.minX : box.minY,
      u1: horizontal ? box.maxX : box.maxY,
      edge,
    });
  }
  return bySide;
}

                              
                
                 
                                   
                 
                           
                                                                                                                                 
                                                           
 

                              
                                         
                                                                          
               
 

const spanOf = (side            , width        , height        ) =>
  side === "top" || side === "bottom" ? width : height;

export function solveSides(frame             )                                  {
  const sides = {}                                   ;
  for (const side of MATTER_SIDES)
    sides[side] = sideProfile(
      frame.contributors[side],
      { u0: 0, u1: spanOf(side, frame.width, frame.height) },
      frame.settings,
    );
  return sides;
}

/**
 * The hole, as a field: negative inside, positive in the matter, zero on the edge.
 *
 * Each side says how far its matter reaches at this point along it; the two
 * sides that reach farthest meet in a rounded intersection of radius `radius`,
 * so the frame's corners, and every place where two sides' chrome meet, are
 * round by the same law. This is the shape of record: a polygon is one
 * projection of it, a fragment shader evaluating it per pixel is another.
 */
export function holeField(
  sides                                 ,
  width        ,
  height        ,
  radius        ,
  x        ,
  y        ,
)         {
  return combineSides(
    depthAlong(sides.top, x) - y,
    y - (height - depthAlong(sides.bottom, x)),
    depthAlong(sides.left, y) - x,
    x - (width - depthAlong(sides.right, y)),
    radius,
  );
}

/** The rounded intersection of the two sides reaching farthest; each argument is positive in its matter. */
export function combineSides(
  top        ,
  bottom        ,
  left        ,
  right        ,
  radius        ,
)         {
  let a = top;
  let b = bottom;
  if (b > a) {
    a = bottom;
    b = top;
  }
  if (left > a) {
    b = a;
    a = left;
  } else if (left > b) b = left;
  if (right > a) {
    b = a;
    a = right;
  } else if (right > b) b = right;
  const r = radius > 0 ? radius : 0;
  const qa = a + r;
  const qb = b + r;
  const pa = qa > 0 ? qa : 0;
  const pb = qb > 0 ? qb : 0;
  return Math.sqrt(pa * pa + pb * pb) + Math.min(qa, 0) - r;
}

/**
 * Trace the zero set of the hole's field on a grid of `step`, by marching
 * squares, into closed loops (counter-clockwise on screen, y down). Nodes deeper inside than
 * every side's matter are known to be inside and are not evaluated.
 */
export function traceHole(
  sides                                 ,
  width        ,
  height        ,
  radius        ,
  step = MATTER_STEP,
)           {
  const nx = Math.max(1, Math.ceil(width / step));
  const ny = Math.max(1, Math.ceil(height / step));
  const sx = width / nx;
  const sy = height / ny;
  const deep = (side            ) =>
    Math.max(0, ...sides[side].points) + radius + 2 * Math.max(sx, sy);
  const band = {
    top: deep("top"),
    bottom: deep("bottom"),
    left: deep("left"),
    right: deep("right"),
  };
  const dTop = new Float64Array(nx + 1);
  const dBottom = new Float64Array(nx + 1);
  for (let i = 0; i <= nx; i += 1) {
    dTop[i] = depthAlong(sides.top, i * sx);
    dBottom[i] = height - depthAlong(sides.bottom, i * sx);
  }
  const dLeft = new Float64Array(ny + 1);
  const dRight = new Float64Array(ny + 1);
  for (let j = 0; j <= ny; j += 1) {
    dLeft[j] = depthAlong(sides.left, j * sy);
    dRight[j] = width - depthAlong(sides.right, j * sy);
  }
  const field = new Float64Array((nx + 1) * (ny + 1));
  for (let j = 0; j <= ny; j += 1) {
    const y = j * sy;
    const rowNear = y < band.top || y > height - band.bottom;
    const left = dLeft[j]          ;
    const right = dRight[j]          ;
    for (let i = 0; i <= nx; i += 1) {
      const x = i * sx;
      const index = j * (nx + 1) + i;
      if (!rowNear && x >= band.left && x <= width - band.right) {
        field[index] = -1;
        continue;
      }
      const value = combineSides(
        (dTop[i]          ) - y,
        y - (dBottom[i]          ),
        left - x,
        x - right,
        radius,
      );
      // the frame's own border is matter: the field is closed there
      field[index] = i === 0 || j === 0 || i === nx || j === ny ? Math.max(1e-6, value) : value;
    }
  }
  const at = (i        , j        ) => field[j * (nx + 1) + i]          ;
  // edge ids: horizontal edge (i,j)-(i+1,j) = 2*(j*(nx+1)+i), vertical (i,j)-(i,j+1) = +1
  const hEdge = (i        , j        ) => 2 * (j * (nx + 1) + i);
  const vEdge = (i        , j        ) => 2 * (j * (nx + 1) + i) + 1;
  const point = (edge        )       => {
    const node = Math.floor(edge / 2);
    const i = node % (nx + 1);
    const j = Math.floor(node / (nx + 1));
    const f0 = at(i, j);
    if (edge % 2 === 1) {
      const f1 = at(i, j + 1);
      const t = f0 / (f0 - f1);
      return { x: i * sx, y: (j + t) * sy };
    }
    const f1 = at(i + 1, j);
    const t = f0 / (f0 - f1);
    return { x: (i + t) * sx, y: j * sy };
  };
  // next[from] = to: every segment keeps the inside on its left, so loops run counter-clockwise on screen
  const next = new Map                ();
  // the zero set lives in the band: interior cells are all inside and are skipped
  const iLeft = Math.min(nx, Math.ceil(band.left / sx) + 1);
  const iRight = Math.max(0, Math.floor((width - band.right) / sx) - 1);
  for (let j = 0; j < ny; j += 1) {
    const rowNear = j * sy < band.top + sy || (j + 1) * sy > height - band.bottom - sy;
    for (let i = 0; i < nx; i += 1) {
      if (!rowNear && i === iLeft && iRight > iLeft) i = iRight;
      const a = at(i, j) < 0 ? 1 : 0; // top-left
      const b = at(i + 1, j) < 0 ? 1 : 0; // top-right
      const c = at(i + 1, j + 1) < 0 ? 1 : 0; // bottom-right
      const d = at(i, j + 1) < 0 ? 1 : 0; // bottom-left
      const code = a * 8 + b * 4 + c * 2 + d;
      if (code === 0 || code === 15) continue;
      const T = hEdge(i, j);
      const R = vEdge(i + 1, j);
      const B = hEdge(i, j + 1);
      const L = vEdge(i, j);
      const centre = (at(i, j) + at(i + 1, j) + at(i + 1, j + 1) + at(i, j + 1)) / 4 < 0;
      const link = (from        , to        ) => next.set(from, to);
      switch (code) {
        case 8:
          link(L, T);
          break;
        case 4:
          link(T, R);
          break;
        case 2:
          link(R, B);
          break;
        case 1:
          link(B, L);
          break;
        case 12:
          link(L, R);
          break;
        case 6:
          link(T, B);
          break;
        case 3:
          link(R, L);
          break;
        case 9:
          link(B, T);
          break;
        case 14:
          link(L, B);
          break;
        case 13:
          link(B, R);
          break;
        case 11:
          link(R, T);
          break;
        case 7:
          link(T, L);
          break;
        case 10:
          if (centre) {
            link(L, B);
            link(R, T);
          } else {
            link(L, T);
            link(R, B);
          }
          break;
        case 5:
          if (centre) {
            link(T, L);
            link(B, R);
          } else {
            link(T, R);
            link(B, L);
          }
          break;
      }
    }
  }
  const loops           = [];
  const seen = new Set        ();
  for (const startEdge of next.keys()) {
    if (seen.has(startEdge)) continue;
    const loop         = [];
    let edge                     = startEdge;
    while (edge !== undefined && !seen.has(edge)) {
      seen.add(edge);
      loop.push(point(edge));
      edge = next.get(edge);
    }
    if (loop.length >= 3) loops.push(loop);
  }
  return loops;
}

const loopArea = (loop                 ) => {
  let twice = 0;
  for (let i = 0; i < loop.length; i += 1) {
    const p = loop[i]        ;
    const q = loop[(i + 1) % loop.length]        ;
    twice += p.x * q.y - q.x * p.y;
  }
  return Math.abs(twice / 2);
};

/**
 * The matter's shape: the four regularized sides, the hole (the largest free
 * region), and the pockets — free space two chromes enclose near a corner,
 * unreachable from the hole. Pockets are matter (operator decision 2026-12-11,
 * QUESTLOG MATTER-01): nothing can be placed there, so content in a pocket
 * escapes the hole, and a projection draws only the hole.
 */
export function solveMatter(frame             )                                      {
  const sides = solveSides(frame);
  const loops = traceHole(sides, frame.width, frame.height, frame.radius)
    .map((loop) => ({ loop, area: loopArea(loop) }))
    .sort((p, q) => q.area - p.area)
    .map(({ loop }) => loop);
  return { sides, hole: loops[0] ?? [], pockets: loops.slice(1) };
}

/** Even-odd point in polygon: the hole is not convex, bounds are not enough. */
export function insidePolygon(polygon                 , x        , y        )          {
  let hit = false;
  for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i, i += 1) {
    const a = polygon[i]        ;
    const b = polygon[j]        ;
    if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) hit = !hit;
  }
  return hit;
}

/** Does the hole hold the box, corners and centre, `pad` away? */
export function holeHolds(hole                 , box      , pad = 0)          {
  const probes                     = [
    [box.minX - pad, box.minY - pad],
    [box.maxX + pad, box.minY - pad],
    [box.minX - pad, box.maxY + pad],
    [box.maxX + pad, box.maxY + pad],
    [(box.minX + box.maxX) / 2, (box.minY + box.maxY) / 2],
  ];
  return probes.every(([x, y]) => insidePolygon(hole, x, y));
}

// ── the oracle ───────────────────────────────────────────────────────────────

                       
                            
              
                   
                    
                          
                    
                      

                                  
                 
                    
                 
 

const segmentsCross = (a      , b      , c      , d      ) => {
  const orient = (p      , q      , r      ) =>
    (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
  const o1 = orient(a, b, c);
  const o2 = orient(a, b, d);
  const o3 = orient(c, d, a);
  const o4 = orient(c, d, b);
  return o1 * o2 < 0 && o3 * o4 < 0;
};

/**
 * Proper crossings only: shared vertices and collinear touching runs are not
 * crossings. Segments are bucketed on a grid, so only neighbours are compared.
 */
export function selfIntersections(polygon                 , limit = 1, cell = 8)         {
  const n = polygon.length;
  if (n < 4) return 0;
  const buckets = new Map                  ();
  for (let i = 0; i < n; i += 1) {
    const a = polygon[i]        ;
    const b = polygon[(i + 1) % n]        ;
    const x0 = Math.floor(Math.min(a.x, b.x) / cell);
    const x1 = Math.floor(Math.max(a.x, b.x) / cell);
    const y0 = Math.floor(Math.min(a.y, b.y) / cell);
    const y1 = Math.floor(Math.max(a.y, b.y) / cell);
    for (let gx = x0; gx <= x1; gx += 1)
      for (let gy = y0; gy <= y1; gy += 1) {
        const key = `${gx},${gy}`;
        const list = buckets.get(key);
        if (list) list.push(i);
        else buckets.set(key, [i]);
      }
  }
  let found = 0;
  const tested = new Set        ();
  for (const list of buckets.values())
    for (let p = 0; p < list.length; p += 1)
      for (let q = p + 1; q < list.length; q += 1) {
        const i = Math.min(list[p]          , list[q]          );
        const j = Math.max(list[p]          , list[q]          );
        if (j - i < 2 || (i === 0 && j === n - 1)) continue;
        const pair = i * n + j;
        if (tested.has(pair)) continue;
        tested.add(pair);
        const a = polygon[i]        ;
        const b = polygon[(i + 1) % n]        ;
        const c = polygon[j]        ;
        const d = polygon[(j + 1) % n]        ;
        if (segmentsCross(a, b, c, d) && ++found >= limit) return found;
      }
  return found;
}

/**
 * Check a solved matter against its frame. Laws, per side:
 * - NON_FINITE_OR_NEGATIVE: a depth is a finite, non-negative number;
 * - UNSTABLE: regularizing again with the same radii moves no sample by a step;
 * - MISSED_CHROME: away from its rounded ends, a contributor keeps margin + edge (MATTER-02: a
 *   card, a rounded box or a side that keeps its raw samples, its own depth at every sample);
 * - PHANTOM_MATTER: farther than the fillet from every contributor, the side is the bare bezel;
 * and for the whole: the hole lies on its field, does not cross itself, and holds the given content.
 */
export function checkMatter(
  frame             ,
  shape             ,
  content                  = [],
)                    {
  const violations                    = [];
  const { margin, fillet, round } = frame.settings;
  for (const side of MATTER_SIDES) {
    const profile = shape.sides[side];
    const { points, step, u0 } = profile;
    if (points.some((value) => !Number.isFinite(value) || value < 0))
      violations.push({
        law: "NON_FINITE_OR_NEGATIVE",
        side,
        detail: "a depth is not a finite non-negative number",
      });

    const again = regularize(points, {
      fillet,
      round,
      step,
      keepRaw: frame.settings.keepRaw === true,
    });
    const moved = points.reduce(
      (worst, value, index) => Math.max(worst, Math.abs(value - (again[index]          ))),
      0,
    );
    if (moved >= step)
      violations.push({
        law: "UNSTABLE",
        side,
        detail: `moved ${moved.toFixed(2)} on a second pass`,
      });

    const contributors = frame.contributors[side];
    const corner = Math.round(round / step);
    const keepRaw = frame.settings.keepRaw === true;
    for (const contributor of contributors) {
      // MATTER-02: a card, a rounded box, or any piece of a side that keeps its
      // raw samples is held to its own depth at every sample (its rounded ends
      // too when the side keeps them), within a step and its own slope there
      if (isCard(contributor) || contributor.round || keepRaw) {
        const [lo, hi] = pieceSpan(contributor, margin);
        const skip = keepRaw ? 0 : corner;
        const from = Math.max(0, Math.ceil((lo - u0) / step) + skip);
        const to = Math.min(points.length - 1, Math.floor((hi - u0) / step) - skip);
        for (let index = from; index <= to; index += 1) {
          const u = u0 + index * step;
          const need = pieceDepth(contributor, margin, u);
          if (!Number.isFinite(need)) continue;
          const around = [u - step, u + step].map((x) => pieceDepth(contributor, margin, x));
          const slope = Math.max(
            0,
            ...around.filter(Number.isFinite).map((x) => Math.abs(x - need)),
          );
          if ((points[index]          ) < need - step - slope) {
            violations.push({
              law: "MISSED_CHROME",
              side,
              detail: `at u=${u.toFixed(1)}: ${(points[index]          ).toFixed(2)} < ${need.toFixed(2)}`,
            });
            break;
          }
        }
        continue;
      }
      const from = Math.ceil((contributor.u0 - u0) / step) + corner;
      const to = Math.floor((contributor.u1 - u0) / step) - corner;
      const floor = margin + Math.max(0, contributor.edge) - step;
      const indices =
        from <= to
          ? range(from, to)
          : [Math.round((contributor.u0 + contributor.u1) / 2 / step - u0 / step)];
      for (const raw of indices) {
        const index = Math.max(0, Math.min(points.length - 1, raw));
        if ((points[index]          ) < floor) {
          violations.push({
            law: "MISSED_CHROME",
            side,
            detail: `at u=${(u0 + index * step).toFixed(1)}: ${(points[index]          ).toFixed(2)} < ${floor.toFixed(2)}`,
          });
          break;
        }
      }
    }

    const reach = fillet + 2 * step;
    const bezel = frame.settings.bezel ?? margin;
    const spans = contributors.map((c) => pieceSpan(c, margin));
    for (let index = 0; index < points.length; index += 1) {
      const u = u0 + index * step;
      const far = spans.every(([lo, hi]) => u < lo - reach || u > hi + reach);
      if (far && Math.abs((points[index]          ) - bezel) > 1e-6) {
        violations.push({
          law: "PHANTOM_MATTER",
          side,
          detail: `at u=${u.toFixed(1)}: ${(points[index]          ).toFixed(2)} where only the bezel ${bezel} belongs`,
        });
        break;
      }
    }
  }

  // the polygon is a projection of the field: the field changes sign within one
  // step of every vertex (the field is not a distance — a steep flank jumps across
  // a cell — so the test is the sign, not the value)
  const field = (x        , y        ) =>
    holeField(shape.sides, frame.width, frame.height, frame.radius, x, y);
  const reach = MATTER_STEP * 1.01;
  const off = shape.hole.find((p) => {
    const values = [
      field(p.x, p.y),
      field(p.x - reach, p.y),
      field(p.x + reach, p.y),
      field(p.x, p.y - reach),
      field(p.x, p.y + reach),
    ];
    return !(values.some((v) => v <= 1e-9) && values.some((v) => v >= -1e-9));
  });
  if (off)
    violations.push({
      law: "HOLE_OFF_FIELD",
      detail: `vertex ${off.x.toFixed(1)},${off.y.toFixed(1)} is off the field`,
    });

  if (selfIntersections(shape.hole) > 0)
    violations.push({ law: "HOLE_SELF_INTERSECTS", detail: "the hole crosses itself" });

  for (const box of content)
    if (!holeHolds(shape.hole, box))
      violations.push({
        law: "CONTENT_ESCAPES",
        detail: `box ${box.minX},${box.minY}–${box.maxX},${box.maxY} leaves the hole`,
      });

  return violations;
}

function range(from        , to        )           {
  const out           = [];
  for (let index = from; index <= to; index += 1) out.push(index);
  return out;
}

/**
 * Where content may sit: a rectangle inside the hole, `pad` away from every
 * side's deepest point. Where two sides meet, the hole's corner is round, so the
 * rectangle also steps back by the part of the radius a square corner would cut:
 * r·(1 − 1/√2). The traced polygon is within one step of the field (a sharp
 * corner is cut across one cell), so the rectangle steps back by one more step.
 */
export function contentInsets(
  shape             ,
  radius        ,
  pad = 0,
)                             {
  const corner = Math.max(0, radius) * (1 - Math.SQRT1_2);
  const out = {}                              ;
  for (const side of MATTER_SIDES)
    out[side] = Math.max(0, ...shape.sides[side].points) + pad + corner + MATTER_STEP;
  return out;
}
