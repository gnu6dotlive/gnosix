/* ---------- actions, keys, keyboard focus ---------- */

const KNOWN_CMDS = { foot: 'terminal', kitty: 'terminal', firefox: 'firefox', skwir: 'files', code: 'code', spotify: 'spotify' };

function runAction(id, where = {}) {
  const a = S.reg.actions[id];
  if (!a) return;
  if (a.kind === 'launch') { launchApp(a.app, where); return; }
  if (a.kind === 'command') { runCommand(a.cmd, a.name || id, where); return; }
  if (a.kind === 'macro') { runMacro(id, where); return; }
  if (a.kind === 'dispatch' || a.kind === 'adopted') { dispatch(a.dispatcher, a.arg); return; }
  switch (id) {
    case 'appstack.toggle': toggleSurface('appstack', null, { keyboard: true }); break;
    case 'controls.open': toggleSurface('controls', null, { keyboard: true }); break;
    case 'settings.open': toggleSurface('settings', null, { keyboard: true }); break;
    case 'session.open': openBarSurface('session', $('#bar [data-bar="session"]'), null, true); break;
    case 'notifications.toggle': openBarSurface('notifs', $('#bar [data-bar="notifs"]'), null, true); break;
    case 'notifications.dnd': S.dnd = !S.dnd; renderBarSoon(); break;
    case 'dictation.toggle': S.mic = !S.mic; renderBarSoon(); break;
    case 'deck.drawLast': { const st = stashList(S.wm); if (st.length) drawFolded(st[st.length - 1], currentWs(S.wm), null); break; }
    case 'deck.focus': { const L = lastFrame?.L; const c = L?.cards.find(c => c.it.kind !== 'sep'); if (c) setKeyboard('deck:' + c.it.key); break; }
    case 'bar.focus': setKeyboard('bar:session'); break;
    case 'wm.layout': setP('layout', P.layout === 'dwindle' ? 'master' : 'dwindle'); break;
  }
}
function runCommand(cmd, name, where) {
  const bin = cmd.trim().split(/\s+/)[0];
  if (KNOWN_CMDS[bin]) { launchApp(KNOWN_CMDS[bin], where); return; }
  notify(null, name, '$ ' + cmd, 'terminal');
}
function runMacro(id, where = {}) {
  const m = S.reg.actions[id];
  if (!m) return;
  notify(null, '★ ' + m.name, t('mac.running', { n: m.steps.length }), 'joker');
  let firstLaunch = true, i = 0;
  const next = () => {
    if (i >= m.steps.length) return;
    const step = m.steps[i++];
    const a = S.reg.actions[step];
    // the drop place goes to the first window the macro opens; later ones follow on that workspace
    const w = a && (a.kind === 'launch' || a.kind === 'command') ? (firstLaunch ? where : { ws: where.ws }) : {};
    if (a && (a.kind === 'launch' || a.kind === 'command')) firstLaunch = false;
    if (a && a.kind === 'dispatch' && a.dispatcher === 'workspace' && where.ws != null) { setTimeout(next, 30); return; }
    runAction(step, w);
    setTimeout(next, P.reduced ? 0 : 160);
  };
  next();
}
function dispatch(d, arg) {
  const wm = S.wm, f = wm.focus, area = winArea();
  const toWs = a => a === 'special:stash' ? STASH : a === 'special' ? SPECIAL : /^\d+$/.test(a) ? +a : a;
  const kb = () => setKeyboard(wm.focus ? 'win:' + wm.focus : null);
  layoutWorkspace(wm, currentWs(wm), area); // node rects for split choices and resizes
  switch (d) {
    case 'killactive': case 'killwindow': if (f) closeWindow(wm, f, area); kb(); break;
    case 'fullscreen': if (f) toggleFullscreen(wm, f, +arg || 0); break;
    case 'togglefloating': if (f) toggleFloating(wm, f, area); break;
    case 'pseudo': if (f) togglePseudo(wm, f, area); break;
    case 'pin': if (f && !togglePin(wm, f)) notify(null, t('wmn.pinFloating'), t('wmn.pinFloatingBody'), 'pin'); break;
    case 'centerwindow': if (f) centerWindow(wm, f, area); break;
    case 'togglesplit': if (f) toggleSplit(wm, f); break;
    case 'swapsplit': if (f) swapSplit(wm, f); break;
    case 'resizeactive': if (f) { const [dx, dy] = arg.split(/\s+/).map(Number); resizeTiled(wm, f, dx || 0, dy || 0, area); } break;
    case 'moveactive': if (f) { const [dx, dy] = arg.split(/\s+/).map(Number); moveActive(wm, f, dx || 0, dy || 0); } break;
    case 'togglespecialworkspace': toggleSpecial(wm); kb(); break;
    case 'movetoworkspacesilent': if (f) { if (toWs(arg) === STASH) stashWin(f); else moveToWorkspace(wm, f, toWs(arg), false); } kb(); break;
    case 'movetoworkspace': if (f) { moveToWorkspace(wm, f, toWs(arg), true); setKeyboard('win:' + f); } break;
    case 'workspace': switchWorkspace(wm, toWs(arg)); kb(); break;
    case 'movefocus': moveFocus(arg); break;
    case 'movewindow': if (f) { const n = windowInDirection(layoutWorkspace(wm, currentWs(wm), area), f, arg); if (n) swapWindows(wm, f, n); } break;
    case 'cyclenext': cycleWindow(wm, arg === 'prev' ? -1 : 1); kb(); break;
    case 'focuscurrentorlast': focusLast(wm); kb(); break;
    case 'togglegroup': if (f) toggleGroup(wm, f); break;
    case 'changegroupactive': if (f) changeGroupActive(wm, f, arg === 'b' ? -1 : 1); kb(); break;
    case 'moveoutofgroup': if (f) moveOutOfGroup(wm, f); kb(); break;
    case 'moveintogroup': if (f) {
      const n = windowInDirection(layoutWorkspace(wm, currentWs(wm), area), f, arg);
      if (!n || !moveIntoGroup(wm, f, n)) notify(null, t('wmn.noGroup'), t('wmn.noGroupBody'), 'stack-2');
      kb();
    } break;
    case 'layoutmsg':
      if (P.layout !== 'master') notify(null, t('wmn.masterOnly'), arg, 'layout-sidebar');
      else layoutMsg(wm, arg);
      break;
    case 'exec': runCommand(arg, arg, {}); break;
    default: notify(null, 'hyprctl dispatch', `${d} ${arg}`, 'command');
  }
  renderBarSoon();
}

