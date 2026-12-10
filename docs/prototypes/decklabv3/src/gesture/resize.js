// Resizing a window by its border (Hyprland's resize_on_border). Pure: the
// rects are the windows as drawn, in the output's own space; later entries
// are drawn above earlier ones (floating windows last).

// The border under a point: the window, and which of its edges are held. The
// band reaches `band` px inside the window and `extend` px outside it (into
// the gap between tiles: extend_border_grab_area). A point inside another
// window belongs to that window, never to a neighbour's border.
export function borderAt(rects, x, y, { band = 5, extend = 6 } = {}) {
  const list = Object.entries(rects).filter(([, r]) => r);
  const inside = ([, r]) => x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h;
  const over = [...list].reverse().find(inside);
  for (const [id, r] of [...list].reverse()) {
    if (x < r.x - extend || x > r.x + r.w + extend || y < r.y - extend || y > r.y + r.h + extend) continue;
    if (over && over[0] !== id) continue;
    const edges = { l: x < r.x + band, r: x > r.x + r.w - band, t: y < r.y + band, b: y > r.y + r.h - band };
    if (edges.l || edges.r || edges.t || edges.b) return { id, edges };
    return null;
  }
  return null;
}

export const edgeCursor = e => (e.l && e.t) || (e.r && e.b) ? 'nwse-resize' : (e.r && e.t) || (e.l && e.b) ? 'nesw-resize' : e.l || e.r ? 'ew-resize' : 'ns-resize';

// A floating window's edge follows the pointer; the opposite edge stays.
export function resizeFloat(f, edges, dx, dy, { minW = 200, minH = 140 } = {}) {
  const g = { ...f };
  if (edges.l) { const nw = Math.max(minW, g.w - dx); g.x += g.w - nw; g.w = nw; }
  if (edges.r) g.w = Math.max(minW, g.w + dx);
  if (edges.t) { const nh = Math.max(minH, g.h - dy); g.y += g.h - nh; g.h = nh; }
  if (edges.b) g.h = Math.max(minH, g.h + dy);
  return g;
}
