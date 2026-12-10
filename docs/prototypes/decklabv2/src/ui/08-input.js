/* ---------- input routing: nothing captures the pointer ---------- */

let drag = null;   // Super+drag on a window: { kind: 'win-move' | 'win-resize', ... }

function onPointerDown(ev) {
  const [x, y] = evPoint(ev);
  pointer = [x, y];
  // right-click during a move cancels it, whatever is under the pointer
  if (drag && drag.kind === 'win-move' && ev.button === 2) { ev.preventDefault(); cancelWinDrag(); return; }
  // a window already held as a card goes to the cache on a right click
  if (ev.button === 2 && winHeld && gesture?.fromWindow) { ev.preventDefault(); stashHeldWindowCard(); return; }
  if (policyPress(ev.target, ev)) return;
  if (S.locked) return;
  // inside a surface or the Bar: their own buttons handle it
  if (ev.target.closest('.surf, #bar')) return;
  const f = lastFrame;
  const h = f ? hitDeck(f.g, f.L, f.prof, x, y) : null;
  if (h && h.over && h.item && !superHeld(ev)) {
    const it = { ...h.item, label: itemLabel(h.item) };
    if (ev.button === 2) { if (it.kind !== 'sep') toggleSurface('sheet', it); return; }
    if (ev.button !== 0) return;
    setKeyboard(S.focus.keyboard?.startsWith('win:') ? S.focus.keyboard : S.focus.keyboard);
    startGesture({ pile: 'deck', group: it.group, key: it.key, item: it, el: $(`#deck [data-key="${CSS.escape(it.key)}"]`) }, ev);
    return;
  }
  if (h && h.over) return;
  // a group's tab: show that member
  const gt = ev.target.closest?.('[data-gtab]');
  if (gt && ev.button === 0 && !superHeld(ev)) { focusWin(gt.dataset.gtab); S.focus.by = 'ptr'; return; }
  // resize_on_border: the border and the grab area around it resize, without Super
  const be = P.resizeOnBorder && ev.button === 0 && !superHeld(ev) ? borderAt(x, y) : null;
  if (be) {
    ev.preventDefault();
    const w = S.wm.windows[be.id];
    focusWin(be.id); S.focus.by = 'ptr';
    drag = { kind: 'win-resize', id: be.id, lx: x, ly: y, edges: be.edges, floating: w.floating };
    return;
  }
  const wid = windowAt(x, y);
  if (!wid) return;
  if (superHeld(ev)) {
    ev.preventDefault();
    const w = S.wm.windows[wid], r = drawnRects[wid];
    focusWin(wid);
    // Super+left: held still, a timer ring turns the window into a card in the
    // hand (07d-winhold); moved first, it is the plain move (bindm movewindow)
    if (ev.button === 0) startWinHold(wid, x, y, ev);
    // Super+right: a brief click (under the drag threshold) folds the window into
    // the stash (bindc); a drag past the threshold resizes (bindm). Decision J9.
    else if (ev.button === 2) drag = { kind: 'win-resize', id: wid, lx: x, ly: y, x0: x, y0: y, super: true, moved: false };
    return;
  }
  const st = onPointer(S.focus, P.followMouse, 'click', { id: 'win:' + wid, kind: 'window' });
  S.focus.by = 'ptr'; S.focus.kbAt = null;
  if (st.keyboard !== S.focus.keyboard) setKeyboard(st.keyboard);
  // held still, the pointer turns the window into a card in the hand: no
  // modifier, the ring says when; a move first is not a hold
  if (ev.button === 0) startWinHold(wid, x, y, ev, true);
}

