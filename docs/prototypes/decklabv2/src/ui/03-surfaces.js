/* ---------- surfaces: everything the material extrudes ----------
   Three slots: 'deck' (name tab, card sheet, panels), 'discard' (only while a card
   is held), 'bar' (Bar popovers and the OSD). A surface never captures the
   pointer: presses outside it go where they point, and a close policy per
   surface decides when it retracts. */

class Ext {
  constructor(slot) {
    this.slot = slot; this.kind = null; this.item = null; this.closing = null;
    this.span = new Spring(0); this.ext = new Spring(0); this.c = new Spring(0);
    this.target = { span: 0, ext: 0 }; this.awayAt = 0; this.openedAt = 0; this.snapC = false;
    this.el = document.createElement('div'); this.el.className = 'surf'; this.el.dataset.slot = slot;
    this.inner = document.createElement('div'); this.inner.className = 'si';
    this.el.appendChild(this.inner);
  }
}
let EXT = {};   // slot → surface, one set per output
const PANELS = ['appstack', 'controls', 'settings'];
const BAR_KINDS = ['session', 'clock', 'tray', 'status', 'notifs', 'osd', 'workspaces'];
// The module panels one envelope carries (B), in the Bar's order.
const ENVELOPE_KINDS = ['session', 'workspaces', 'clock', 'status', 'notifs'];
const ENV_TABS_H = 30;
const inEnvelope = kind => P.barPanels === 'envelope' && ENVELOPE_KINDS.includes(kind);
function surfaceOpen(kind) { return Object.values(EXT).some(e => e.kind === kind); }
function slotOf(kind) { return kind === 'discard' ? 'discard' : BAR_KINDS.includes(kind) ? 'bar' : 'deck'; }

const ctx2d = document.createElement('canvas').getContext('2d');
const textW = (s, px = 13) => { ctx2d.font = `${px}px "Space Grotesk","Noto Sans",sans-serif`; return ctx2d.measureText(s).width; };

// Height of a .sheet popover (template.html): padding 10+10, column
// gap 2, .row 30px, .hr 9px outer. `header` is the measured outer
// height of what sits on top (h3: line-height ~20.3 + margin 6 → 27;
// .who in session: 51). Measured in-browser 2026-12-09: the sheet
// variants, tray (natural 153) and session (natural 231) all carried
// dead space under the old flat formulas.
const sheetH = (btns, seps, header) => 20 + header + btns * 30 + seps * 9 + (btns + seps) * 2;

// Size of each kind along the edge (span) and inward (ext), for a horizontal edge.
function surfaceSize(kind, item) {
  const [w, h] = surfaceSizeBase(kind, item);
  return inEnvelope(kind) ? [Math.max(w, ENVELOPE_KINDS.length * 62), h + ENV_TABS_H] : [w, h];
}
function surfaceSizeBase(kind, item) {
  switch (kind) {
    case 'tab': return [textW(item.label) + 2 * LABEL_PAD, P.tab];
    case 'sheet': {
      const rows = sheetRows(item);
      const seps = rows.filter(r => r === '-').length;
      return [260, sheetH(rows.length - seps, seps, 27)];
    }
    case 'appstack': return [800, 480];
    case 'controls': return [980, 600];
    case 'settings': return [900, 580];
    case 'discard': return [104, item && item.hot ? 96 : 84];
    case 'session': return [250, sheetH(5, 0, 51)]; // .who header + 5 rows
    case 'clock': return [330, 410];
    case 'tray': return [220, sheetH(3, 1, 27)]; // show / mute / quit + separator (trayHTML)
    case 'status': return [310, 300];
    case 'notifs': return [360, Math.min(460, 90 + Math.max(1, S.notifications.length) * 74)];
    case 'osd': return [200, 52];
    case 'workspaces': return [260, 150];
  }
  return [200, 100];
}

