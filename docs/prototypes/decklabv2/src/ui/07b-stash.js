/* ---------- the hand and the stash: arm, disarm, fold, draw ----------
   Decisions J1–J3, J9. A window folds into a card in the Deck's pocket and the
   card unfolds into the window: one object, seen in two states, never a cut. */

// J10: the hand is common to all screens; a card can also be armed
// on one screen only (handLocal[screen]). What a given screen's Deck
// shows is the common hand followed by its own local cards.
const handLocalList = (screen = S.screen) => S.handLocal[screen] || [];
const handView = (screen = S.screen) => mergedHand(S.hand, handLocalList(screen));
const isArmed = (key, screen) => handView(screen).includes(key);

function arm(key, at = S.hand.length) {
  // `at` indexes the common hand; a drop past its end still arms
  // common (arming on one screen only goes through the sheet, J10).
  if (S.hand.includes(key)) return;
  S.hand.splice(clamp(at, 0, S.hand.length), 0, key);
  // armed everywhere now: a local arming of the same card is redundant
  for (const s of Object.keys(S.handLocal)) S.handLocal[s] = S.handLocal[s].filter(k => k !== key);
  notify(null, t('arm.armed'), armLabel(key), 'cards');
}
function armLocal(key) {
  if (S.hand.includes(key)) return; // already armed on every screen
  const list = handLocalList();
  if (list.includes(key)) return;
  S.handLocal[S.screen] = withLocalArm(list, key);
  notify(null, t('arm.armedHere'), armLabel(key), 'cards');
}
// Disarm acts in the scope the card is seen in here: a card armed on this
// screen only leaves this screen (the others keep theirs); a common card
// leaves the common hand.
function disarm(key) {
  const local = handLocalList();
  if (!S.hand.includes(key) && local.includes(key)) S.handLocal[S.screen] = local.filter(k => k !== key);
  else if (S.hand.includes(key)) S.hand = S.hand.filter(k => k !== key);
  else return;
  if (!Object.keys(S.handLocal).some(s => isArmed(key, s)) && !S.hand.includes(key)) delete S.armMode[key];
  notify(null, t('arm.disarmed'), armLabel(key), 'arrow-down-to-arc');
}
// Reorder inside whichever list (common or this screen's local) holds the key.
function moveHandKey(key, dir) {
  const list = S.hand.includes(key) ? S.hand : handLocalList();
  const i = list.indexOf(key);
  if (i < 0) return;
  const j = clamp(i + dir, 0, list.length - 1);
  [list[i], list[j]] = [list[j], list[i]];
}
// Drag reorder: `at` indexes the hand as this screen sees it, without the
// dragged card. A card keeps its scope: a common card moves among the common
// ones, a local card among this screen's local ones.
function placeHandKey(key, at) {
  const common = S.hand.includes(key), local = handLocalList();
  if (!common && !local.includes(key)) return false;
  if (common) {
    const rest = S.hand.filter(k => k !== key);
    rest.splice(clamp(at, 0, rest.length), 0, key);
    S.hand = rest;
  } else {
    const rest = local.filter(k => k !== key);
    rest.splice(clamp(at - S.hand.length, 0, rest.length), 0, key);
    S.handLocal[S.screen] = rest;
  }
  return true;
}
// A card carried from another output's Deck into this one. A common card is
// already here (it only takes its place); a card local to the other output
// moves here, local to this one.
function carryHandCard(key, home, at) {
  if (S.hand.includes(key)) { placeHandKey(key, at); return; }
  S.handLocal[home] = (S.handLocal[home] || []).filter(k => k !== key);
  // the other output's keyboard may rest on the card that left
  const o = outputById(home);
  if (o) withOutput(o, () => { if (S.focus.keyboard === 'deck:' + key) setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null); });
  if (!handLocalList().includes(key)) S.handLocal[S.screen] = withLocalArm(handLocalList(), key);
  placeHandKey(key, at);
  notify(null, t('arm.movedHere'), armLabel(key), 'map-pin');
}
const armLabel = key => key.startsWith('joker:') ? macroName(key.slice(6)) : appName(APP[key]);
function setArmMode(key, mode) { S.armMode[key] = mode; }

const foldFlying = new Set();   // stash keys whose card is still in the air
const foldedItem = (id, w) => ({ key: 'stash:' + id, kind: 'folded', win: id, app: w.app, group: 'stash' });
// Fold a window into the stash (Super+Tab, Super+right click, a drop in the
// pocket): contract desktop.window -> deck.stash.card.
function stashWin(id) {
  const w = S.wm.windows[id];
  if (!w || w.ws === STASH) return false;
  const live = motionFlights.get('win:' + id);
  const from = live ? live.rect : drawnRects[id] ? { ...drawnRects[id] } : null;
  stashWindow(S.wm, id);
  setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null);
  const key = 'stash:' + id, it = foldedItem(id, w);
  if (from) play('desktop.window', 'deck.stash.card', {
    key: 'win:' + id, source: from, target: () => foldedCardRect(id),
    faces: { from: windowFace(w, from), to: cardFace(it, itemDims(it)) },
    hold: on => (on ? foldFlying.add(key) : foldFlying.delete(key)),
  });
  renderBarSoon();
  return true;
}
// Draw a folded window back: here (J2), at a drop hint if any. Contract
// deck.stash.card -> desktop.window; the window shows once the flight lands,
// and its rect is resolved every frame (the mosaic may reflow under it).
function drawFolded(id, ws, hint, opts = {}) {
  const live = motionFlights.get('win:' + id);
  const from = live ? live.rect : foldedCardRect(id);
  if (!drawWindow(S.wm, id, ws, hint, !opts.silent)) return null;
  if (!opts.silent) setKeyboard('win:' + id);
  const w = S.wm.windows[id], A = ensureWinEl(w), it = foldedItem(id, w);
  const target = () => { const v = S.wm.windows[id]; return v ? layoutWorkspace(S.wm, v.ws, winArea())[id] : null; };
  if (from && target() && !opts.silent) {
    // the card is the flight now: it leaves the pocket at once, not by sinking
    const rec = dk.dom.get('stash:' + id);
    if (rec) { rec.el.remove(); dk.dom.delete('stash:' + id); dk.em.delete('stash:' + id); }
    play('deck.stash.card', 'desktop.window', {
      key: 'win:' + id, source: from, target,
      faces: { from: cardFace(it, itemDims(it)), to: windowFace(w, target()) },
      hold: on => { A.hidden = on; },
      land: () => { const r = target(); if (r) { A.x.snapTo(r.x); A.y.snapTo(r.y); A.w.snapTo(r.w); A.h.snapTo(r.h); } A.a.snapTo(1); A.s.snapTo(1); },
    });
  }
  renderBarSoon();
  return id;
}
function foldedCardRect(id) {
  const el = $(`#deck [data-key="stash:${CSS.escape(id)}"]`);
  if (el) return elRect(el);
  const L = lastFrame?.L, g = lastFrame?.g;
  if (L?.pocket) { const [x, y] = toScreen(g.F, (L.pocket.a + L.pocket.b) / 2, L.pocket.top / 2); return { x: x - 20, y: y - 12, w: 40, h: 24 }; }
  return null;
}

