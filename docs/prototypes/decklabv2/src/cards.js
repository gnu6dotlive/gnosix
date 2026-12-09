// The card gesture: press → (click | reorder | hold) → grabbed → drop & execute.
// Pure: the page feeds pointer events and the target under the pointer; this
// module says what the card is doing and, at the end, what the drop means.

export const CARD_PREFS = {
  holdMs: 180,          // press-and-hold before the card lifts
  slop: 6,              // movement that still counts as a click
  breakout: 60,         // distance from the Deck that turns a reorder into a grab
  discardDwellMs: 700,  // hold over the discard zone before a close is armed
};

// source: { pile: 'deck' | 'appstack' | 'controls', index, card }
export function press(source, x, y, t) {
  return { phase: 'pressed', source, x0: x, y0: y, x, y, t0: t, t, hold: 0, vx: 0, vy: 0, target: null, dwell: 0, armed: false };
}

// event: { type: 'move' | 'tick' | 'release' | 'cancel', x, y, t, outside (distance from the Deck's body), target }
export function step(g, ev, prefs = CARD_PREFS) {
  if (!g || g.phase === 'done') return g;
  const n = { ...g };
  if (ev.x != null) {
    const dt = Math.max(1, ev.t - g.t);
    n.vx = 0.7 * g.vx + 0.3 * (ev.x - g.x) / dt * 1000;
    n.vy = 0.7 * g.vy + 0.3 * (ev.y - g.y) / dt * 1000;
    n.x = ev.x; n.y = ev.y;
  }
  n.t = ev.t;
  const moved = Math.hypot(n.x - g.x0, n.y - g.y0);
  if (ev.type === 'cancel') return { ...n, phase: 'done', result: { kind: 'cancel' } };

  if (g.phase === 'pressed') {
    n.hold = Math.min(1, (ev.t - g.t0) / prefs.holdMs);
    if (ev.type === 'release') return { ...n, phase: 'done', result: { kind: 'click' } };
    if (moved > prefs.slop) {
      // Before the hold completes: in the Deck a move reorders, elsewhere it grabs.
      n.phase = g.source.pile === 'deck' ? 'reorder' : 'grabbed';
      return n;
    }
    if (n.hold >= 1) n.phase = 'grabbed';
    return n;
  }

  if (g.phase === 'reorder') {
    if (ev.type === 'release') return { ...n, phase: 'done', result: { kind: 'reorder' } };
    if ((ev.outside ?? 0) > prefs.breakout) n.phase = 'grabbed';
    return n;
  }

  if (g.phase === 'grabbed') {
    const target = ev.target !== undefined ? ev.target : g.target;
    n.target = target;
    if (target && target.kind === 'discard') {
      n.dwell = (g.target && g.target.kind === 'discard' ? g.dwell : 0) + (ev.t - g.t);
      n.armed = n.dwell >= prefs.discardDwellMs;
    } else { n.dwell = 0; n.armed = false; }
    if (ev.type === 'release') return { ...n, phase: 'done', result: { kind: 'drop', target } };
    return n;
  }
  return n;
}

// While grabbed, does the card leave a ghost token in its Deck slot?
// Only when an armed card of the hand is away from every pile (decision Q6a).
export function showsToken(g) {
  if (!g || g.source.pile !== 'deck' || g.source.group !== 'hand') return false;
  if (g.phase !== 'grabbed') return false;
  const k = g.target && g.target.kind;
  return !(k === 'deck' || k === 'appstack');
}

// What a drop means (decisions J1–J3). The Deck knows nothing of what runs: its
// hand holds armed cards (apps, jokers), its stash holds folded windows.
// card: { kind: 'app' | 'joker' | 'module' | 'folded', id, armed, win }
// source: { pile: 'deck' | 'appstack', group: 'hand' | 'stash' | 'modules' }
// target kinds: deck { group, index } · appstack · desktop { ws, hint } · workspace { ws } · discard · null.
export function resolveDrop(card, source, target, mods = {}, prefs = CARD_PREFS, armed = false) {
  const back = { action: 'return' };
  if (!target) return back;
  const fromDeck = source.pile === 'deck';
  switch (target.kind) {
    case 'deck':
      if (fromDeck) return target.group === source.group ? { action: 'reorder', group: source.group, to: target.index } : back;
      if (card.kind === 'app' || card.kind === 'joker') return target.group === 'hand' ? { action: 'arm', id: card.id, kind: card.kind, to: target.index } : back;
      return back;
    case 'appstack':
      if (fromDeck && (card.kind === 'app' || card.kind === 'joker') && card.armed) return { action: 'disarm', id: card.id };
      return back;
    case 'desktop':
    case 'workspace': {
      const where = { ws: target.ws, hint: target.hint ?? null, silent: target.kind === 'workspace' };
      if (card.kind === 'joker') return { action: 'run-macro', id: card.id, ...where };
      // a drop always launches (J1): the per-card "join" mode is for clicks
      if (card.kind === 'app') return { action: 'launch', id: card.id, ...where, token: card.armed ? 'card' : 'vanish' };
      if (card.kind === 'folded') return { action: 'draw', id: card.win, ...where };
      return back;
    }
    case 'discard':
      if (!armed || card.kind === 'module') return back;
      if (card.kind === 'folded') return { action: 'close-instance', id: card.win };
      if ((card.kind === 'app' || card.kind === 'joker') && card.armed) return { action: 'disarm', id: card.id };
      return back;
  }
  return back;
}

// The keyboard path: Space grabs the focused card, arrows walk the targets in
// order, Enter drops, Escape returns it.
export function keyboardTargets(targets, current, dir) {
  if (!targets.length) return null;
  let i = targets.findIndex(t => t.key === current?.key);
  if (i < 0) return targets[0];
  i = (i + (dir > 0 ? 1 : -1) + targets.length) % targets.length;
  return targets[i];
}

// J10: the hand is common to every screen; cards armed on one screen
// only (handLocal[screen]) render after the common ones, and a key
// already in the common hand never appears twice.
export function mergedHand(common, local) {
  return [...common, ...(local || []).filter(k => !common.includes(k))];
}

export function withLocalArm(local, key) {
  return local && local.includes(key) ? local : [...(local || []), key];
}