/* ---------- keys ---------- */
function keyName(ev) {
  const c = ev.code;
  if (/^Key[A-Z]$/.test(c)) return c.slice(3);
  if (/^Digit\d$/.test(c)) return c.slice(5);
  if (/^F\d+$/.test(c)) return c;
  return ({ Space: 'Space', Enter: 'Return', Escape: 'Escape', ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down', Comma: 'comma', Period: 'period', Backquote: 'grave', Tab: 'Tab', Backspace: 'BackSpace', Minus: 'minus', Equal: 'equal', Slash: 'slash' })[c] || ev.key;
}
function superHeld(ev) {
  if (S.superLatch) return true;
  if (P.labMod === 'ALT') return ev.altKey;
  if (P.labMod === 'CTRL+ALT') return ev.ctrlKey && ev.altKey;
  return false;
}
function modsFromEvent(ev) {
  const mods = [];
  const sup = superHeld(ev);
  if (sup) mods.push('SUPER');
  if (ev.ctrlKey && !(sup && P.labMod === 'CTRL+ALT')) mods.push('CTRL');
  if (ev.altKey && !(sup && P.labMod !== 'LATCH')) mods.push('ALT');
  if (ev.shiftKey) mods.push('SHIFT');
  return mods;
}
// What Hyprland would do with this chord: every live bind on it fires.
function hyprChord(mods, key) {
  const mask = modmask(mods), k = key.toLowerCase();
  const hits = liveBinds().filter(b => b.modmask === mask && b.key.toLowerCase() === k);
  for (const b of hits) {
    if (b.dispatcher === 'exec') {
      const m = b.arg.match(/^gnosix-ctl action (\S+)/);
      if (m) runAction(m[1]); else runCommand(b.arg, b.arg, {});
    } else dispatch(b.dispatcher, b.arg);
  }
  return hits.length > 0;
}

/* ---------- keyboard focus ---------- */
function setKeyboard(node) {
  S.focus.keyboard = node;
  if (node && node.startsWith('win:')) {
    const id = node.slice(4);
    if (S.wm.windows[id] && S.wm.focus !== id) focusWindow(S.wm, id);
  }
  const el = node && node.startsWith('surf:') ? document.querySelector(`[data-fk="${CSS.escape(node.slice(5))}"]`) : null;
  if (el && (el.tagName === 'INPUT' || el.tagName === 'SELECT')) el.focus({ preventScroll: true });
  else if (document.activeElement && document.activeElement !== document.body && $('#screen').contains(document.activeElement)) document.activeElement.blur();
  markKeyboard();
  renderBarSoon();
}
function markKeyboard() {
  const k = S.focus.keyboard;
  document.querySelectorAll('#screen .kfocus').forEach(e => { if (!e.classList.contains('card')) e.classList.remove('kfocus'); });
  if (!k || !P.shellRing) return;
  const fk = k.startsWith('surf:') ? k.slice(5) : k.startsWith('bar:') ? k : null;
  if (!fk) return;
  const el = document.querySelector(`#screen [data-fk="${CSS.escape(fk)}"]`) || (k.startsWith('bar:ws:') ? document.querySelector(`#bar [data-ws="${k.slice(7)}"]`) : null);
  if (el) { el.classList.add('kfocus'); if (k.startsWith('surf:') && S.focus.by !== 'ptr') el.scrollIntoView?.({ block: 'nearest' }); }
}
const elRect = el => { const sr = $('#screen').getBoundingClientRect(), r = el.getBoundingClientRect(); return { x: (r.left - sr.left) / scale, y: (r.top - sr.top) / scale, w: r.width / scale, h: r.height / scale }; };

// All nodes the directional moves can reach.
function focusNodes() {
  const nodes = [];
  for (const [id, r] of Object.entries(drawnRects)) {
    const w = S.wm.windows[id];
    if (w && (w.ws === currentWs(S.wm))) nodes.push({ id: 'win:' + id, kind: 'window', rect: r });
  }
  if (P.shellInGraph) {
    document.querySelectorAll('#bar [data-fk]').forEach(el => { if (el.dataset.fk !== 'bar:workspaces') nodes.push({ id: el.dataset.fk, kind: 'bar', rect: elRect(el) }); });
    document.querySelectorAll('#bar [data-ws]').forEach(el => nodes.push({ id: 'bar:ws:' + el.dataset.ws, kind: 'bar', rect: elRect(el) }));
    const L = lastFrame?.L, g = lastFrame?.g;
    if (L) for (const c of L.cards) {
      if (c.it.kind === 'sep' || c.it.kind === 'gap' || c.it.kind === 'token') continue;
      const [x, y] = toScreen(g.F, c.u, c.v), hw = (g.vert ? L.ch : L.cw) * c.s / 2, hh = (g.vert ? L.cw : L.ch) * c.s / 2;
      nodes.push({ id: 'deck:' + c.it.key, kind: 'deck', rect: { x: x - (g.vert ? L.cw : L.cw) * c.s / 2, y: y - L.ch * c.s / 2, w: L.cw * c.s, h: L.ch * c.s } });
    }
    for (const slot of ['deck', 'bar']) { const e = EXT[slot]; if (e.kind && e.kind !== 'tab' && e.kind !== 'osd' && e.rect) nodes.push({ id: 'surface:' + slot, kind: 'surface', rect: e.rect }); }
  }
  return nodes;
}
function currentNodeId() {
  const k = S.focus.keyboard;
  if (!k) return S.wm.focus ? 'win:' + S.wm.focus : null;
  if (k.startsWith('surf:')) { for (const slot of ['deck', 'bar']) if (EXT[slot].inner.querySelector(`[data-fk="${CSS.escape(k.slice(5))}"]`)) return 'surface:' + slot; }
  return k;
}
function moveFocus(d) {
  const nodes = focusNodes();
  let from = currentNodeId();
  if (!from || !nodes.some(n => n.id === from)) {
    const first = nodes.find(n => n.kind === 'window') || nodes[0];
    if (first) landOn(first.id);
    return;
  }
  const to = neighbour(nodes, from, d);
  if (to) landOn(to);
}
function landOn(id) {
  if (id.startsWith('surface:')) {
    const first = EXT[id.slice(8)].inner.querySelector('[data-fk]');
    if (first) setKeyboard('surf:' + first.dataset.fk);
    return;
  }
  if (id.startsWith('bar:') && !id.startsWith('bar:ws:')) { setKeyboard(id); return; }
  setKeyboard(id);
}
// Arrows inside a surface move between its own controls.
function moveInSurface(d) {
  const k = S.focus.keyboard.slice(5);
  for (const slot of ['deck', 'bar']) {
    const els = [...EXT[slot].inner.querySelectorAll('[data-fk]')].filter(e => e.offsetParent !== null);
    if (!els.some(e => e.dataset.fk === k)) continue;
    const nodes = els.map(e => ({ id: e.dataset.fk, rect: elRect(e) }));
    const to = neighbour(nodes, k, d);
    if (to) setKeyboard('surf:' + to);
    else { // leave the surface the way Super+arrow would
      const outer = neighbour(focusNodes(), 'surface:' + slot, d);
      if (outer) landOn(outer);
    }
    return;
  }
}
function activateFocused() {
  const k = S.focus.keyboard;
  if (!k) return;
  if (k.startsWith('surf:') || (k.startsWith('bar:') && !k.startsWith('bar:ws:'))) {
    const el = document.querySelector(`#screen [data-fk="${CSS.escape(k.startsWith('surf:') ? k.slice(5) : k)}"]`);
    if (!el) return;
    if (el.dataset.as) { const key = el.dataset.as; activateCardItem(key.startsWith('joker:') ? { key, kind: 'joker', id: key.slice(6) } : { key, kind: 'app', app: key }, 'appstack'); return; }
    el.click();
    if (k.startsWith('bar:')) { const s = EXT.bar.inner.querySelector('[data-fk]'); if (s && EXT.bar.kind) setKeyboard('surf:' + s.dataset.fk); }
    return;
  }
  if (k.startsWith('bar:ws:')) { const n = k.slice(7); if (n === 'special') toggleSpecial(S.wm); else switchWorkspace(S.wm, +n); renderBarSoon(); return; }
  if (k.startsWith('deck:')) { const it = lastFrame.L.items.find(i => i.key === k.slice(5)); if (it) activateCardItem(it, 'deck', true); }
}

// A click on a card (or Enter on it).
function activateCardItem(it, pile, keyboard = false, shift = false) {
  if (it.kind === 'app') {
    if (pile === 'appstack') { launchApp(it.app); if (P.asCloseOnLaunch !== false) closeSurface('deck'); }
    else joinOrLaunch(it.app, shift);
  } else if (it.kind === 'joker') runMacro(it.id);
  else if (it.kind === 'folded') drawFolded(it.win, currentWs(S.wm), null);
  else if (it.kind === 'module') {
    if (it.mod === 'mic') { S.mic = !S.mic; renderBarSoon(); }
    else if (it.mod === 'menu') toggleSurface('sheet', { kind: 'modmenu', key: 'mod:menu', label: t('mod.menu') }, { keyboard, fromKey: 'mod:menu' });
    else toggleSurface(it.mod, null, { keyboard, fromKey: it.key });
  }
}
// A click on an armed card (decision J1): its mode says join or launch; Shift launches.
// Join: the instance on this workspace, else the latest anywhere, else one from
// the stash (drawn here), else a new one. Again on a joined app: its next instance.
function joinOrLaunch(app, shift = false) {
  if (shift || (S.armMode[app] || 'join') === 'launch') return launchApp(app);
  const live = S.wm.history.map(id => S.wm.windows[id]).filter(w => w && w.app === app && w.ws !== STASH);
  for (const w of Object.values(S.wm.windows)) if (w.app === app && w.ws !== STASH && !live.includes(w)) live.push(w);
  if (live.length) {
    const cur = S.wm.focus && S.wm.windows[S.wm.focus]?.app === app;
    const here = live.filter(w => w.ws === currentWs(S.wm));
    const next = cur && live.length > 1 ? live[live.length - 1] : here[0] || live[0];
    focusWin(next.id);
    return next.id;
  }
  const st = stashList(S.wm).filter(id => S.wm.windows[id].app === app);
  if (st.length) return drawFolded(st[st.length - 1], currentWs(S.wm), null);
  return launchApp(app);
}
