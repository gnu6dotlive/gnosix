import test from 'node:test';
import assert from 'node:assert/strict';
import { mergedHand, withLocalArm } from '../src/cards.js';

// J10: one common hand, plus cards armed on a single screen only.
// The screen's Deck shows the common hand first, its local cards after.
test('mergedHand appends locals after the common hand', () => {
  assert.deepEqual(
    mergedHand(['files', 'code'], ['notes', 'calc']),
    ['files', 'code', 'notes', 'calc'],
  );
});

test('mergedHand never duplicates a common key', () => {
  assert.deepEqual(mergedHand(['files', 'code'], ['code', 'notes']), ['files', 'code', 'notes']);
});

test('mergedHand tolerates a screen with no locals', () => {
  assert.deepEqual(mergedHand(['files'], undefined), ['files']);
  assert.deepEqual(mergedHand(['files'], []), ['files']);
  assert.deepEqual(mergedHand([], ['notes']), ['notes']);
});

test('withLocalArm appends once', () => {
  assert.deepEqual(withLocalArm(undefined, 'notes'), ['notes']);
  assert.deepEqual(withLocalArm(['calc'], 'notes'), ['calc', 'notes']);
  assert.deepEqual(withLocalArm(['notes'], 'notes'), ['notes']);
});
