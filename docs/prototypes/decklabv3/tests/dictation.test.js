import test from 'node:test';
import assert from 'node:assert/strict';
import { place, BUBBLE_GAP, BUBBLE_FORMS, typewriterStep, TYPE_CATCH_UP_S, breath, PULSE_PERIOD_S, stagger, SPANS, contentInset,
  dictFace, isLive, activation, nextState, scriptText, elapsed } from '../src/render/dictation.js';

// the shell's tests (dictation_bubble.rs), ported: DP-2 as the operator has
// it, 1080×1920, the Deck at the bottom
const input = form => ({ form, free: [0, 0, 1080, 1830], pointer: [400, 600], startedHere: true, card: [604, 1852, 48, 48],
  deckOnTop: false, deckBeside: null, size: [320, 90], pointerGap: 20, sides: null });
const inside = (a, i) => a.x >= i.free[0] && a.y >= i.free[1] && a.x + i.size[0] <= i.free[2] && a.y + i.size[1] <= i.free[3];

test('8x X4: the companion stands beside the tip and goes round the edges', () => {
  let a = place(input('companion'));
  assert.deepEqual([a.x, a.y, a.growsDown], [420, 620, true]);
  a = place({ ...input('companion'), pointer: [1000, 600] });
  assert.equal(a.x, 1000 - 20 - 320);
  const i = { ...input('companion'), pointer: [400, 1800] };
  a = place(i);
  assert.deepEqual([a.y, a.growsDown], [1800 - 20 - 90, false]);
  assert.ok(inside(a, i));
});

test('8x X5: a bubble is only on the pointer\'s output; an anchored one stays where the dictation began', () => {
  assert.equal(place({ ...input('companion'), pointer: null }), null);
  assert.ok(place({ ...input('card'), pointer: null }));
  assert.equal(place({ ...input('corner'), startedHere: false }), null);
});

test('8x X4: on the card it opens toward the screen, never off it', () => {
  const a = place(input('card'));
  assert.deepEqual([a.x, a.y, a.growsDown], [468, 1830 - 12 - 90, false]);
  const i = { ...input('card'), free: [0, 90, 2560, 1440], card: [1300, 20, 48, 48], deckOnTop: true };
  const b = place(i);
  assert.ok(b.growsDown); assert.ok(b.y >= 90 + BUBBLE_GAP); assert.ok(inside(b, i));
});

test('8x X5: without its card an anchored bubble takes the corner', () => {
  assert.deepEqual(place({ ...input('card'), card: null }), place(input('corner')));
  let a = place(input('corner'));
  assert.deepEqual([a.x, a.y, a.growsDown], [1080 - 12 - 320, 12, true]);
  a = place({ ...input('corner'), deckOnTop: true });
  assert.deepEqual([a.y, a.growsDown], [1830 - 12 - 90, false]);
});

test('8x X5: the companion keeps its side while it fits', () => {
  const a = place({ ...input('companion'), pointer: [400, 1760] });
  assert.ok(!a.growsDown);
  assert.ok(!place({ ...input('companion'), pointer: [400, 900], sides: [a.rightOfPointer, a.growsDown] }).growsDown);
  assert.ok(place({ ...input('companion'), pointer: [400, 900] }).growsDown);
  assert.ok(place({ ...input('companion'), pointer: [400, 60], sides: [true, false] }).growsDown);
});

test('8x X4: beside a Deck on a side edge it stands toward the screen', () => {
  const left = { ...input('card'), free: [0, 0, 1920, 1080], card: [16, 300, 48, 48], deckBeside: true };
  const a = place(left);
  assert.deepEqual([a.x, a.y, a.growsDown], [16 + 48 + 12, 300, true]);
  assert.ok(inside(a, left));
  assert.equal(place({ ...left, card: [1856, 300, 48, 48], deckBeside: false }).x, 1856 - 12 - 320);
  const corner = deckLeft => place({ ...left, card: null, deckBeside: deckLeft });
  assert.deepEqual([corner(true).x, corner(true).y], [1920 - 12 - 320, 12]);
  assert.deepEqual([corner(false).x, corner(false).y], [12, 12]);
  const companion = { ...left, form: 'companion' };
  assert.deepEqual(place(companion), place({ ...companion, deckBeside: null }));
});