// The window whose border (plus Hyprland's extend_border_grab_area) is under (x, y),
// and which of its edges.
function borderAt(x, y) {
  const band = P.borderSize + 3, out = P.extendBorderGrab;
  let best = null, z = -1;
  for (const [id, r] of Object.entries(drawnRects)) {
    if (S.wm.windows[id]?.ws !== currentWs(S.wm) && !S.wm.windows[id]?.pinned) continue;
    if (!contains(inflate(r, out), x, y)) continue;
    const edges = { l: x < r.x + band, r: x > r.x + r.w - band, t: y < r.y + band, b: y > r.y + r.h - band };
    if (!(edges.l || edges.r || edges.t || edges.b) || r.z <= z) continue;
    // a point inside another window belongs to that window, not to this border
    const inner = windowAt(x, y);
    if (inner && inner !== id && contains(drawnRects[inner], x, y) && drawnRects[inner].z >= r.z) continue;
    best = { id, edges }; z = r.z;
  }
  return best;
}
const EDGE_CURSOR = e => (e.l && e.t) || (e.r && e.b) ? 'nwse-resize' : (e.r && e.t) || (e.l && e.b) ? 'nesw-resize' : e.l || e.r ? 'ew-resize' : 'ns-resize';

/* ---------- focus: the cursor first, the keyboard when the mouse rests ----------
   With follow_mouse 1 the node under a moving cursor takes the keyboard: windows,
   and (scope "all") the Deck's cards, the Bar's modules and the items of an open
   surface. A key that moves the focus pins it where the cursor rests: the cursor
   takes it back only once it has moved retakePx away (mouse_refocus on), or once it
   crosses into another node (mouse_refocus off). */
function hoverNode(x, y, target) {
  const all = P.cursorScope === 'all';
  if (target?.closest) {
    const sf = target.closest('.surf [data-fk]');
    if (sf) return all ? 'surf:' + sf.dataset.fk : undefined;
    if (target.closest('.surf')) return undefined;
    const bw = target.closest('#bar [data-ws]');
    if (bw) return all ? 'bar:ws:' + bw.dataset.ws : undefined;
    const bf = target.closest('#bar [data-fk]');
    if (bf) return all && bf.dataset.fk !== 'bar:workspaces' ? bf.dataset.fk : undefined;
    if (target.closest('#bar')) return undefined;
  }
  const f = lastFrame, h = f ? hitDeck(f.g, f.L, f.prof, x, y) : null;
  if (h && h.over) return all && h.item && h.item.kind !== 'sep' ? 'deck:' + h.item.key : undefined;
  const wid = windowAt(x, y);
  return wid ? 'win:' + wid : null;
}
function cursorFocus(x, y, target) {
  const F = S.focus, node = hoverNode(x, y, target);
  const crossed = node !== F.lastHover;
  F.lastHover = node;
  if (P.followMouse !== 1) return;
  if (F.kbAt) {
    if (Math.hypot(x - F.kbAt[0], y - F.kbAt[1]) < P.retakePx) return;
    if (!P.mouseRefocus && !crossed) return;
    F.kbAt = null;
  }
  if (!node || node === F.keyboard) return;
  // a text field with something typed in it keeps the keyboard until a click or Esc
  const ae = document.activeElement;
  if (P.fieldHold && ae && ae.matches?.('input[type=search], input[type=text], input.mname, input.mono') && ae.value && $('#screen').contains(ae) && node !== 'surf:' + ae.dataset.fk) return;
  F.by = 'ptr';
  setKeyboard(node);
}
// Keys took the focus: pin it under the resting cursor.
function keyboardTook() { S.focus.by = 'kb'; S.focus.kbAt = pointer ? pointer.slice() : [-1e5, -1e5]; }

function onPointerMove(ev) {
  const [x, y] = evPoint(ev);
  pointer = [x, y];
  if (gesture) { gestureMove(x, y, ev.shiftKey); return; }
  if (drag) { dragMove(x, y); return; }
  cursorFocus(x, y, ev.target);
  // resize_on_border: show the resize cursor over a border
  const be = P.resizeOnBorder && !ev.target.closest?.('.surf, #bar') ? borderAt(x, y) : null;
  $('#screen').style.cursor = be ? EDGE_CURSOR(be.edges) : '';
}
function onPointerUp(ev) {
  if (gesture) { if (ev.button === 0 || gesture.phase !== 'pressed') gestureRelease(); }
  if (drag) dragEnd();
  if (S.superLatch && !gesture && !drag) setLatch(false);
}

