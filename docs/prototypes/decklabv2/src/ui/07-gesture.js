/* ---------- the card gesture: hold, grab, drop & execute ---------- */

let gesture = null;
let flights = [];
const held = { x: new Spring(0), y: new Spring(0), rot: new Spring(0), sc: new Spring(1), shown: false };
const prev = { x: new Spring(0), y: new Spring(0), w: new Spring(0), h: new Spring(0), a: new Spring(0) };

function cardPrefs() {
  return { ...CARD_PREFS, holdMs: P.holdMs, slop: P.slop, breakout: P.breakout, discardDwellMs: P.discardDwellMs };
}
function evPoint(ev) { const r = $('#screen').getBoundingClientRect(); return [(ev.clientX - r.left) / scale, (ev.clientY - r.top) / scale]; }

function startGesture(source, ev) {
  const [x, y] = evPoint(ev);
  // where the card sits now, so it lifts from there
  let cx = x, cy = y;
  if (source.el) { const r = elRect(source.el); cx = r.x + r.w / 2; cy = r.y + r.h / 2; }
  gesture = press(source, x, y, now());
  gesture.grabDx = x - cx; gesture.grabDy = y - cy;
  gesture.shift = ev.shiftKey;
  held.x.snapTo(cx); held.y.snapTo(cy); held.rot.snapTo(0); held.sc.snapTo(1);
  ev.preventDefault();
}

function cardInfo(src) {
  const it = src.item, group = src.group || null;
  if (it.kind === 'app') return { kind: 'app', id: it.app, armed: isArmed(it.app), group };
  if (it.kind === 'joker') return { kind: 'joker', id: it.id, armed: isArmed(it.key), group };
  if (it.kind === 'folded') return { kind: 'folded', id: it.key, win: it.win, app: it.app, group };
  return { kind: 'module', id: it.key, group };
}

// What is under (x, y) for the held card.
function targetAt(x, y) {
  const G = gesture, info = cardInfo(G.source), f = lastFrame;
  if (!f) return null;
  const d = EXT.discard;
  if (d.kind && d.rect && contains(inflate(d.rect, 10), x, y)) return { kind: 'discard' };
  const p = EXT.deck;
  if (p.kind && p.rect && contains(p.rect, x, y)) return p.kind === 'appstack' ? { kind: 'appstack' } : null;
  for (const el of document.querySelectorAll('#bar [data-ws]')) {
    const r = inflate(elRect(el), 6);
    if (contains(r, x, y)) return info.kind === 'module' ? null : { kind: 'workspace', ws: el.dataset.ws === 'special' ? SPECIAL : +el.dataset.ws };
  }
  if (EXT.bar.kind && EXT.bar.rect && contains(EXT.bar.rect, x, y)) return null;
  const h = hitDeck(f.g, f.L, f.prof, x, y);
  const [u, v] = toSide(f.g.F, x, y);
  if (v <= f.prof.baseH(u) + 14 && v >= -40 && u >= f.L.start - 30 && u <= f.L.start + f.L.total + 30) {
    const group = deckGroupFor(G.source, info);
    return { kind: 'deck', group, index: deckIndexAt(f.L, group, u, G.source.key) };
  }
  const R = f.g.R;
  if (x < R.x0 || x > R.x1 || y < R.y0 || y > R.y1 || h.over) return null;
  if (info.kind === 'module') return null;
  const ws = currentWs(S.wm), area = winArea();
  // a folded card is a window: it shows where it will be drawn as the window itself
  const moving = info.kind === 'folded' ? info.win : null;
  const dh = dropHint(S.wm, ws, area, clamp(x, area.x + 1, area.x + area.w - 1), clamp(y, area.y + 1, area.y + area.h - 1), moving, P.groupBar + P.borderSize);
  return { kind: 'desktop', ws, hint: dh.hint, rect: dh.rect, moving };
}
// The pile a card reorders in, or is armed into: each kind keeps to its own place.
function deckGroupFor(src, info = cardInfo(src)) {
  if (src.group) return src.group;
  return info.kind === 'module' ? 'modules' : info.kind === 'folded' ? 'stash' : 'hand';
}
const inflate = (r, d) => ({ x: r.x - d, y: r.y - d, w: r.w + 2 * d, h: r.h + 2 * d });
function lastWindowOf(app) { return S.wm.history.find(id => S.wm.windows[id]?.app === app) || windowsOf(app)[0]?.id || null; }

