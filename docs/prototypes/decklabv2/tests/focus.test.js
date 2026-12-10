import test from 'node:test';
import assert from 'node:assert/strict';
import { neighbour, onPointer } from '../src/focus.js';

// A Bar on the left, two windows, a Deck at the bottom, an AppStack panel open over the windows.
const nodes = [
  { id: 'bar:session', kind: 'bar', rect: { x: 10, y: 1000, w: 34, h: 34 } },
  { id: 'bar:ws1', kind: 'bar', rect: { x: 10, y: 60, w: 34, h: 34 } },
  { id: 'w1', kind: 'window', rect: { x: 64, y: 20, w: 900, h: 1040 } },
  { id: 'w2', kind: 'window', rect: { x: 974, y: 20, w: 926, h: 1040 } },
  { id: 'deck:0', kind: 'deck', rect: { x: 800, y: 1010, w: 48, h: 48 } },
  { id: 'deck:1', kind: 'deck', rect: { x: 856, y: 1010, w: 48, h: 48 } },
  { id: 'appstack', kind: 'surface', rect: { x: 600, y: 600, w: 700, h: 400 } },
];

test('every node can reach every other by directional moves', () => {
  for (const from of nodes) {
    const seen = new Set([from.id]), queue = [from.id];
    while (queue.length) {
      const id = queue.shift();
      for (const d of ['l', 'r', 'u', 'd']) {
        const n = neighbour(nodes, id, d);
        if (n && !seen.has(n)) { seen.add(n); queue.push(n); }
      }
    }
    assert.equal(seen.size, nodes.length, `from ${from.id}: ${[...seen]}`);
  }
});

test('left from the first window reaches the Bar, right reaches the next window', () => {
  assert.ok(neighbour(nodes, 'w1', 'l').startsWith('bar:'));
  assert.equal(neighbour(nodes, 'w1', 'r'), 'w2');
  assert.equal(neighbour(nodes, 'deck:0', 'r'), 'deck:1');
});

test('follow_mouse modes', () => {
  const w = nodes[2], deck = nodes[4];
  assert.equal(onPointer({ keyboard: 'w2' }, 1, 'move', w).keyboard, 'w1');
  assert.equal(onPointer({ keyboard: 'w2' }, 0, 'move', w).keyboard, 'w2');
  assert.equal(onPointer({ keyboard: 'w2' }, 2, 'move', w).pointer, 'w1');
  assert.equal(onPointer({ keyboard: 'w2' }, 2, 'click', w).keyboard, 'w1');
  assert.equal(onPointer({ keyboard: 'w2' }, 3, 'click', w).keyboard, 'w2');
  // hovering the Deck never takes the keyboard
  for (const m of [0, 1, 2, 3]) assert.equal(onPointer({ keyboard: 'w2' }, m, 'move', deck).keyboard, 'w2');
});