function openSurface(kind, item = null, opts = {}) {
  const slot = slotOf(kind);
  const e = EXT[slot];
  const was = e.kind;
  e.closing = null;
  e.finalHold = e.baseHold = null;
  e.kind = kind; e.item = item; e.openedAt = now(); e.awayAt = now();
  e.anchor = opts.anchor ?? e.anchor;
  e.byKeyboard = !!opts.keyboard;
  if (slot === 'deck') e.fromKey = opts.fromKey ?? tokenKeyFor(kind, item);
  if (kind === 'sheet') S.sheetPrevFocus = was === 'sheet' ? S.sheetPrevFocus : S.focus.keyboard;
  renderSurface(slot);
  const { span, ext } = surfaceTarget(slot, kind, item);
  e.target = { span, ext };
  // from closed: start small (a panel starts as its token's column); a surface
  // still retracting is caught where it is, never snapped (interruptible)
  if (e.ext.v < 1) { e.snapC = true; e.span.snapTo(Math.min(span, kind === 'tab' ? span : 40)); }
  e.span.t = span; e.ext.t = ext;
  if (opts.keyboard && slot !== 'discard') {
    const first = e.inner.querySelector('[data-fk]');
    if (first) setKeyboard('surf:' + first.dataset.fk);
  }
}
// The size a surface takes on its side: on a vertical side the content keeps its
// reading orientation, so its span and depth swap.
function surfaceTarget(slot, kind, item) {
  let [span, ext] = surfaceSize(kind, item);
  const edge = slot === 'bar' ? P.barEdge : deckEdge();
  if (edge === 'left' || edge === 'right') {
    if (kind === 'tab') { const s2 = span; span = P.tab + 8; ext = s2; } else [span, ext] = [ext, span];
  }
  return { span, ext };
}
// The token a deck surface rises from: its module token, or the menu token.
function tokenKeyFor(kind, item) {
  if (kind === 'sheet' && item?.kind === 'modmenu') return 'mod:menu';
  if (!PANELS.includes(kind)) return null;
  const k = S.modules.find(m => MODULE_CARDS.find(x => x.id === m)?.mod === kind);
  return lastFrame?.L.cards.some(c => c.it.key === k) ? k : 'mod:menu';
}
const risesFromToken = e => { const k = e.kind || e.closing; return PANELS.includes(k) || k === 'sheet' && e.item?.kind === 'modmenu'; };
// J6: a panel rises from its token as a column, then widens; it closes the other
// way (narrows, then sinks). Interruptible: each frame only sets targets.
function risePhase(e) {
  const kind = e.kind || e.closing, L = lastFrame?.L;
  const tok = kind && risesFromToken(e) && e.fromKey && L ? L.cards.find(c => c.it.key === e.fromKey) : null;
  if (!tok || P.reduced) { e.rise = null; return; }
  const col = Math.max(tok.ts + 10, 40), T = e.target;
  if (e.kind) {
    const tall = e.ext.v >= T.ext * .8;
    e.span.t = tall ? T.span : col;
    e.ext.t = T.ext;
    e.rise = tall ? null : tok.u;
  } else {
    const narrow = e.span.v <= col + 6;
    e.span.t = col; e.ext.t = narrow ? 0 : T.ext;
    e.rise = narrow || e.span.v < T.span * .6 ? tok.u : null;
  }
}

function closeSurface(slot) {
  const e = EXT[slot];
  if (!e.kind) return;
  if (S.focus.keyboard?.startsWith('surf:') && e.inner.contains($(`[data-fk="${CSS.escape(S.focus.keyboard.slice(5))}"]`))) {
    setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null);
  }
  e.closing = e.kind; e.kind = null; e.ext.t = 0;
  e.baseHold = null;
  if (e.closing === 'tab') e.span.t = Math.min(e.span.v, 30);
}
function toggleSurface(kind, item, opts) {
  if (EXT[slotOf(kind)].kind === kind && (!item || EXT[slotOf(kind)].item?.key === item.key)) closeSurface(slotOf(kind));
  else openSurface(kind, item, opts);
}