function gestureMove(x, y, shift) {
  const G = gesture, f = lastFrame;
  if (!G || G.phase === 'done') return;
  G.shift = shift;
  let outside = 0;
  if (f) { const [u, v] = toSide(f.g.F, x, y); outside = Math.max(0, v - f.prof.baseH(u), f.L.start - u, u - (f.L.start + f.L.total)); }
  const ev = { type: 'move', x, y, t: now(), outside };
  if (G.phase === 'grabbed') ev.target = targetAt(x, y);
  gesture = { ...step(G, ev, cardPrefs()) };
  if (gesture.phase === 'reorder' && f) {
    const [u] = toSide(f.g.F, x, y);
    const group = deckGroupFor(G.source);
    gesture.reorderTarget = { kind: 'deck', group, index: deckIndexAt(f.L, group, u, G.source.key) };
  }
  if (gesture.phase === 'grabbed' && G.phase !== 'grabbed') onGrab();
  if (gesture.phase === 'grabbed') closeGrabSurfaceIfLeft();
}
function gestureTick() {
  const G = gesture;
  if (!G || G.phase === 'done') return;
  if (G.keyboard) {
    const tg = G.kbTargets[G.kbIndex], [x, y] = tg.point();
    gesture = { ...step(G, { type: 'move', x, y, t: now(), target: targetAt(x, y) }, cardPrefs()) };
    return;
  }
  const before = G.phase;
  gesture = { ...step(G, { type: 'tick', t: now(), target: G.phase === 'grabbed' && pointer ? targetAt(pointer[0], pointer[1]) : undefined }, cardPrefs()) };
  if (gesture.phase === 'grabbed' && before !== 'grabbed') onGrab();
  if (gesture.phase === 'grabbed') closeGrabSurfaceIfLeft();
}
let grabExitSlot = null; // surface holding the grabbed card: closes when the pointer leaves it

function onGrab() {
  openSurface('discard', { hot: false, dwell: 0, label: t('discard.hint') });
  if (P.closeOnGrab === false) {
    if (EXT.deck.kind === 'tab' || EXT.deck.kind === 'sheet') closeSurface('deck');
  } else closeSurfacesAroundGrab();
  rerenderKind('appstack');
}

// Grabbed & held: every open Gnosix surface closes, except the one the
// card was grabbed from (the AppStack stays up while the pointer is
// inside it, so its cards remain grabbable and droppable-to-disarm);
// that one closes as soon as the pointer exits its bounds.
function closeSurfacesAroundGrab() {
  const srcEl = gesture?.source?.el;
  grabExitSlot = null;
  for (const slot of ['deck', 'bar']) {
    const e = EXT[slot];
    if (!e.kind) continue;
    if (srcEl && e.el.contains(srcEl)) { grabExitSlot = slot; continue; }
    closeSurface(slot);
  }
}
function closeGrabSurfaceIfLeft() {
  if (!grabExitSlot || gesture?.keyboard) return;
  const e = EXT[grabExitSlot];
  if (!e?.kind) { grabExitSlot = null; return; }
  if (pointer && e.rect && !contains(e.rect, pointer[0], pointer[1])) {
    closeSurface(grabExitSlot);
    grabExitSlot = null;
  }
}
function gestureRelease() {
  const G = gesture;
  if (!G) return;
  const done = step(G, { type: 'release', t: now(), x: G.x, y: G.y, target: G.phase === 'grabbed' ? G.target : undefined }, cardPrefs());
  finishGesture(done);
}
function cancelGesture() {
  if (!gesture) return;
  finishGesture(step(gesture, { type: 'cancel', t: now() }, cardPrefs()));
}