function dragMove(x, y) {
  if (drag.kind === 'win-hold') { winHoldMoved(x, y); return; }
  const w = S.wm.windows[drag.id];
  if (!w) { drag = null; return; }
  if (drag.kind === 'win-move') {
    const f = lastFrame;
    drag.overPocket = !!(f && hitDeck(f.g, f.L, f.prof, x, y).inPocket);
    if (drag.overPocket) { drag.hint = null; drag.hintKey = null; return; }
    if (w.floating) { w.float.x = drag.ox + (x - drag.x0); w.float.y = drag.oy + (y - drag.y0); drag.hint = null; drag.hintKey = null; }
    else {
      drag.hint = dropHint(S.wm, w.ws, winArea(), x, y, drag.id, P.groupBar + P.borderSize);
      // live reflow: commit the move as the target changes, so the neighbours
      // reflow around the slot while the window itself follows the cursor
      const key = drag.hint ? JSON.stringify(drag.hint.hint) : null;
      if (key && key !== drag.hintKey) { drag.hintKey = key; moveWindowTo(S.wm, drag.id, w.ws, drag.hint.hint); }
    }
  } else {
    if (drag.super && !drag.moved) {
      if (Math.hypot(x - drag.x0, y - drag.y0) < P.slop) return;
      drag.moved = true;
    }
    const dx = x - drag.lx, dy = y - drag.ly, e = drag.edges;
    if (w.floating && e) {
      // a floating window's edge: that edge follows the pointer, the opposite one stays
      const f = w.float, minW = 200, minH = 140;
      if (e.l) { const nw = Math.max(minW, f.w - dx); f.x += f.w - nw; f.w = nw; }
      if (e.r) f.w = Math.max(minW, f.w + dx);
      if (e.t) { const nh = Math.max(minH, f.h - dy); f.y += f.h - nh; f.h = nh; }
      if (e.b) f.h = Math.max(minH, f.h + dy);
    } else resizeTiled(S.wm, drag.id, dx, dy, winArea(), e || null);
    drag.lx = x; drag.ly = y;
  }
}
function dragEnd() {
  // released before the ring was full: a Super+click, the focus is already given
  if (drag.kind === 'win-hold') { $('#holdRing').style.display = 'none'; drag = null; return; }
  const w = S.wm.windows[drag.id];
  if (w && (drag.overPocket || (drag.kind === 'win-resize' && drag.super && !drag.moved))) { const id = drag.id; drag = null; stashWin(id); return; }
  if (w && drag.kind === 'win-move' && !w.floating && drag.hint) {
    // the live reflow already applies the target; commit only if it did not
    if (!drag.hintKey) moveWindowTo(S.wm, drag.id, w.ws, drag.hint.hint);
    recordLanding('super-drag', drag.hint.rect, drag.id, w.ws);
  }
  drag = null;
}

// Right-click (or Escape) during a move: every window goes back where it was,
// from the snapshot taken at the grab.
function cancelWinDrag() {
  if (!drag || drag.kind !== 'win-move') return false;
  const w = S.wm.windows[drag.id];
  // carried to another output: back to its workspace, every layout it passed through restored
  if (w && drag.homeWs != null && w.ws !== drag.homeWs) moveToWorkspace(S.wm, drag.id, drag.homeWs, false);
  for (const [ws, snap] of Object.entries(drag.visits || {})) restoreLayout(S.wm, isNaN(+ws) ? ws : +ws, snap);
  if (w && drag.snap) restoreLayout(S.wm, drag.homeWs ?? w.ws, drag.snap);
  drag = null;
  return true;
}

function setLatch(on) { S.superLatch = on; $('#superBtn').classList.toggle('on', on); }

