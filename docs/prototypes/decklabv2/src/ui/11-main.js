/* ---------- start ---------- */

function seedDesktop() {
  resetIds();
  S.wm = createWM({ layout: P.layout });
  syncWmCfg();
  const area = winArea();
  const open = (app, ws) => { const id = launchApp(app, { ws, silent: ws !== 1 }); layoutWorkspace(S.wm, ws, area); return id; };
  open('terminal', 1); open('firefox', 1); open('code', 1);
  open('spotify', 2); open('discord', 2);
  open('files', 3);
  switchWorkspace(S.wm, 1);
  const t1 = S.wm.history.find(id => S.wm.windows[id].app === 'terminal');
  focusWin(t1);
  for (const A of winAnim.values()) { A.a.snapTo(1); A.s.snapTo(1); }
  S.reg.config = wmConfigLines();
  S.conf = writeBlock(S.reg, USER_CONF);
  S.receipts.unshift({ at: new Date().toTimeString().slice(0, 8), text: t('hy.receipt', { rev: S.reg.rev, n: S.reg.binds.length, bad: classify(S.reg, liveBinds()).filter(r => r.state === 'conflict').length, why: t('why.start') }) });
  S.notifications.push({ id: ++toastSeq, app: 'discord', title: '#gnosix', body: t('seed.notif1'), icon: 'brand-discord', at: new Date() });
}

/* ---------- layout memory: each workspace keeps its arrangement ---------- */

const LAYOUT_KEY = 'decklabv2.layout';
let layoutSig = '';

function restoreLayoutMemory() {
  try {
    const raw = localStorage.getItem(LAYOUT_KEY);
    if (!raw) return false;
    return importLayout(S.wm, JSON.parse(raw));
  } catch (e) { return false; }
}
function layoutMemoryTick() {
  const s = JSON.stringify(exportLayout(S.wm));
  if (s === layoutSig) return;
  layoutSig = s;
  try { localStorage.setItem(LAYOUT_KEY, s); } catch (e) {}
}

function init() {
  document.documentElement.lang = P.lang;
  for (const slot of ['deck', 'discard', 'bar']) { EXT[slot] = new Ext(slot); $('#surfaces').appendChild(EXT[slot].el); }
  seedDesktop();
  restoreLayoutMemory();
  renderStatic();
  renderInspector();
  const screen = $('#screen');
  screen.addEventListener('pointerdown', onPointerDown);
  // the click that follows a press spent on closing a menu does nothing more (J5)
  screen.addEventListener('click', ev => { if (now() < swallowClickUntil) { ev.stopPropagation(); ev.preventDefault(); swallowClickUntil = 0; } }, true);
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', onPointerUp);
  screen.addEventListener('pointerleave', () => { if (!gesture && !drag) pointer = null; });
  screen.addEventListener('contextmenu', ev => { ev.preventDefault(); if (drag && drag.kind === 'win-move') cancelWinDrag(); });
  document.addEventListener('keydown', ev => {
    const before = S.focus.keyboard;
    onKeyDown(ev);
    if (S.focus.keyboard !== before) keyboardTook();
  });
  $('#superBtn').onclick = () => setLatch(!S.superLatch);
  new ResizeObserver(fit).observe($('#stage'));
  fit();
  setInterval(renderBarSoon, 15000);
  requestAnimationFrame(frame);
  window.decklab = { S, P, EXT, APP, appName, get rects() { return drawnRects; }, get gesture() { return gesture; }, runAction, setP, dispatch, launchApp, openSurface, closeSurface, checks: () => runChecks(), misses: () => [...I18N_MISS], get focus() { return S.focus; }, get drag() { return drag; }, stashWin, drawFolded, stashList: () => stashList(S.wm), STASH, arm, disarm, armLocal, isArmed, handView, setArmMode, foldFlying };
}
init();
