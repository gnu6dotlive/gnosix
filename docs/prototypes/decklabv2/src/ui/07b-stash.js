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
  notify(null, t('arm.armed'), armLabel(key), 'cards');
}
function armLocal(key) {
  if (S.hand.includes(key)) return; // already armed on every screen
  const list = handLocalList();
  if (list.includes(key)) return;
  S.handLocal[S.screen] = withLocalArm(list, key);
  notify(null, t('arm.armedHere'), armLabel(key), 'cards');
}
function disarm(key) {
  const anywhere = S.hand.includes(key) || Object.values(S.handLocal).some(l => l.includes(key));
  if (!anywhere) return;
  S.hand = S.hand.filter(k => k !== key);
  for (const s of Object.keys(S.handLocal)) S.handLocal[s] = S.handLocal[s].filter(k => k !== key);
  delete S.armMode[key];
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
const armLabel = key => key.startsWith('joker:') ? macroName(key.slice(6)) : appName(APP[key]);
function setArmMode(key, mode) { S.armMode[key] = mode; }

const foldFlying = new Set();   // stash keys whose card is still in the air
// Fold a window into the stash (Super+Tab, Super+right click, a drop in the pocket).
function stashWin(id) {
  const w = S.wm.windows[id];
  if (!w || w.ws === STASH) return false;
  const from = drawnRects[id] ? { ...drawnRects[id] } : null;
  stashWindow(S.wm, id);
  setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null);
  if (from && !P.reduced) foldFlight(id, from, () => foldedCardRect(id), true);
  renderBarSoon();
  return true;
}
// Draw a folded window back: here (J2), at a drop hint if any; its card unfolds
// into the window, which shows only once the flight lands.
function drawFolded(id, ws, hint, opts = {}) {
  const from = foldedCardRect(id);
  if (!drawWindow(S.wm, id, ws, hint, !opts.silent)) return null;
  if (!opts.silent) setKeyboard('win:' + id);
  const to = layoutWorkspace(S.wm, ws, winArea())[id];
  const A = ensureWinEl(S.wm.windows[id]);
  if (from && to && !P.reduced && !opts.silent) {
    // the card is the flight now: it leaves the pocket at once, not by sinking
    const rec = dk.dom.get('stash:' + id);
    if (rec) { rec.el.remove(); dk.dom.delete('stash:' + id); dk.em.delete('stash:' + id); }
    A.hidden = true;
    foldFlight(id, from, () => to, false, () => { A.hidden = false; A.x.snapTo(to.x); A.y.snapTo(to.y); A.w.snapTo(to.w); A.h.snapTo(to.h); A.a.snapTo(1); A.s.snapTo(1); });
  }
  renderBarSoon();
  return id;
}
function foldedCardRect(id) {
  const el = document.querySelector(`#deck [data-key="stash:${CSS.escape(id)}"]`);
  if (el) return elRect(el);
  const L = lastFrame?.L, g = lastFrame?.g;
  if (L?.pocket) { const [x, y] = toScreen(g.F, (L.pocket.a + L.pocket.b) / 2, L.pocket.top / 2); return { x: x - 20, y: y - 12, w: 40, h: 24 }; }
  return null;
}

// One flight, two faces: the window (its real content, scaled) and the folded card.
// fold: window → card, the card face shows past the middle; unfold: the reverse.
function foldFlight(id, from, toFn, folding, onEnd) {
  const w = S.wm.windows[id];
  if (!w) return;
  const key = 'stash:' + id;
  const el = document.createElement('div');
  el.className = 'flight fold';
  const ww = folding ? from.w : toFn().w, wh = folding ? from.h : toFn().h;
  el.innerHTML = `<div class="ff-win" style="width:${ww}px;height:${wh}px">${windowContent(w)}</div><div class="ff-card">${cardHTML({ key: 'fly:' + id, kind: 'folded', win: id, app: w.app }, [100, 52])}</div>`;
  $('#flights').appendChild(el);
  if (folding) foldFlying.add(key);
  flights.push({ el, fold: true, folding, from, toFn, t0: now(), dur: P.flightMs * .9, ww, wh, onEnd: () => { foldFlying.delete(key); onEnd && onEnd(); } });
}
function foldFrame(F, p) {
  const to = F.toFn() || F.from, e = ease(p);
  const x = lerp(F.from.x, to.x, e), y = lerp(F.from.y, to.y, e), w = lerp(F.from.w, to.w, e), h = lerp(F.from.h, to.h, e);
  // the fold: it turns about its long axis; past the middle the other face shows
  const turn = folding => (folding ? e : 1 - e);
  const tq = turn(F.folding), cardSide = tq > .5;
  const rx = (cardSide ? 180 - 180 * tq : 180 * tq) * .5;
  F.el.style.transform = `translate(${x}px,${y}px) perspective(900px) rotateX(${rx}deg)`;
  F.el.style.width = w + 'px'; F.el.style.height = h + 'px';
  const win = F.el.firstElementChild, card = F.el.lastElementChild;
  win.style.display = cardSide ? 'none' : 'block';
  card.style.display = cardSide ? 'block' : 'none';
  win.style.transform = `scale(${w / F.ww},${h / F.wh})`;
  card.firstElementChild.style.transform = `scale(${w / 100},${h / 52})`;
}