function finishGesture(done) {
  const src = done.source, info = cardInfo(src), res = done.result;
  grabExitSlot = null;
  closeSurface('discard');
  if (res.kind === 'click') {
    gesture = null; held.shown = false;
    activateCardItem(src.item, src.pile, false, !!done.shift);
    return;
  }
  if (res.kind === 'reorder') { applyDeckMove(src, done.reorderTarget); gesture = null; held.shown = false; return; }
  if (res.kind === 'cancel') { flyBack(src); gesture = null; return; }
  const tgt = res.target;
  const act = resolveDrop(info, { ...src, group: deckGroupFor(src, info) }, tgt, { shift: done.shift }, cardPrefs(), done.armed);
  const [hw, hh] = [held.cw || lastFrame.L.cw, held.ch || lastFrame.L.ch];
  const from = { x: held.x.v, y: held.y.v, w: hw * held.sc.v, h: hh * held.sc.v, rot: held.rot.v };
  gesture = null; held.shown = false;
  switch (act.action) {
    case 'reorder': applyDeckMove(src, tgt); break;
    case 'arm': arm(src.item.kind === 'joker' ? src.key : info.id, act.to); break;
    case 'disarm': disarm(src.item.kind === 'joker' ? src.key : info.id); break;
    case 'draw': drawFolded(info.win, act.ws, act.hint, { silent: act.silent }); if (tgt.rect) recordLanding('card', tgt.rect, info.win, act.ws); break;
    case 'close-instance': closeWindow(S.wm, info.win); notify(null, t('drop.instanceClosed'), itemLabel(src.item), 'trash'); break;
    case 'launch': case 'run-macro': {
      const rect = tgt.kind === 'desktop' ? tgt.rect : null;
      const exec = fromRect => {
        const where = { ws: act.ws, hint: act.hint, silent: act.silent, fromRect };
        if (act.action === 'launch') { const id = launchApp(info.id, where); if (rect) recordLanding('card', rect, id, act.ws); }
        else runMacro(info.id, where);
        renderBarSoon();
      };
      if (rect && !P.reduced) fly(src, from, rect, () => exec(rect), act.action !== 'run-macro');
      else if (tgt.kind === 'workspace' && !P.reduced) fly(src, from, wsDotRect(act.ws), () => exec(null), false, true);
      else exec(null);
      break;
    }
    default: flyBack(src, from);
  }
 
  rerenderKind('appstack');
}
function wsDotRect(ws) { const el = document.querySelector(`#bar [data-ws="${ws === SPECIAL ? 'special' : ws}"]`); return el ? elRect(el) : { x: 0, y: 0, w: 10, h: 10 }; }

// Reorder inside the card's own pile: the hand, the modules, or the stash.
function applyDeckMove(src, tgt) {
  if (!tgt || tgt.kind !== 'deck') return;
  const key = src.key;
  if (tgt.group === 'stash') { if (src.item.win) reorderStash(S.wm, src.item.win, tgt.index); return; }
  const name = tgt.group === 'modules' ? 'modules' : 'hand';
  if (!S[name].includes(key)) return;
  const list = S[name].filter(k => k !== key);
  list.splice(clamp(tgt.index, 0, list.length), 0, key);
  S[name] = list;
}

