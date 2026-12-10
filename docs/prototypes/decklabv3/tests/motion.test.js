import test from 'node:test';
import assert from 'node:assert/strict';
import * as MO from '../src/motion/motion.js';

const close = (a, b, eps = 1e-6) => Math.abs(a - b) < eps;
const WIN = { x: 400, y: 200, w: 800, h: 500, rot: 0 };
const CARD = { x: 900, y: 1000, w: 48, h: 67, rot: -4 };

// Review v3 · 01, defect 4.
test('a second contract for the same ends is refused, not silently replacing the first', () => {
  const reg = MO.defaultContracts();
  assert.throws(() => MO.defineContract(reg, { from: 'held.card', to: 'desktop.window', turn: 'fold' }), /already declared/);
  // a held window folds back, a held card flips open: two places, two contracts
  assert.equal(MO.resolveContract(reg, 'held.window', 'desktop.window').turn, 'fold');
  assert.equal(MO.resolveContract(reg, 'held.card', 'desktop.window').turn, 'flipY');
  assert.throws(() => MO.defineContract(MO.createRegistry(), { from: 'nowhere', to: 'discard' }), /unknown/);
  assert.throws(() => MO.defineContract(MO.createRegistry(), { from: 'discard', to: 'bar.ws', props: ['opacity'] }), /no fades/);
});

test('settings override a contract by key, and a broken override is ignored whole', () => {
  const reg = MO.defaultContracts();
  assert.equal(MO.resolveContract(reg, 'held.card', 'desktop.window', { 'held.card->desktop.window': { dur: 500 } }).dur, 500);
  assert.equal(MO.resolveContract(reg, 'held.card', 'desktop.window', { 'held.card->desktop.window': { dur: -1 } }).dur, 300);
});

test('a whole flight starts on its source, lands flat on its target, swaps face edge-on', () => {
  const reg = MO.defaultContracts();
  const c = MO.resolveContract(reg, 'deck.hand.card', 'desktop.window');
  const F = MO.createFlight(c, { from: CARD, to: WIN, entity: 'card.main.1', output: 'main' });
  const a = MO.stepFlight(F, 0);
  assert.ok(close(a.x, CARD.x) && close(a.w, CARD.w) && a.face === 0 && a.turn === 0);
  let lastFace = 0;
  for (let t = 0; t <= c.dur; t += 4) {
    const s = MO.stepFlight(F, t);
    if (s.face !== lastFace) { assert.ok(Math.abs(Math.abs(s.turn) - 90) < 12, `swap edge-on, at ${s.turn}°`); lastFace = s.face; }
  }
  const z = MO.stepFlight(F, c.dur);
  assert.ok(close(z.x, WIN.x) && close(z.h, WIN.h) && z.face === 1 && close(z.turn, 0) && z.done);
});

// Review v3 · 01, defect 6.
test('a takeover keeps the rect, the rotation, the face and the turn, then lands flat', () => {
  const reg = MO.defaultContracts();
  const out = MO.resolveContract(reg, 'deck.stash.card', 'desktop.window');
  const back = MO.resolveContract(reg, 'desktop.window', 'deck.stash.card');
  for (const at of [0.2, 0.45, 0.55, 0.7, 0.95]) {
    const F = MO.createFlight(out, { from: CARD, to: WIN, entity: 'w3', output: 'main' });
    const before = MO.stepFlight(F, at * out.dur);
    // folded back to the card: the card's face is the first face
    const G = MO.takeover(F, back, { to: CARD, t: at * out.dur, landFace: 0 });
    const after = MO.stepFlight(G, at * out.dur);
    for (const k of ['x', 'y', 'w', 'h', 'rot', 'turn']) assert.ok(close(before[k], after[k], 1e-6), `${k} at ${at}: ${before[k]} vs ${after[k]}`);
    assert.equal(after.face, before.face, 'same face at ' + at);
    // no jump on the next small steps either
    let prev = after;
    for (let k = 1; k <= 30; k++) {
      const s = MO.stepFlight(G, at * out.dur + k * 4);
      assert.ok(Math.abs(s.turn - prev.turn) < 25 || s.face !== prev.face, 'the turn moves smoothly');
      prev = s;
    }
    const end = MO.stepFlight(G, at * out.dur + back.dur);
    assert.ok(end.face === 0 && close(end.turn, 0) && close(end.x, CARD.x), 'lands flat on the card at ' + at);
    assert.equal(G.entity, 'w3');
  }
});

// Review v3 · 01, defect 5.
test('a flight carried to another output keeps its pose in the new output space', () => {
  const reg = MO.defaultContracts();
  const c = MO.resolveContract(reg, 'desktop.window', 'held.window');
  const F = MO.createFlight(c, { from: WIN, to: () => ({ ...CARD }), entity: 'w1', output: 'main' });
  const s = MO.stepFlight(F, 100);
  const G = MO.carryFlight(F, 'side', 1968, -420);
  assert.equal(G.output, 'side'); assert.equal(G.entity, 'w1');
  assert.ok(close(G.last.x, s.x - 1968) && close(G.last.y, s.y + 420));
  const s2 = MO.stepFlight(G, 100);
  assert.ok(close(s2.x, s.x - 1968) && close(s2.y, s.y + 420), 'same pose, other coordinates');
  assert.equal(F.output, 'main', 'the original is untouched');
});

// Review v3 · 01, defect 8.
test('the drawn rect is the scaled size centred on the element', () => {
  const r = MO.drawnRect(500, 300, 48, 67, 0.8);
  assert.ok(close(r.x + r.w / 2, 500) && close(r.y + r.h / 2, 300) && close(r.w, 38.4));
});

test('reduced motion snaps or flattens', () => {
  const reg = MO.defaultContracts();
  assert.equal(MO.reducedContract(MO.resolveContract(reg, 'deck.hand.card', 'desktop.window')), null);
  const short = MO.reducedContract({ ...MO.resolveContract(reg, 'deck.hand.card', 'desktop.window'), reduced: 'short' });
  assert.equal(short.turn, 'none'); assert.ok(short.dur < 320);
});

test('the layout motion (8m): declared, and always over before the card lands', () => {
  const reg = MO.defaultContracts();
  const layout = MO.resolveContract(reg, 'desktop.layout', 'desktop.layout');
  const landing = MO.resolveContract(reg, 'deck.hand.card', 'desktop.window');
  assert.equal(layout.from, 'desktop.layout', 'its own contract, not the catch-all');
  assert.deepEqual(layout.props, ['x', 'y', 'w', 'h'], 'no fade, no turn');
  assert.equal(MO.retileDuration(layout, landing), 140);
  assert.equal(MO.retileDuration(layout, landing, 600), landing.dur - MO.RETILE_MARGIN, 'capped before the landing');
  assert.equal(MO.retileDuration(layout, landing, 0), 0, '0 is a jump');
  const a = { x: 0, y: 0, w: 100, h: 100 }, b = { x: 100, y: 0, w: 50, h: 100 };
  const mid = MO.retileRect(a, b, layout, 140, 70);
  assert.ok(mid.x > 0 && mid.x < 100 && mid.w < 100 && mid.w > 50, 'between the two tiles');
  assert.deepEqual(MO.retileRect(a, b, layout, 140, 140), b, 'on its tile at the end');
  assert.deepEqual(MO.retileRect(null, b, layout, 140, 10), b, 'a new window is not slid');
});
