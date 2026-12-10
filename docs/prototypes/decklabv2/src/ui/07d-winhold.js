/* ---------- Super+hold on a window: it becomes a card in the hand ----------
   Super+press without moving fills a timer ring around the pointer; moving
   first is the plain Super+drag move (bindm movewindow). Once the ring is full
   the window folds into its card under the pointer (contract
   desktop.window -> held.card) and is held like any card: dropped in the Deck
   it stays stashed, on a tile it is drawn there (exact preview), on a Bar
   workspace it goes there, on the discard (held) it closes; released on
   nothing, or Escape, it unfolds back exactly where it was. */

let winHeld = null;   // { id, ws, snap } while a window is held as a card

function startWinHold(id, x, y, ev, plain = false) {
  drag = { kind: 'win-hold', id, x0: x, y0: y, t0: now(), ev: { shiftKey: ev.shiftKey }, plain };
}
// A right click while the window is a card sends it to the cache, the same
// landing as a drop in the pocket but without having to aim at the Deck.
function stashHeldWindowCard() {
  if (!winHeld || !gesture?.fromWindow) return false;
  finishGesture({ source: gesture.source, result: { kind: 'drop', target: { kind: 'deck', group: 'stash' } }, armed: false });
  return true;
}
// Called every frame: the ring, then the grab when it is full.
function winHoldTick() {
  if (!drag || drag.kind !== 'win-hold') return;
  const ring = $('#holdRing'), p = clamp((now() - drag.t0) / P.winHoldMs, 0, 1);
  if (p > .22) {
    ring.style.display = 'block';
    ring.style.transform = `translate(${pointer[0] - 22}px,${pointer[1] - 22}px)`;
    ring.querySelector('.p').style.strokeDashoffset = (119.4 * (1 - p)).toFixed(1);
  }
  if (p >= 1) { ring.style.display = 'none'; grabWindowAsCard(drag.id); }
}
// Moved before the ring is full: it was a move, not a hold.
function winHoldMoved(x, y) {
  if (Math.hypot(x - drag.x0, y - drag.y0) < P.slop) return false;
  const id = drag.id, w = S.wm.windows[id], r = drawnRects[id];
  $('#holdRing').style.display = 'none';
  // a plain press that moves first was a drag, not a hold: the window's move
  // stays on Super+drag, so there is nothing to carry
  if (drag.plain) { drag = null; return true; }
  if (!w || !r) { drag = null; return true; }
  drag = { kind: 'win-move', id, gx: (drag.x0 - r.x) / r.w, gy: (drag.y0 - r.y) / r.h, rw: r.w, rh: r.h, floating: w.floating, ox: w.float?.x, oy: w.float?.y, x0: drag.x0, y0: drag.y0, snap: snapshotLayout(S.wm, w.ws), hintKey: null };
  dragMove(x, y);
  return true;
}

function grabWindowAsCard(id) {
  const w = S.wm.windows[id], from = drawnRects[id] ? { ...drawnRects[id] } : null;
  drag = null;
  if (!w || !from) return;
  winHeld = { id, ws: w.ws, snap: snapshotLayout(S.wm, w.ws) };
  // the window leaves its tile now (the mosaic closes the gap) and is the card in the hand
  stashWindow(S.wm, id);
  const item = { key: 'stash:' + id, kind: 'folded', win: id, app: w.app, group: 'stash' };
  const [x, y] = pointer;
  gesture = { ...press({ pile: 'desktop', group: 'stash', key: item.key, item }, x, y, now()), phase: 'grabbed', grabDx: 0, grabDy: 0, shift: false, fromWindow: true };
  held.x.snapTo(x); held.y.snapTo(y); held.rot.snapTo(0); held.sc.snapTo(1);
  onGrab();
  const [cw, ch] = itemDims(item);
  play('desktop.window', 'held.card', {
    key: 'win:' + id, source: from,
    target: () => ({ x: held.x.v - cw / 2, y: held.y.v - ch / 2, w: cw, h: ch, rot: held.rot.v }),
    faces: { from: windowFace(w, from), to: cardFace(item, [cw, ch]) },
    hold: on => { held.hidden = on; },
  });
  renderBarSoon();
}

// The held window's drop. Returns true when it handled it.
function finishWindowCard(done) {
  if (!winHeld || done.source.pile !== 'desktop') return false;
  const { id, ws, snap } = winHeld, res = done.result, tgt = res.target;
  winHeld = null;
  const back = () => { if (drawWindow(S.wm, id, ws, null, true)) restoreLayout(S.wm, ws, snap); setKeyboard('win:' + id); };
  const fromHeld = { x: held.x.v - held.cw / 2, y: held.y.v - held.ch / 2, w: held.cw * held.sc.v, h: held.ch * held.sc.v, rot: held.rot.v };
  if (res.kind === 'cancel' || !tgt) {
    // released on nothing: it unfolds back where it was
    const w = S.wm.windows[id], A = ensureWinEl(w), item = { key: 'stash:' + id, kind: 'folded', win: id, app: w.app };
    back();
    const target = () => layoutWorkspace(S.wm, ws, winArea())[id];
    play('held.card', 'desktop.window', { key: 'win:' + id, source: fromHeld, target, faces: { from: cardFace(item, [held.cw, held.ch]), to: windowFace(w, target() || fromHeld) }, hold: on => { A.hidden = on; } });
    return true;
  }
  if (tgt.kind === 'deck' || tgt.kind === 'appstack') {
    // into the Deck: it stays stashed, its card settles in the pocket
    const w = S.wm.windows[id], item = { key: 'stash:' + id, kind: 'folded', win: id, app: w.app };
    const key = 'stash:' + id;
    play('held.card', 'deck.stash.card', { key: 'win:' + id, source: fromHeld, target: () => foldedCardRect(id), faces: { from: cardFace(item, [held.cw, held.ch]), to: cardFace(item, [held.cw, held.ch]) }, hold: on => (on ? foldFlying.add(key) : foldFlying.delete(key)) });
    return true;
  }
  const info = cardInfo(done.source);
  const act = resolveDrop(info, { pile: 'desktop', group: 'stash' }, tgt, {}, cardPrefs(), done.armed);
  if (act.action === 'draw') { drawFolded(id, act.ws, act.hint, { silent: act.silent }); if (tgt.rect) recordLanding('card', tgt.rect, id, act.ws); }
  else if (act.action === 'close-instance') { closeWindow(S.wm, id); notify(null, t('drop.instanceClosed'), appName(APP[info.app]), 'trash'); }
  else back();
  return true;
}