/* ---------- flights ---------- */
function fly(src, from, to, onEnd, morph = true, shrink = false) {
  const el = document.createElement('div');
  el.className = 'flight';
  const [cw, ch] = cardDims();
  el.innerHTML = `<div class="fc">${cardHTML(src.item, [cw, ch])}</div><div class="fw">${src.item.app ? ico(APP[src.item.app].icon, 40, APP[src.item.app].color) : ico('joker', 40, '#f5b2e0')}</div>`;
  $('#flights').appendChild(el);
  flights.push({ el, from, to, t0: now(), dur: P.flightMs, onEnd, morph: morph && P.flip, shrink, cw, ch });
}
function flyBack(src, from) {
  const f = lastFrame;
  if (!f || P.reduced) { held.shown = false; return; }
  let to = null;
  if (src.pile === 'deck') {
    const c = f.L.cards.find(c => c.it.key === src.key);
    if (c) { const [x, y] = toScreen(f.g.F, c.u, c.v); to = { x: x - f.L.cw / 2, y: y - f.L.ch / 2, w: f.L.cw, h: f.L.ch }; }
  } else if (src.el && document.body.contains(src.el)) to = elRect(src.el);
  from = from || { x: held.x.v, y: held.y.v, w: f.L.cw, h: f.L.ch, rot: held.rot.v };
  if (to) fly(src, from, to, () => { }, false);
}
function flightsFrame() {
  const t0 = now();
  flights = flights.filter(F => {
    const p = clamp((t0 - F.t0) / F.dur, 0, 1), e = ease(p);
    if (F.fold) {
      foldFrame(F, p);
      if (p >= 1) { F.el.remove(); F.onEnd && F.onEnd(); return false; }
      return true;
    }
    const cx = lerp(F.from.x, F.to.x + F.to.w / 2, e), cy = lerp(F.from.y, F.to.y + F.to.h / 2, e);
    let w, h, rotY = 0, card = 1;
    if (F.morph) {
      // the card turns over, and its back opens into the window it becomes
      const m = clamp((p - .45) / .55, 0, 1), me = ease(m);
      w = lerp(F.cw, F.to.w, me); h = lerp(F.ch, F.to.h, me);
      rotY = p < .45 ? 180 * ease(p / .45) * .5 : 90 - 90 * ease(m);
      card = p < .45 ? 1 : 0;
    } else if (F.shrink) { w = lerp(F.cw, F.cw * .3, e); h = lerp(F.ch, F.ch * .3, e); }
    else { w = lerp(F.from.w, F.to.w, e); h = lerp(F.from.h, F.to.h, e); }
    const rot = lerp(F.from.rot || 0, 0, e);
    F.el.style.width = w + 'px'; F.el.style.height = h + 'px';
    F.el.style.transform = `translate(${cx - w / 2}px,${cy - h / 2}px) rotate(${rot}deg) rotateY(${rotY}deg)`;
    F.el.classList.toggle('win-side', card === 0);
    if (card === 0) F.el.style.background = `linear-gradient(${P.gradAngle}deg, ${P.activeA}, ${P.activeB})`;
    if (p >= 1) { F.el.remove(); F.onEnd && F.onEnd(); return false; }
    return true;
  });
}

