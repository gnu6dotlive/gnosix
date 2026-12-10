// Space negotiation for a surface (review v3 · 02, priority 1; decision D3).
// The renderer measures the content's intrinsic size; the topology grants a
// size inside the output's safe region. Content is never clipped: when one
// column is too tall it flows into columns, and only when columns cannot fit
// either does the surface scroll. The mode is a per-surface setting.

export function negotiate(intrinsic, safe, { mode = 'columns', gap = 12, minColumn = 0 } = {}) {
  const w = Math.max(intrinsic.w, minColumn), h = intrinsic.h;
  if (w <= safe.w && h <= safe.h) return { w, h, mode: 'fit', columns: 1 };
  if (mode === 'columns' && w <= safe.w) {
    for (let n = 2; n * w + (n - 1) * gap <= safe.w; n++) {
      if (Math.ceil(h / n) <= safe.h) return { w: n * w + (n - 1) * gap, h: Math.ceil(h / n), mode: 'columns', columns: n };
    }
  }
  return { w: Math.min(w, safe.w), h: Math.min(h, safe.h), mode: 'scroll', columns: 1, overflow: { x: w > safe.w, y: h > safe.h } };
}
