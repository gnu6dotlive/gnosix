// One focus graph for everything the keyboard can reach: windows, Bar modules,
// Deck cards and every open surface. Nothing locks the focus: an open surface is a
// node like the others, the pointer keeps reaching windows under it, and the
// keyboard leaves it with the same directional moves as between windows.

// node: { id, kind: 'window' | 'bar' | 'deck' | 'surface', rect: {x,y,w,h}, layer }
export function neighbour(nodes, fromId, dir) {
  const a = nodes.find(n => n.id === fromId)?.rect;
  if (!a) return null;
  const cx = a.x + a.w / 2, cy = a.y + a.h / 2;
  const ov = (a0, a1, b0, b1) => Math.min(a1, b1) - Math.max(a0, b0);
  let best = null, bestCost = Infinity;
  for (const n of nodes) {
    if (n.id === fromId || !n.rect) continue;
    const r = n.rect, bx = r.x + r.w / 2, by = r.y + r.h / 2;
    let primary, secondary, overlap;
    if (dir === 'l') { if (bx >= cx || r.x + r.w > a.x + a.w) continue; primary = a.x - (r.x + r.w); secondary = Math.abs(by - cy); overlap = ov(a.y, a.y + a.h, r.y, r.y + r.h); }
    else if (dir === 'r') { if (bx <= cx || r.x < a.x) continue; primary = r.x - (a.x + a.w); secondary = Math.abs(by - cy); overlap = ov(a.y, a.y + a.h, r.y, r.y + r.h); }
    else if (dir === 'u') { if (by >= cy || r.y + r.h > a.y + a.h) continue; primary = a.y - (r.y + r.h); secondary = Math.abs(bx - cx); overlap = ov(a.x, a.x + a.w, r.x, r.x + r.w); }
    else { if (by <= cy || r.y < a.y) continue; primary = r.y - (a.y + a.h); secondary = Math.abs(bx - cx); overlap = ov(a.x, a.x + a.w, r.x, r.x + r.w); }
    // cost = primary distance + 2 × secondary offset; facing neighbours first
    const cost = (overlap > 0 ? 0 : 5000) + Math.max(0, primary) + 2 * secondary;
    if (cost < bestCost) { bestCost = cost; best = n.id; }
  }
  return best;
}

// Hyprland's input:follow_mouse, applied to Gnosix nodes.
//   0 — the pointer never moves the keyboard focus; a click does.
//   1 — the keyboard focus follows the pointer onto every window.
//   2 — the pointer focus follows the pointer, the keyboard focus moves on click.
//   3 — keyboard and pointer focus are fully separate: clicks do not move it.
// Shell nodes (Bar, Deck, surfaces) take the pointer focus on hover in every mode,
// and the keyboard focus only on a click or a shortcut: hovering the Deck must not
// steal the keyboard from the window being typed into.
export function onPointer(state, mode, event, node) {
  const s = { keyboard: state.keyboard, pointer: node ? node.id : null };
  if (!node) return s;
  if (event === 'click') {
    if (node.kind !== 'window' || mode !== 3) s.keyboard = node.id;
    return s;
  }
  if (event === 'move' && mode === 1 && node.kind === 'window') s.keyboard = node.id;
  return s;
}
