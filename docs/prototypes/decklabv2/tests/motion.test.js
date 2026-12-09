import test from 'node:test';
import assert from 'node:assert/strict';
import * as M from '../src/motion.js';

const W = { x: 400, y: 200, w: 800, h: 500 }, C = { x: 900, y: 1010, w: 48, h: 40 };

test('a contract resolves by its two ends, the most specific first', () => {
  const reg = M.defaultContracts();
  assert.equal(M.resolveContract(reg, 'desktop.window', 'deck.stash.card').turn, 'fold');
  assert.equal(M.resolveContract(reg, 'deck.hand.card', 'desktop.window').turn, 'flipY');
  const any = M.resolveContract(reg, 'surface.panel', 'discard');
  assert.equal(any.from, '*');
});

test('a fade is refused when the contract is written', () => {
  const reg = M.createRegistry();
  assert.throws(() => M.defineContract(reg, { from: 'a', to: 'b', props: ['x', 'opacity'] }), /no fades/);
  assert.throws(() => M.defineContract(reg, { from: 'a', to: 'b', dur: 0 }), /dur/);
  assert.throws(() => M.defineContract(reg, { from: 'a', to: 'b', turn: 'spin' }), /turn/);
});

test('an override changes the duration, never breaks the contract', () => {
  const reg = M.defaultContracts();
  const key = M.contractKey('desktop.window', 'deck.stash.card');
  assert.equal(M.resolveContract(reg, 'desktop.window', 'deck.stash.card', { [key]: { dur: 600 } }).dur, 600);
  // a broken override falls back to the declared contract
  assert.equal(M.resolveContract(reg, 'desktop.window', 'deck.stash.card', { [key]: { dur: -1 } }).dur, 340);
});

test('the flight starts on its source and lands on its target', () => {
  const c = M.resolveContract(M.defaultContracts(), 'desktop.window', 'deck.stash.card');
  const a = M.flightAt(c, 0, W, C), b = M.flightAt(c, 1, W, C);
  for (const k of ['x', 'y', 'w', 'h']) { assert.ok(Math.abs(a[k] - W[k]) < 1e-6, k); assert.ok(Math.abs(b[k] - C[k]) < 1e-6, k); }
  assert.equal(a.face, 'from'); assert.equal(b.face, 'to'); assert.equal(b.turn, 0);
});

test('the face changes only edge-on, and nothing jumps', () => {
  for (const c of M.defaultContracts().contracts) {
    let prev = M.flightAt(c, 0, W, C);
    for (let i = 1; i <= 400; i++) {
      const f = M.flightAt(c, i / 400, W, C);
      if (f.face !== prev.face) assert.ok(Math.abs(Math.abs(f.turn) - 90) < 5 && Math.abs(Math.abs(prev.turn) - 90) < 5, `${c.from}->${c.to} swaps at ${f.turn}°`);
      else assert.ok(Math.abs(f.turn - prev.turn) < 5, `${c.from}->${c.to} turn jumps`);
      assert.ok(Math.hypot(f.x - prev.x, f.y - prev.y) < 40, `${c.from}->${c.to} position jumps`);
      prev = f;
    }
  }
});

test('an interrupted flight goes back from where it is', () => {
  const c = M.resolveContract(M.defaultContracts(), 'desktop.window', 'deck.stash.card');
  const at = M.flightAt(c, .3, W, C);
  const r = M.reverseFlight(c, .3, W, C);
  const start = M.flightAt(r.contract, 0, r.from, r.to), end = M.flightAt(r.contract, 1, r.from, r.to);
  assert.ok(Math.abs(start.x - at.x) < 1e-6 && Math.abs(start.w - at.w) < 1e-6);
  assert.ok(Math.abs(end.x - W.x) < 1e-6 && Math.abs(end.h - W.h) < 1e-6);
  assert.ok(r.contract.dur < c.dur);
});

test('reduced motion snaps, or keeps a short flat flight', () => {
  const reg = M.defaultContracts();
  assert.equal(M.reducedContract(M.resolveContract(reg, 'desktop.window', 'deck.stash.card')), null);
  const s = M.reducedContract({ ...M.resolveContract(reg, 'desktop.window', 'deck.stash.card'), reduced: 'short' });
  assert.equal(s.turn, 'none'); assert.ok(s.dur < 340);
});
