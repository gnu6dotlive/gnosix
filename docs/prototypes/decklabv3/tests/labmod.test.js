import test from 'node:test';
import assert from 'node:assert/strict';
import { LAB_MODS, superHeld, chordOfEvent } from '../src/controls/controls.js';

// 9a, the v2's « Super dans le labo » (06-actions.js superHeld, modsFromEvent)
test('9a A1: the lab\'s Super is Alt, Ctrl+Alt or the button only; Meta is Super in every mode', () => {
  assert.deepEqual(LAB_MODS, ['ALT', 'CTRL+ALT', 'LATCH']);
  assert.equal(superHeld({ altKey: true }, 'ALT'), true);
  assert.equal(superHeld({ altKey: true }, 'CTRL+ALT'), false);
  assert.equal(superHeld({ altKey: true, ctrlKey: true }, 'CTRL+ALT'), true);
  assert.equal(superHeld({ altKey: true, ctrlKey: true }, 'LATCH'), false);
  for (const m of LAB_MODS) assert.equal(superHeld({ metaKey: true }, m), true, m);
  for (const m of LAB_MODS) assert.equal(superHeld({}, m, true), true, 'the latch, ' + m);
  assert.equal(superHeld({}, 'ALT'), false);
});

test('9a A2: the keys that make Super are Super, not themselves; the others stay', () => {
  const ev = (code, mods = {}) => ({ code, ...mods });
  assert.deepEqual(chordOfEvent(ev('KeyD', { altKey: true }), 'ALT'), { mods: ['SUPER'], key: 'D' });
  assert.deepEqual(chordOfEvent(ev('KeyD', { altKey: true, ctrlKey: true }), 'CTRL+ALT'), { mods: ['SUPER'], key: 'D' });
  assert.deepEqual(chordOfEvent(ev('KeyD', { altKey: true }), 'CTRL+ALT'), { mods: ['ALT'], key: 'D' }, 'Alt alone is Alt under Ctrl+Alt');
  assert.deepEqual(chordOfEvent(ev('KeyD', { altKey: true }), 'LATCH'), { mods: ['ALT'], key: 'D' });
  assert.deepEqual(chordOfEvent(ev('KeyD'), 'LATCH', true), { mods: ['SUPER'], key: 'D' }, 'the latch');
  assert.deepEqual(chordOfEvent(ev('Tab', { shiftKey: true }), 'LATCH', true), { mods: ['SUPER', 'SHIFT'], key: 'Tab' });
  assert.deepEqual(chordOfEvent(ev('ArrowLeft', { altKey: true, ctrlKey: true }), 'ALT'), { mods: ['SUPER', 'CTRL'], key: 'Left' }, 'Super+Ctrl under Alt');
  assert.deepEqual(chordOfEvent(ev('ArrowLeft', { ctrlKey: true }), 'LATCH', true), { mods: ['SUPER', 'CTRL'], key: 'Left' }, 'Super+Ctrl with the latch');
  assert.equal(chordOfEvent(ev('AltLeft', { altKey: true }), 'ALT'), null);
});