/* ---------- the held card, the hold ring, the drop preview ---------- */
function heldFrame(dt) {
  const G = gesture, el = $('#held'), ring = $('#holdRing');
  // hold progress around the pointer
  if (G && G.phase === 'pressed' && G.hold > .12 && !G.keyboard) {
    ring.style.display = 'block';
    ring.style.transform = `translate(${G.x - 22}px,${G.y - 22}px)`;
    ring.querySelector('.p').style.strokeDashoffset = (119.4 * (1 - G.hold)).toFixed(1);
  } else ring.style.display = 'none';
  if (!G || (G.phase !== 'grabbed' && G.phase !== 'reorder')) {
    el.style.display = 'none'; held.shown = false; prev.a.t = 0;
  } else {
    if (!held.shown) {
      const [cw, ch] = cardDims();
      const [iw, ih] = G.source.pile === 'deck' ? itemDims(G.source.item) : [cw, ch];
      el.innerHTML = cardHTML(G.source.item, [iw, ih]);
      el.style.width = iw + 'px'; el.style.height = ih + 'px';
      held.shown = true; held.cw = iw; held.ch = ih;
    }
    const tgt = G.phase === 'reorder' ? G.reorderTarget : G.target;
    let tx, ty;
    if (G.keyboard) { [tx, ty] = G.kbTargets[G.kbIndex].point(); }
    else { tx = G.x - G.grabDx * .4; ty = G.y - G.grabDy * .4; }
    held.x.t = tx; held.y.t = ty;
    const k = G.keyboard ? 260 : 2400;
    held.x.step(dt, k, 1, P.reduced); held.y.step(dt, k, 1, P.reduced);
    // the card tilts with its speed, like a card in the hand
    held.rot.t = G.keyboard ? 0 : clamp(G.vx * P.tilt * .012, -16, 16);
    held.rot.step(dt, 380, .7, P.reduced);
    held.sc.t = G.phase === 'reorder' ? 1.05 : tgt?.kind === 'desktop' ? .9 : tgt?.kind === 'discard' ? .8 : 1.14;
    held.sc.step(dt, 500, .8, P.reduced);
    el.style.display = 'block';
    el.style.transform = `translate(${held.x.v - held.cw / 2}px,${held.y.v - held.ch / 2}px) rotate(${held.rot.v}deg) scale(${held.sc.v})`;
    el.classList.toggle('over-discard', tgt?.kind === 'discard');
    el.classList.toggle('armed', !!G.armed);
    // the discard zone answers
    const d = EXT.discard;
    if (d.kind) {
      const hot = tgt?.kind === 'discard', dwell = hot ? clamp(G.dwell / P.discardDwellMs, 0, 1) : 0;
      const info = cardInfo(G.source);
      const label = !hot ? t('discard.hint') : G.armed ? t(info.kind === 'folded' ? 'discard.closeInstance' : info.armed ? 'discard.disarm' : 'discard.nothing') : t('discard.hold');
      const sig = `${hot}|${G.armed}|${Math.round(dwell * 20)}|${label}`;
      if (d.sig !== sig) { d.sig = sig; d.item = { hot, armed: G.armed, dwell, label }; renderSurface('discard'); d.target = surfaceTarget('discard', 'discard', d.item); d.span.t = d.target.span; d.ext.t = d.target.ext; }
    }
    // drop preview: the exact rect the window will take
    if (tgt?.kind === 'desktop' && tgt.rect) {
      const r = tgt.rect;
      if (prev.a.v < .05) { prev.x.snapTo(r.x); prev.y.snapTo(r.y); prev.w.snapTo(r.w); prev.h.snapTo(r.h); }
      prev.x.t = r.x; prev.y.t = r.y; prev.w.t = r.w; prev.h.t = r.h; prev.a.t = 1;
      $('#preview').dataset.mode = tgt.moving ? 'move' : 'new';
    } else prev.a.t = 0;
  }
  if (drag && drag.kind === 'win-move' && drag.hint) {
    const r = drag.hint.rect;
    if (prev.a.v < .05) { prev.x.snapTo(r.x); prev.y.snapTo(r.y); prev.w.snapTo(r.w); prev.h.snapTo(r.h); }
    prev.x.t = r.x; prev.y.t = r.y; prev.w.t = r.w; prev.h.t = r.h; prev.a.t = 1;
    $('#preview').dataset.mode = 'move';
  } else if (!G) prev.a.t = 0;
  for (const s of [prev.x, prev.y, prev.w, prev.h]) s.step(dt, 700, 1, P.reduced);
  prev.a.step(dt, 500, 1, P.reduced);
  const pe = $('#preview');
  pe.style.opacity = prev.a.v.toFixed(3);
  pe.style.display = prev.a.v > .01 ? 'block' : 'none';
  Object.assign(pe.style, { transform: `translate(${prev.x.v}px,${prev.y.v}px)`, width: prev.w.v + 'px', height: prev.h.v + 'px', borderRadius: P.winRounding + 'px' });
}