function onKeyDown(ev) {
  if (recordKey(ev)) return;
  if (S.locked) { if (ev.key === 'Enter') { S.locked = false; renderLock(); } return; }
  if (keyboardGestureKey(ev)) return;
  if (ev.key === 'Escape' && gesture) { cancelGesture(); return; }
  // Escape also cancels a window move, from the same snapshot as the right click
  if (ev.key === 'Escape' && drag) { if (drag.kind === 'win-hold') { $('#holdRing').style.display = 'none'; drag = null; ev.preventDefault(); return; } if (cancelWinDrag()) { ev.preventDefault(); return; } }
  // Escape closes a context menu from wherever the keyboard is, and gives it back (J5)
  if (ev.key === 'Escape' && EXT.deck.kind === 'sheet') { ev.preventDefault(); closeSheet(true); return; }
  const key = keyName(ev), mods = modsFromEvent(ev);
  if (mods.includes('SUPER') && !['Alt', 'Control', 'Shift', 'Meta'].includes(ev.key)) {
    if (hyprChord(mods, key)) ev.preventDefault();
    if (S.superLatch) setLatch(false);
    return;
  }
  const k = S.focus.keyboard || '';
  const inField = ev.target.matches?.('input[type=search], input[type=text], input.mname, input.mono, select');
  const dir = { ArrowLeft: 'l', ArrowRight: 'r', ArrowUp: 'u', ArrowDown: 'd' }[ev.key];
  if (k.startsWith('surf:')) {
    if (ev.key === 'Escape') { ev.preventDefault(); const slot = EXT.bar.inner.contains($(`[data-fk="${CSS.escape(k.slice(5))}"]`)) ? 'bar' : 'deck'; closeSurface(slot); setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null); return; }
    if (inField && dir !== 'd' && dir !== 'u') return;
    if (dir) { ev.preventDefault(); moveInSurface(dir); return; }
    if (ev.key === 'Enter') { ev.preventDefault(); activateFocused(); return; }
    if (ev.key === ' ' && k.startsWith('surf:as:') && !inField) {
      ev.preventDefault();
      const key2 = k.slice(8);
      if (key2 !== 'search' && !key2.startsWith('cat:')) keyboardGrab(key2.startsWith('joker:') ? { key: key2, kind: 'joker', id: key2.slice(6) } : { key: key2, kind: 'app', app: key2, id: key2 }, 'appstack');
      return;
    }
    if (ev.key.length === 1 && EXT.deck.kind === 'appstack' && !inField && k.startsWith('surf:as:')) { setKeyboard('surf:as:search'); return; }
    return;
  }
  if (k.startsWith('deck:')) {
    const it = lastFrame.L.items.find(i => i.key === k.slice(5));
    if (dir) { ev.preventDefault(); moveFocus(dir); return; }
    if (ev.key === 'Enter') { ev.preventDefault(); activateFocused(); return; }
    if (ev.key === ' ' && it) { ev.preventDefault(); keyboardGrab(it, 'deck'); return; }
    if ((ev.key === 'ContextMenu' || (ev.shiftKey && ev.key === 'F10')) && it) { ev.preventDefault(); openSurface('sheet', { ...it, label: itemLabel(it) }, { keyboard: true }); return; }
    if (ev.key === 'Escape') { setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null); return; }
    return;
  }
  if (k.startsWith('bar:')) {
    if (dir) { ev.preventDefault(); moveFocus(dir); return; }
    if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); activateFocused(); return; }
    if (ev.key === 'Escape') { closeSurface('bar'); setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null); return; }
    return;
  }
  // a focused terminal takes the typing
  if (k.startsWith('win:') && S.wm.windows[k.slice(4)]?.app === 'terminal' && !ev.ctrlKey && !ev.altKey && !inField) {
    const id = k.slice(4);
    if (ev.key.length === 1) { S.termText[id] = (S.termText[id] || '') + ev.key; ev.preventDefault(); }
    else if (ev.key === 'Backspace') { S.termText[id] = (S.termText[id] || '').slice(0, -1); ev.preventDefault(); }
    else if (ev.key === 'Enter') { const cmd = (S.termText[id] || '').trim(); S.termText[id] = ''; if (cmd) runCommand(cmd, cmd, {}); ev.preventDefault(); }
  }
}
