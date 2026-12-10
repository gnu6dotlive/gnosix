/* ---------- start ---------- */

function seedDesktop() {
  seedWindows();
  S.reg.config = wmConfigLines();
  S.conf = writeBlock(S.reg, USER_CONF);
  S.receipts.unshift({ at: new Date().toTimeString().slice(0, 8), text: t('hy.receipt', { rev: S.reg.rev, n: S.reg.binds.length, bad: classify(S.reg, liveBinds()).filter(r => r.state === 'conflict').length, why: t('why.start') }) });
  S.notifications.push({ id: ++toastSeq, app: 'discord', title: '#gnosix', body: t('seed.notif1'), icon: 'brand-discord', at: new Date() });
}

// The starting arrangement of the windows: three on 1, two on 2, one on 3.
function seedWindows() {
  resetIds();
  S.wm = createWM({ layout: P.layout });
  syncWmCfg();
  const area = winArea();
  const open = (app, ws) => { const id = launchApp(app, { ws, silent: ws !== 1 }); layoutWorkspace(S.wm, ws, area); return id; };
  open('terminal', 1); open('firefox', 1); open('code', 1);
  open('spotify', 2); open('discord', 2);
  open('files', 3);
  switchWorkspace(S.wm, 1);
  focusWin(S.wm.history.find(id => S.wm.windows[id].app === 'terminal'));
  for (const A of winAnim.values()) { A.a.snapTo(1); A.s.snapTo(1); }
}

/* ---------- layout memory: each workspace keeps its arrangement ---------- */

const LAYOUT_KEY = 'decklabv2.layout';
let layoutSig = '';

function restoreLayoutMemory() {
  try {
    const raw = localStorage.getItem(LAYOUT_KEY);
    if (!raw) return false;
    const data = JSON.parse(raw);
    savedOuts = data.outs || null;
    if (savedOuts && savedOuts.main) Object.assign(data, { active: savedOuts.main.active, previous: savedOuts.main.previous, special: savedOuts.main.special });
    return importLayout(S.wm, data);
  } catch (e) { return false; }
}
// Back to the starting arrangement: the remembered layout is forgotten, the
// windows of this session close and the seed opens again.
function resetLayout() {
  try { localStorage.removeItem(LAYOUT_KEY); } catch (e) {}
  for (const o of OUTS) withOutput(o, () => { for (const A of winAnim.values()) A.el.remove(); winAnim.clear(); });
  S.termText = {};
  // the seed is the first output's: its workspace 1
  withOutput(OUTS[0], seedWindows);
  reconcileOutputs();
  layoutSig = '';
  setKeyboard(S.wm.focus ? 'win:' + S.wm.focus : null);
  notify(null, t('layout.reset'), t('layout.resetBody'), 'layout-board');
  renderBarSoon();
}
function layoutMemoryTick() {
  const s = JSON.stringify({ ...exportLayout(S.wm), outs: outputsMemory() });
  if (s === layoutSig) return;
  layoutSig = s;
  try { localStorage.setItem(LAYOUT_KEY, s); } catch (e) {}
}

function init() {
  document.documentElement.lang = P.lang;
  initOutputs();
  seedDesktop();
  restoreLayoutMemory();
  syncOutputs(true);
  renderStatic();
  renderInspector();
  window.addEventListener('pointermove', onWindowPointerMove);
  window.addEventListener('pointerup', ev => onOutput(FOCUSED, () => onPointerUp(ev)));
  // the keyboard goes to the focused output
  document.addEventListener('keydown', ev => onOutput(FOCUSED, () => {
    const before = S.focus.keyboard;
    onKeyDown(ev);
    if (S.focus.keyboard !== before) keyboardTook();
  }));
  $('#superBtn').onclick = () => setLatch(!S.superLatch);
  new ResizeObserver(fit).observe($('#stage'));
  fit();
  setInterval(renderBarSoon, 15000);
  requestAnimationFrame(frame);
  window.decklab = { S, P, EXT, APP, appName, get rects() { return drawnRects; }, get gesture() { return gesture; }, runAction, setP, dispatch, launchApp, openSurface, closeSurface, checks: () => runChecks(), misses: () => [...I18N_MISS], get focus() { return S.focus; }, get drag() { return drag; }, stashWin, drawFolded, stashList: () => stashList(S.wm), STASH, arm, disarm, armLocal, isArmed, handView, placeHandKey, setArmMode, outputs: () => OUTS.map(o => ({ id: o.id, w: o.w, h: o.h, x: o.x, y: o.y, ws: shownWs(o), focused: o === FOCUSED })), focusOutput: id => focusOutput(outputById(id)), onOutput: (id, fn) => { let r; onOutput(outputById(id), () => { r = fn(); }); return r; }, foldFlying, get flights() { return [...motionFlights.values()].map(f => ({ key: f.key, rect: f.rect, c: f.from + '->' + f.to, op: f.el.style.opacity })); }, resetLayout };
}
init();