/* ---------- the keyboard path: Space grabs, arrows choose, Enter drops ---------- */
function keyboardGrab(it, pile) {
  const f = lastFrame;
  let el = null;
  if (pile === 'deck') el = $(`#deck [data-key="${CSS.escape(it.key)}"]`);
  else el = document.querySelector(`[data-as="${CSS.escape(it.key)}"] .card`);
  const r = el ? elRect(el) : { x: W / 2, y: H / 2, w: 0, h: 0 };
  gesture = press({ pile, key: it.key, item: it, el }, r.x + r.w / 2, r.y + r.h / 2, now());
  gesture = { ...gesture, phase: 'grabbed', keyboard: true, grabDx: 0, grabDy: 0, shift: false };
  held.x.snapTo(r.x + r.w / 2); held.y.snapTo(r.y + r.h / 2); held.sc.snapTo(1); held.rot.snapTo(0);
  gesture.kbTargets = keyboardTargetList();
  gesture.kbIndex = Math.max(0, gesture.kbTargets.findIndex(x => x.key.startsWith('desk')));
  onGrab();
}
function keyboardTargetList() {
  const out = [], area = winArea(), ws = currentWs(S.wm), rects = layoutWorkspace(S.wm, ws, area);
  const ids = tiledIds(S.wm, ws);
  if (!ids.length) out.push({ key: 'desk:empty', point: () => [area.x + area.w / 2, area.y + area.h / 2] });
  for (const id of ids) {
    const r = rects[id];
    if (!r) continue;
    for (const [s, fx, fy] of [['l', .12, .5], ['r', .88, .5], ['t', .5, .12], ['b', .5, .88]]) out.push({ key: `desk:${id}:${s}`, point: () => [r.x + r.w * fx, r.y + r.h * fy] });
  }
  for (let n = 1; n <= usedWorkspaces().max; n++) out.push({ key: 'ws:' + n, point: () => { const q = wsDotRect(n); return [q.x + q.w / 2, q.y + q.h / 2]; } });
  if (EXT.deck.kind === 'appstack') out.push({ key: 'appstack', point: () => { const q = EXT.deck.rect; return [q.x + q.w / 2, q.y + q.h / 2]; } });
  const f = lastFrame;
  const pins = () => f.L.cards.filter(c => c.it.group === 'hand' && c.it.kind !== 'gap' && c.it.kind !== 'token');
  for (let i = 0; i <= handView().length; i++) out.push({ key: 'deck:' + i, point: () => {
    const L = lastFrame.L, g = lastFrame.g, list = pins();
    const a = list[i - 1], b = list[i];
    const u = a && b ? (a.u + b.u) / 2 : a ? a.u + L.ts * .6 : b ? b.u - L.ts * .6 : L.start + 20;
    return toScreen(g.F, u, P.pad + L.ns / 2);
  } });
  out.push({ key: 'discard', point: () => { const q = EXT.discard.rect || { x: 0, y: 0, w: 0, h: 0 }; return [q.x + q.w / 2, q.y + q.h / 2]; } });
  return out;
}
function keyboardGestureKey(ev) {
  const G = gesture;
  if (!G || !G.keyboard) return false;
  ev.preventDefault();
  if (ev.key === 'Escape') { cancelGesture(); return true; }
  if (ev.key === 'Enter' || ev.key === ' ') { const [x, y] = G.kbTargets[G.kbIndex].point(); gesture.x = x; gesture.y = y; gesture.target = targetAt(x, y); gestureRelease(); return true; }
  const d = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[ev.key];
  if (d) {
    G.kbTargets = keyboardTargetList();
    const cur = G.kbTargets.findIndex(x => x.key === G.kbKey);
    G.kbIndex = ((cur < 0 ? G.kbIndex : cur) + d + G.kbTargets.length) % G.kbTargets.length;
    G.kbKey = G.kbTargets[G.kbIndex].key;
    G.dwell = 0;
  }
  return true;
}