/* ---------- close policies ---------- */
function policyOf(kind) {
  if (kind === 'tab') return [P.pol_tab, 0];
  if (kind === 'sheet') return [P.pol_sheet, P.pol_sheetMs];
  if (PANELS.includes(kind)) return [P['pol_' + kind], kind === 'appstack' ? 400 : 400];
  if (kind === 'osd') return ['timer', 1300];
  if (kind === 'discard') return ['manual', 0];
  return [P.pol_bar, P.pol_barMs];
}
function policyFrame(slot, hovering) {
  const e = EXT[slot];
  if (!e.kind) return;
  const [pol, ms] = policyOf(e.kind);
  const t0 = now();
  const kbInside = S.focus.keyboard?.startsWith('surf:') && !!e.inner.querySelector(`[data-fk="${CSS.escape(S.focus.keyboard.slice(5))}"]`);
  if (hovering || kbInside || (S.recording && e.kind === 'controls')) e.awayAt = t0;
  if (pol === 'timer') { if (t0 - e.openedAt > ms) closeSurface(slot); return; }
  if (pol === 'leave' && t0 - e.awayAt > ms) closeSurface(slot);
  if (pol === 'idle' && t0 - e.awayAt > (ms || 3000)) closeSurface(slot);
}
// 'outside': a press elsewhere closes it, and the press still does its own job.
// A context menu (sheet) always closes on a press elsewhere, with the hybrid
// sequence of decision J5: on a window or the desktop the press also acts; on a
// card, a token or a Bar module it only closes (no launch by accident); a right
// press on another card opens that card's menu at once. Returns true when the
// press is spent.
function policyPress(target, ev = null) {
  let spent = false;
  for (const slot of Object.keys(EXT)) {
    const e = EXT[slot];
    if (!e.kind || e.el.contains(target)) continue;
    const [pol] = policyOf(e.kind);
    if (e.kind === 'sheet') {
      const onShell = !!target.closest?.('#bar') || !!(ev && pointOnDeckItem(ev));
      const sameCard = ev && ev.button === 2 && pointOnDeckItem(ev)?.key === e.item?.key;
      closeSheet(false);
      if (onShell && (ev?.button !== 2 || sameCard)) spent = true;
      continue;
    }
    if (pol === 'outside' && !(target.closest && target.closest(`[data-opens="${e.kind}"]`))) closeSurface(slot);
  }
  if (spent) swallowClickUntil = now() + 400;
  return spent;
}
// The click that follows a spent press (a Bar module's own click handler) is dropped too.
let swallowClickUntil = 0;
function pointOnDeckItem(ev) {
  const f = lastFrame;
  if (!f) return null;
  const [x, y] = evPoint(ev), h = hitDeck(f.g, f.L, f.prof, x, y);
  return h.over ? h.item : null;
}
// Close the context menu; Escape (or a row) gives the keyboard back to where it was.
function closeSheet(restore = true) {
  if (EXT.deck.kind !== 'sheet') return;
  const back = S.sheetPrevFocus;
  closeSurface('deck');
  if (restore && back && keyboardNodeExists(back)) setKeyboard(back);
}

/* ---------- content ---------- */
function renderSurface(slot) {
  const e = EXT[slot], k = e.kind;
  if (!k) return;
  e.el.dataset.kind = k;
  const h = {
    tab: () => `<div class="tab">${esc(e.item.label)}</div>`,
    sheet: () => sheetHTML(e.item),
    discard: () => `<div class="discard ${e.item?.hot ? 'hot' : ''} ${e.item?.armed ? 'armed' : ''}"><svg class="ring" viewBox="0 0 44 44"><circle cx="22" cy="22" r="19"/><circle class="p" cx="22" cy="22" r="19" style="stroke-dashoffset:${119.4 * (1 - (e.item?.dwell || 0))}"/></svg>${ico('trash', 24, 'currentColor')}<small>${esc(e.item?.label || t('discard.hint'))}</small></div>`,
    appstack: () => appstackHTML(),
    controls: () => controlsHTML(),
    settings: () => settingsHTML(),
    session: () => sessionHTML(),
    clock: () => clockHTML(),
    tray: () => trayHTML(e.item),
    status: () => statusHTML(),
    notifs: () => notifsHTML(),
    osd: () => osdHTML(e.item),
    workspaces: () => workspacesHTML(),
  }[k];
  const focusKey = S.focus.keyboard?.startsWith('surf:') ? S.focus.keyboard.slice(5) : null;
  const active = document.activeElement, activeId = active && e.inner.contains(active) ? active.id : null, sel = activeId ? [active.selectionStart, active.selectionEnd] : null;
  const scrollers = [...e.inner.querySelectorAll('[data-scroll]')].map(x => [x.dataset.scroll, x.scrollTop]);
  // B: the envelope names every module it carries; a tab switches it in place
  const tabs = slot === 'bar' && inEnvelope(k) ? `<div class="envtabs">${ENVELOPE_KINDS.map(x => `<button data-envtab="${x}" data-fk="bar:env:${x}" class="${x === k ? 'on' : ''}">${esc(t('env.' + x))}</button>`).join('')}</div>` : '';
  e.inner.innerHTML = tabs + (h ? h() : '');
  for (const [k2, top] of scrollers) { const x = e.inner.querySelector(`[data-scroll="${k2}"]`); if (x) x.scrollTop = top; }
  if (activeId) { const n = e.inner.querySelector('#' + activeId); if (n) { n.focus({ preventScroll: true }); try { n.setSelectionRange(...sel); } catch (er) {} } }
  wireSurface(slot);
  e.inner.querySelectorAll('[data-envtab]').forEach(b => {
    b.onclick = ev => { ev.stopPropagation(); switchEnvelope(b.dataset.envtab); };
    b.onpointerenter = () => barHoverStart(b, b.dataset.envtab);
    b.onpointerleave = barHoverEnd;
  });
  markKeyboard();
}
function rerenderKind(kind) { for (const s of Object.keys(EXT)) if (EXT[s].kind === kind) renderSurface(s); }

