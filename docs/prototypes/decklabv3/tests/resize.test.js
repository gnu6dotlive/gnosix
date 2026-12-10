import { test } from 'node:test';
import assert from 'node:assert/strict';
import { borderAt, edgeCursor, resizeFloat } from '../src/gesture/resize.js';
import { createWM, openWindow, layoutWorkspace, resizeTiled } from '../src/wm/wm.js';

const two = { a: { x: 0, y: 0, w: 400, h: 300 }, b: { x: 412, y: 0, w: 400, h: 300 } };

test('the border band reaches inside the window and into the gap', () => {
  assert.deepEqual(borderAt(two, 398, 150), { id: 'a', edges: { l: false, r: true, t: false, b: false } });
  assert.equal(borderAt(two, 404, 150)?.id, 'a');           // in the gap, on a's side
  assert.equal(borderAt(two, 200, 150), null);              // the middle of a window
  assert.equal(borderAt(two, 900, 150), null);              // nowhere
  assert.deepEqual(borderAt(two, 2, 2).edges, { l: true, r: false, t: true, b: false });
});

test('a point inside a window above never grabs the border beneath', () => {
  const r = { tile: { x: 0, y: 0, w: 400, h: 300 }, float: { x: 300, y: 100, w: 200, h: 100 } };
  assert.equal(borderAt(r, 398, 150)?.id, undefined);       // inside the float's body
  assert.equal(borderAt(r, 302, 150)?.id, 'float');         // the float's own left edge
});

test('the cursor names the edges', () => {
  assert.equal(edgeCursor({ r: true }), 'ew-resize');
  assert.equal(edgeCursor({ b: true }), 'ns-resize');
  assert.equal(edgeCursor({ l: true, t: true }), 'nwse-resize');
  assert.equal(edgeCursor({ r: true, t: true }), 'nesw-resize');
});

test('a floating window keeps its opposite edge and its minimum size', () => {
  const f = { x: 100, y: 100, w: 300, h: 200 };
  assert.deepEqual(resizeFloat(f, { l: true }, 50, 0), { x: 150, y: 100, w: 250, h: 200 });
  assert.deepEqual(resizeFloat(f, { r: true, b: true }, 20, 30), { x: 100, y: 100, w: 320, h: 230 });
  assert.equal(resizeFloat(f, { l: true }, 500, 0).w, 200);
  assert.equal(resizeFloat(f, { l: true }, 500, 0).x, 200);
});

test('dragging a tile border moves that divider with the pointer', () => {
  const wm = createWM({ layout: 'dwindle', gapsIn: 6, gapsOut: 12 });
  const a = openWindow(wm, 'files'), b = openWindow(wm, 'terminal');
  const area = { x: 0, y: 0, w: 1600, h: 900 };
  const r0 = layoutWorkspace(wm, 1, area);
  const left = r0[a].x < r0[b].x ? a : b, right = left === a ? b : a;
  const edges = { r: true };
  resizeTiled(wm, left, 160, 0, area, edges);
  const r1 = layoutWorkspace(wm, 1, area);
  assert.ok(Math.abs(r1[right].x - r0[right].x - 160) < 1, `${r0[right].x} → ${r1[right].x}`);
  assert.ok(Math.abs(r1[left].w - r0[left].w - 160) < 1);
});
