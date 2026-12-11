// 9d (Q-29, Q-30): the envelope stands at its module, as in the v2
// (09-frame.js) and the shell (popout_top): centred on it, kept inside the
// side; near a corner it fuses with that corner (cornerSnap, cornerSnapPx).
import test from 'node:test';
import assert from 'node:assert/strict';
import { envelopeSpan, railContributors } from '../src/render/bar.js';

const len = 1000, base = { len, alongLen: 200, corner: 18, shoulder: 24, snap: true, snapPx: 40 };

test('9d D1: centred on its module, its length kept', () => {
  const s = envelopeSpan({ ...base, anchor: 500 });
  assert.deepEqual(s, { a: 400, b: 600, flush: 0 });
});

test('9d D2: kept inside the side, a corner and a fillet to spare at each end', () => {
  const s = envelopeSpan({ ...base, snap: false, anchor: 60 });
  assert.equal(s.flush, 0);
  assert.equal(s.a, 18 + 24);
  const e = envelopeSpan({ ...base, snap: false, anchor: 990 });
  assert.equal(e.b, len - 18 - 24);
});

test('9d D3: an edge within the snap distance of a corner fuses with it; off, it never does', () => {
  // the edge at 150 - 100 = 50 < 18 + 40: the u = 0 corner
  assert.deepEqual(envelopeSpan({ ...base, anchor: 150 }), { a: 0, b: 200, flush: -1 });
  // the edge at 170 - 100 = 70 >= 58: it stands at its module
  assert.equal(envelopeSpan({ ...base, anchor: 170 }).flush, 0);
  assert.deepEqual(envelopeSpan({ ...base, anchor: 860 }), { a: 800, b: 1000, flush: 1 });
  assert.equal(envelopeSpan({ ...base, anchor: 150, snap: false }).flush, 0);
  assert.equal(envelopeSpan({ ...base, anchor: 150, snapPx: 0 }).flush, 0);
});

test('9d D4: one too long to stand centred fuses with the first corner, never past the side', () => {
  const s = envelopeSpan({ ...base, alongLen: 950, anchor: 500 });
  assert.equal(s.flush, -1);
  assert.ok(s.b <= len - 8);
});

test('9d D5: the rail contributors: flush only at the corner it fuses with; a toast steps around it', () => {
  const env = { along: 176, across: 100 }, toast = { along: 176, across: 60 };
  const mid = railContributors({ len, d: 0, envelope: env, anchor: 500, snap: true, snapPx: 40, corner: 18, shoulder: 24 });
  assert.deepEqual([mid.flush.a, mid.flush.b], [0, 0]);
  assert.deepEqual([mid.box.a, mid.box.b], [400 + 12, 600 - 12]);
  const end = railContributors({ len, d: 0, envelope: env, anchor: 900, snap: true, snapPx: 40, corner: 18, shoulder: 24, toast });
  assert.equal(end.span.flush, 1);
  assert.equal(end.flush.b, 124);
  // the toast's place at the far end is taken: it stands before the envelope
  assert.ok(end.toastBox && end.toastBox.b + 12 <= end.span.a - 40);
});