function sheetRows(it) {
  const rows = [];
  if (it.kind === 'app') {
    // the hand knows nothing of what runs: no instance list here (decision J1)
    const armed = isArmed(it.app), mode = S.armMode[it.app] || 'join';
    rows.push({ icon: 'plus', label: t('sheet.new'), run: () => launchApp(it.app) });
    rows.push({ icon: 'layout-columns', label: t('sheet.newSpecial'), run: () => { if (!S.wm.special) toggleSpecial(S.wm); launchApp(it.app); } });
    if (armed) {
      rows.push('-');
      rows.push({ icon: 'arrow-back-up', label: t('arm.mode.join'), check: mode === 'join', keep: true, run: () => setArmMode(it.app, 'join') });
      rows.push({ icon: 'copy-plus', label: t('arm.mode.launch'), check: mode === 'launch', keep: true, run: () => setArmMode(it.app, 'launch') });
    }
    rows.push('-');
    if (!armed) {
      rows.push({ icon: 'cards', label: t('arm.arm'), run: () => arm(it.app) });
      rows.push({ icon: 'map-pin', label: t('arm.armHere'), run: () => armLocal(it.app) });
    } else rows.push({ icon: 'arrow-down-to-arc', label: t('arm.disarm'), run: () => disarm(it.app) });
  } else if (it.kind === 'folded') {
    const w = S.wm.windows[it.win];
    rows.push({ icon: 'arrow-bar-up', label: t('stash.drawHere'), run: () => drawFolded(it.win, currentWs(S.wm), null) });
    if (w && w.stashedFrom != null && w.stashedFrom !== currentWs(S.wm)) rows.push({ icon: 'arrow-back-up', label: t('stash.drawHome', { ws: w.stashedFrom === SPECIAL ? 'S' : w.stashedFrom }), run: () => { const ws = w.stashedFrom; if (ws === SPECIAL) { if (!S.wm.special) toggleSpecial(S.wm); } else switchWorkspace(S.wm, ws); drawFolded(it.win, ws, null); } });
    rows.push('-');
    rows.push({ icon: 'x', label: t('stash.close'), danger: true, run: () => closeWindow(S.wm, it.win, winArea()) });
  } else if (it.kind === 'joker') {
    rows.push({ icon: 'player-play', label: t('sheet.runMacro'), run: () => runAction(it.id) });
    rows.push({ icon: 'edit', label: t('sheet.editMacro'), run: () => { S.controlsTab = 'macros'; S.editMacro = it.id; openSurface('controls'); } });
    if (isArmed(it.key)) rows.push({ icon: 'arrow-down-to-arc', label: t('arm.disarm'), run: () => disarm(it.key) });
    else rows.push({ icon: 'map-pin', label: t('arm.armHere'), run: () => armLocal(it.key) });
  } else if (it.kind === 'modmenu') {
    for (const k of S.modules) { const m = MODULE_CARDS.find(x => x.id === k); rows.push({ icon: m.icon, label: t('mod.' + m.mod), run: () => m.mod === 'mic' ? runAction(m.action) : openSurface(m.mod, null, { fromKey: 'mod:menu' }) }); }
  } else if (it.kind === 'module') {
    rows.push({ icon: 'player-play', label: t('sheet.open'), run: () => runAction(it.action) });
    rows.push({ icon: 'adjustments-horizontal', label: t('sheet.bindings'), run: () => { S.controlsTab = 'binds'; S.bindFilter = it.action; openSurface('controls'); } });
    rows.push({ icon: 'shape', label: t('sheet.moduleForm'), run: () => { S.settingsTab = 'deck'; openSurface('settings'); } });
  }
  return rows;
}
function sheetHTML(it) {
  const rows = sheetRows(it);
  EXT.deck.rows = rows; // a click acts on the rows it saw, not on a later list
  return `<div class="sheet"><h3>${esc(it.label)}</h3>${rows.map((r, i) => r === '-' ? '<div class="hr"></div>' : `<button class="row ${r.danger ? 'danger' : ''} ${r.check ? 'on' : ''}" data-row="${i}" data-fk="sheet:${i}">${ico(r.icon, 16)}<span>${esc(r.label)}</span>${r.check != null ? `<i class="chk">${r.check ? ico('check', 14) : ''}</i>` : ''}</button>`).join('')}</div>`;
}

