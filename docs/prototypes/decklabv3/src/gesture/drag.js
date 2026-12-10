// The card's gesture, pure: press → (click | reorder | hold) → grabbed → drop.
// The page feeds pointer events and the target under the pointer; this module
// says what the card is doing and, at the end, what the release means. It knows
// no DOM and no output: a card carried from one output to another is the same
// gesture, resolved by the caller in the target's frame.

export const DRAG = {
  holdMs: 180,   // press-and-hold before the card lifts
  slop: 6,       // movement that still counts as a click
  breakout: 60,  // distance from the Deck that turns a reorder into a grab
};

// source: { pile: 'deck', group: 'hand' | 'stash', index }
export function press(source, x, y, t) {
  return { phase: 'pressed', source, x0: x, y0: y, x, y, t0: t, t, hold: 0 };
}

// ev: { type: 'move' | 'tick' | 'release' | 'cancel', x, y, t, outside }
export function step(g, ev, o = DRAG) {
  if (!g || g.phase === 'done') return g;
  const n = { ...g };
  if (ev.x != null) { n.x = ev.x; n.y = ev.y; }
  n.t = ev.t;
  const moved = Math.hypot(n.x - n.x0, n.y - n.y0);
  if (ev.type === 'cancel') return { ...n, phase: 'done', result: { kind: 'cancel' } };

  if (g.phase === 'pressed') {
    n.hold = Math.min(1, (ev.t - g.t0) / o.holdMs);
    if (ev.type === 'release') return { ...n, phase: 'done', result: { kind: 'click' } };
    if (moved > o.slop) {
      // before the hold completes, a move in the Deck reorders; elsewhere it
      // grabs at once (the AppStack has no order of its own)
      n.phase = g.source.pile === 'deck' ? 'reorder' : 'grabbed';
      return n;
    }
    if (n.hold >= 1) n.phase = 'grabbed';
    return n;
  }
  if (g.phase === 'reorder') {
    if (ev.type === 'release') return { ...n, phase: 'done', result: { kind: 'reorder' } };
    if ((ev.outside ?? 0) > o.breakout) n.phase = 'grabbed';
    return n;
  }
  if (g.phase === 'grabbed') {
    if (ev.type === 'release') return { ...n, phase: 'done', result: { kind: 'drop' } };
    return n;
  }
  return n;
}

// The insertion index for a pointer at u, among cards as { id, u } (the
// carried one is already out of its slot).
export function slotAt(cards, u, exceptId = null) {
  let at = 0;
  for (const c of cards) if (c.id !== exceptId && c.u < u) at++;
  return at;
}