test('8x X10: the forms, in the shell\'s order', () => {
  assert.deepEqual(BUBBLE_FORMS, ['companion', 'card', 'corner']);
});

test('8x X6: content stands clear of the rounded ends', () => {
  assert.equal(contentInset(32, 64), 20);
  assert.equal(contentInset(80, 64), 20);
  assert.equal(contentInset(8, 64), 16);
});

test('8x X6: the typewriter flows and catches up without stalling', () => {
  assert.ok(Math.abs(typewriterStep(0, 10, 0.1, false) - 4.5) < 1e-9);
  let shown = 0, t = 0;
  while (shown < 200) { shown = typewriterStep(shown, 200, 1 / 144, false); t += 1 / 144; assert.ok(t < 2, 'never stalls'); }
  assert.ok(t < 1.5 && t > TYPE_CATCH_UP_S * 0.5, `caught up in ${t}s`);
  assert.equal(typewriterStep(9.9, 10, 1, false), 10);
  assert.equal(typewriterStep(50, 7, 0.01, false), 7);
  assert.equal(typewriterStep(0, 120, 0, true), 120);
});

test('8x X7 (Q-21): the dot breathes by its scale and holds still under reduced motion', () => {
  assert.ok(Math.abs(breath(0, false) - 1) < 1e-9);
  assert.ok(Math.abs(breath(PULSE_PERIOD_S / 2, false) - 0.55) < 1e-9);
  for (let i = 0; i < 100; i++) { const v = breath(i * 0.037, false); assert.ok(v >= 0.55 - 1e-9 && v <= 1 + 1e-9); }
  assert.equal(breath(0.7, true), 1);
});

test('8x X7 (Q-21): the parts are uncovered in order and covered in reverse', () => {
  const at = o => [stagger(o, ...SPANS.header), stagger(o, ...SPANS.timer), stagger(o, ...SPANS.text)];
  assert.deepEqual(at(0), [0, 0, 0]);
  assert.deepEqual(at(1), [1, 1, 1]);
  for (const o of [0.2, 0.4, 0.6, 0.8]) { const [h, m, x] = at(o); assert.ok(h >= m && m >= x, `at ${o}`); }
  assert.ok(at(0.3)[0] > 0 && at(0.3)[2] === 0);
});

test('8x X2/X3: the card shows only what was published; a click toggles or is refused', () => {
  assert.equal(dictFace(false, 'recording'), 'unavailable');
  assert.equal(dictFace(true, null), 'idle');
  assert.equal(dictFace(true, 'transcribing'), 'transcribing');
  assert.ok(isLive('recording') && isLive('transcribing') && !isLive('idle') && !isLive('unavailable'));
  assert.deepEqual(activation('unavailable'), { refused: 'no_publisher' });
  assert.deepEqual(activation('transcribing'), { toggle: true });
  assert.deepEqual(['idle', 'recording', 'transcribing'].map(nextState), ['recording', 'transcribing', 'idle']);
});

test('8x X3: the simulated text arrives by pieces, in the page\'s language; the timer is m:ss', () => {
  assert.equal(scriptText('fr', 0), '');
  assert.ok(scriptText('fr', 2).startsWith('Bonjour') && scriptText('fr', 2).length > scriptText('fr', 1).length);
  assert.ok(scriptText('en', 1).startsWith('Hello'));
  assert.equal(scriptText('en', 99), scriptText('en', 5));
  assert.deepEqual([elapsed(0), elapsed(9.7), elapsed(75)], ['0:00', '0:09', '1:15']);
});