/* ---------- wiring ---------- */
function wireSurface(slot) {
  const e = EXT[slot], root = e.inner;
  if (e.kind === 'sheet') root.querySelectorAll('[data-row]').forEach(b => b.onclick = () => {
    const r = e.rows?.[+b.dataset.row];
    if (!r || r === '-') return;
    if (r.keep) { r.run(); renderSurface(slot); return; }
    closeSheet(); r.run();
  });
  if (e.kind === 'appstack') wireAppstack(root);
  if (e.kind === 'controls') wireControls(root);
  if (e.kind === 'settings') wireSettings(root);
  if (BAR_KINDS.includes(e.kind)) wireBarSurface(root, e);
  root.querySelectorAll('[data-fk]').forEach(b => b.addEventListener('pointerdown', () => setKeyboard('surf:' + b.dataset.fk)));
}

/* ---------- placing the extrusions ---------- */
// Returns the blocks of a slot, in its side's coordinates.
function surfaceBlock(slot, centre) {
  const e = EXT[slot];
  const kind = e.kind || e.closing;
  if (!kind || e.ext.v < .5) return null;
  if (e.snapC) { e.c.snapTo(centre); e.snapC = false; }
  e.c.t = centre;
  const span = Math.max(2, e.span.v);
  const isTab = kind === 'tab';
  return { slot, c: e.c.v, a: e.c.v - span / 2, b: e.c.v + span / 2, ext: e.ext.v, rc: isTab ? 9 : kind === 'osd' ? 18 : 18, rf: Math.min(P.shoulder, isTab ? 14 : 18) };
}
function placeSurface(slot, F, blk, edge, minTop = 0) {
  const e = EXT[slot];
  if (!blk) { e.el.style.display = 'none'; if (!e.kind && e.ext.v < .5) e.closing = null; return; }
  // The Deck's cards stand half out of its material: a surface that grew
  // from the Deck must clear them (minTop), or the transparent sheet shows
  // the cards through its last row.
  const inner = blk.top - blk.ext;
  const shift = Math.max(0, minTop - inner);
  const b0 = inner + shift;
  const outer = blk.top + shift;
  const [x1, y1] = toScreen(F, blk.a, b0), [x2, y2] = toScreen(F, blk.b, outer);
  const left = Math.min(x1, x2), top = Math.min(y1, y2), w = Math.abs(x2 - x1), h = Math.abs(y2 - y1);
  Object.assign(e.el.style, { display: 'block', left: left + 'px', top: top + 'px', width: w + 'px', height: h + 'px' });
  const T = e.target, vertical = edge === 'left' || edge === 'right';
  const tw = vertical ? T.ext : T.span, th = vertical ? T.span : T.ext;
  const st = e.inner.style;
  st.width = tw + 'px'; st.height = th + 'px'; st.left = st.right = st.top = st.bottom = '';
  // the content stays anchored to the edge it grows from; along the edge it holds
  // its final place, so the moving edges reveal it (J6) instead of carrying it
  const along = e.finalC != null ? (e.finalC - T.span / 2) - blk.a : ((vertical ? h : w) - T.span) / 2;
  if (edge === 'bottom') { st.bottom = '0'; st.left = along + 'px'; }
  else if (edge === 'top') { st.top = '0'; st.left = along + 'px'; }
  else if (edge === 'left') { st.left = '0'; st.top = along + 'px'; }
  else { st.right = '0'; st.top = along + 'px'; }
  e.rect = { x: left, y: top, w, h };
}

/* ---------- toasts (notifications) ---------- */
let toastSeq = 0;
function notify(app, title, body, icon) {
  const n = { id: ++toastSeq, app, title, body, icon: icon || (APP[app]?.icon) || 'bell', at: new Date() };
  S.notifications.unshift(n);
  if (!S.dnd) S.toasts.push({ ...n, until: now() + 4200 });
  rerenderKind('notifs');
  renderBarSoon();
}
function renderToasts() {
  const el = $('#toasts'), t0 = now();
  const live = S.toasts.filter(x => x.until > t0);
  const gone = S.toasts.filter(x => !live.includes(x));
  S.toasts = live;
  // a toast leaves with a movement, not a cut: its node stays for the exit
  for (const n of gone) {
    const node = el.querySelector(`[data-toast="${n.id}"]`);
    if (!node) continue;
    if (P.reduced) { node.remove(); continue; }
    node.classList.add('out');
    setTimeout(() => node.remove(), 240);
  }
  for (const n of live) {
    if (el.querySelector(`[data-toast="${n.id}"]`)) continue;
    const d = document.createElement('div');
    d.className = 'toast';
    d.dataset.toast = n.id;
    d.innerHTML = `${ico(n.icon, 20, APP[n.app]?.color || '#c2c1ff')}<div><b>${esc(n.title)}</b><span>${esc(n.body)}</span></div>`;
    el.appendChild(d);
  }
}
