/* ---------- the Bar and its modules ---------- */

let barSig = '', barDirty = true;

/* ---------- the Gnosix cube (session button) ----------
   Orange top and left faces, a dark right face carrying the >_ prompt. It opens
   with the session menu: 'lid' lifts the top face, 'spin' turns the cube a sixth
   of a turn (the hexagon lands on itself), 'none' stays still. A spring drives it,
   so it is fluid and fast, and survives the Bar's re-renders. */
const LOGO = `<svg class="gx" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
  <g data-cube><path d="M3.5 7.2 L12 12 L12 21.5 L3.5 16.8Z" fill="#f07020"/>
  <path d="M12 12 L20.5 7.2 L20.5 16.8 L12 21.5Z" fill="#141416"/>
  <path d="M13.7 14.37 L15.23 14.93 L13.7 17.2 M16.08 16.16 L18.37 14.86" fill="none" stroke="#f4f2f7" stroke-width="1.15" stroke-linecap="round" stroke-linejoin="round"/>
  <path data-lid d="M12 2.5 L20.5 7.2 L12 12 L3.5 7.2Z" fill="#ff9a4a"/></g></svg>`;
let logoS = new Spring(0);   // one per output
function logoFrame(dt) {
  const open = EXT.bar.kind === 'session' && EXT.bar.anchorSel !== '[data-power]';
  logoS.t = open ? 1 : 0;
  logoS.step(dt, 900, .62, P.reduced);
  const el = $('#bar [data-logo] svg');
  if (!el) return;
  const v = P.logoAnim === 'none' ? 0 : logoS.v, cube = el.querySelector('[data-cube]'), lid = el.querySelector('[data-lid]');
  if (P.logoAnim === 'spin') { cube.setAttribute('transform', `rotate(${(v * 60).toFixed(2)} 12 12)`); lid.removeAttribute('transform'); }
  else { cube.removeAttribute('transform'); lid.setAttribute('transform', `translate(${(-1.2 * v).toFixed(2)} ${(-3.4 * v).toFixed(2)}) rotate(${(-14 * v).toFixed(2)} 3.5 7.2)`); }
  el.classList.toggle('open', open);
}
// every output's Bar redraws (the others' flags wait in their state)
const renderBarSoon = () => { barDirty = true; for (const o of OUTS) if (o !== OUT && o.bag) o.bag.barDirty = true; };

// BAR-03A: a Bar shown on hover comes out when the cursor reaches its edge
// (the frame's strip is the sensor while it hides, the Bar itself once out),
// stays out while one of its popovers, Settings, the keyboard or a dragged
// card holds it, and goes back after barHideMs without any of them.
let barLeaveAt = 0;
function barRevealFrame(dt, t0) {
  if (P.barReveal !== 'hover') { barShow.snapTo(1); $('#bar').style.transform = ''; return; }
  const e = P.barEdge, reach = barShow.v > .5 ? P.barThick + 6 : Math.max(P.frame, 3);
  const d = !pointer ? Infinity : e === 'left' ? pointer[0] : e === 'right' ? W - pointer[0] : e === 'top' ? pointer[1] : H - pointer[1];
  const held = d <= reach || !!EXT.bar.kind || surfaceOpen('settings') || S.focus.keyboard?.startsWith('bar:') || S.focus.keyboard?.startsWith('surf:bar') || (gesture && gesture.phase === 'grabbed' && gesture.target?.kind === 'workspace');
  if (held) { barShow.t = 1; barLeaveAt = t0 + P.barHideMs; } else if (t0 > barLeaveAt) barShow.t = 0;
  barShow.step(dt, 420 * P.tempo * P.tempo, .9, P.reduced);
  const off = (1 - barOut()) * P.barThick, dir = e === 'left' || e === 'top' ? -1 : 1;
  $('#bar').style.transform = off < .05 ? '' : e === 'left' || e === 'right' ? `translateX(${dir * off}px)` : `translateY(${dir * off}px)`;
}
function barGeometry() {
  const e = P.barEdge, v = e === 'left' || e === 'right', th = P.barThick;
  return { e, v, style: v ? { left: (e === 'left' ? 0 : W - th) + 'px', top: '0px', width: th + 'px', height: H + 'px' } : { top: (e === 'top' ? 0 : H - th) + 'px', left: '0px', height: th + 'px', width: W + 'px' } };
}
function usedWorkspaces() {
  const used = workspacesInUse(S.wm);
  const max = Math.max(5, S.wm.active, ...[...used].filter(x => x !== SPECIAL));
  return { used, max: Math.min(WS_COUNT, max) };
}
function renderBar() {
  const b = $('#bar'), G = barGeometry();
  Object.assign(b.style, G.style);
  b.className = G.v ? 'v' : 'h';
  const d = new Date(), hh = String(d.getHours()).padStart(2, '0'), mm = String(d.getMinutes()).padStart(2, '0');
  const { used, max } = usedWorkspaces();
  const fw = S.wm.focus ? S.wm.windows[S.wm.focus] : null;
  const tray = TRAY_APPS.filter(isRunning);
  const hoverWs = gesture && gesture.phase === 'grabbed' && gesture.target?.kind === 'workspace' ? gesture.target.ws : null;
  const sig = JSON.stringify([G, hh, mm, P.lang, S.wm.active, S.wm.special, [...used], fw?.title, tray, S.volume, S.muted, S.wifi, S.bt, S.notifications.length, S.dnd, S.mic, hoverWs, S.focus.keyboard, Object.values(EXT).map(e => e.kind)]);
  if (sig === barSig && !barDirty) return;
  barSig = sig; barDirty = false;
  const kb = S.focus.keyboard;
  const f = id => `data-fk="bar:${id}" class="bm ${kb === 'surf:bar:' + id || kb === 'bar:' + id ? 'kfocus' : ''} ${EXT.bar.kind === id ? 'open' : ''}"`;
  const wsDots = Array.from({ length: max }, (_, i) => i + 1).map(n => `<button data-ws="${n}" class="wsd ${n === S.wm.active && !S.wm.special ? 'on' : ''} ${used.has(n) ? 'used' : ''} ${hoverWs === n ? 'drop' : ''} ${kb === 'bar:ws:' + n ? 'kfocus' : ''}" title="${esc(t('bar.ws', { n }))}"><i></i></button>`).join('');
  const special = used.has(SPECIAL) || S.wm.special ? `<button data-ws="special" class="wsd sp ${S.wm.special ? 'on' : ''} ${hoverWs === SPECIAL ? 'drop' : ''}" title="${esc(t('bar.special'))}">S</button>` : '';
  const vol = S.muted ? 'volume-3' : S.volume > 50 ? 'volume' : 'volume-2';
  const clock = G.v ? `${ico('calendar', 18, 'var(--tertiary)')}<span>${hh}</span><span>${mm}</span>` : `${ico('calendar', 16, 'var(--tertiary)')}<span>${hh}:${mm}</span>`;
  b.innerHTML = `<button data-bar="session" ${f('session')} title="${esc(t('bar.session'))}"><span class="cube" data-logo>${LOGO}</span></button>
    <div class="ws" data-bar="workspaces" data-fk="bar:workspaces">${wsDots}${special}</div>
    <div class="title" title="${esc(fw?.title || '')}">${esc(fw ? fw.title : t('bar.desktop'))}</div>
    <span class="grow"></span>
    <button data-bar="clock" ${f('clock')}><span class="clock">${clock}</span></button>
    <span class="grow"></span>
    ${tray.map(a => `<button data-bar="tray" data-app="${a}" ${f('tray:' + a)} title="${esc(appName(APP[a]))}">${ico(APP[a].icon, 18)}</button>`).join('')}
    <button data-bar="status" ${f('status')}><span class="stat">${ico(S.wifi ? 'wifi' : 'wifi-off', 17)}${ico(S.bt ? 'bluetooth' : 'bluetooth-off', 17)}${ico(vol, 17)}${ico('battery-3', 17)}</span></button>
    <button data-bar="notifs" ${f('notifs')} title="${esc(t('bar.notifs'))}">${ico(S.dnd ? 'bell-off' : 'bell', 18)}${S.notifications.length ? `<b class="nb">${S.notifications.length}</b>` : ''}</button>
    ${S.mic ? `<span class="micdot" title="${esc(t('mod.mic'))}"></span>` : ''}`;
  b.querySelectorAll('[data-bar]').forEach(el => {
    el.addEventListener('click', ev => barModuleClick(el, ev));
    el.addEventListener('pointerenter', () => barHoverStart(el));
    el.addEventListener('pointerleave', barHoverEnd);
    el.addEventListener('contextmenu', ev => { ev.preventDefault(); if (el.dataset.bar === 'workspaces') openBarSurface('workspaces', el); });
  });
  b.querySelectorAll('[data-ws]').forEach(el => el.addEventListener('click', ev => {
    ev.stopPropagation();
    if (el.dataset.ws === 'special') toggleSpecial(S.wm); else switchWorkspace(S.wm, +el.dataset.ws);
    if (S.wm.focus) setKeyboard('win:' + S.wm.focus);
    renderBarSoon();
  }));
  b.querySelector('[data-bar="status"]').addEventListener('wheel', ev => { ev.preventDefault(); changeVolume(ev.deltaY < 0 ? 5 : -5); }, { passive: false });
  b.querySelector('.ws').addEventListener('wheel', ev => { ev.preventDefault(); const n = clamp(S.wm.active + (ev.deltaY > 0 ? 1 : -1), 1, WS_COUNT); switchWorkspace(S.wm, n); renderBarSoon(); }, { passive: false });
}

// The anchor of a module along the Bar's side, in the hole's side coordinates.
function barAnchor(el) {
  const g = frameGeo(), sr = $('#screen').getBoundingClientRect(), r = el.getBoundingClientRect();
  const cx = (r.left + r.width / 2 - sr.left) / scale, cy = (r.top + r.height / 2 - sr.top) / scale;
  return toSide(g.BF, cx, cy)[0];
}
// keep: a hover or a tab never closes what it points at (only a click toggles)
function openBarSurface(kind, el, item = null, keyboard = false, keep = false) {
  const key = el?.dataset.app ? kind + ':' + el.dataset.app : el?.dataset.power ? 'power' : kind;
  const e = EXT.bar;
  if (e.kind === kind && e.anchorKey === key) { if (!keep) closeSurface('bar'); return; }
  // A: one panel per module, so another module's panel comes out afresh
  if (P.barPanels === 'perModule' && e.kind && e.kind !== kind) { e.ext.snapTo(0); e.span.snapTo(40); }
  e.anchorKey = key;
  // the Bar re-renders: find the anchor again by what it is, not by its node
  e.anchorSel = el?.dataset.app ? `[data-bar="tray"][data-app="${el.dataset.app}"]` : el?.dataset.power ? '[data-power]' : `[data-bar="${kind === 'osd' ? 'status' : kind}"]:not([data-power])`;
  openSurface(kind, item, { anchor: el ? barAnchor(el) : e.anchor, keyboard });
  renderBarSoon();
}
// B: the envelope moves to another module, its content changes, it never closes.
function switchEnvelope(kind) {
  const el = $(`#bar [data-bar="${kind}"]:not([data-power])`);
  openBarSurface(kind, el, null, false, true);
}
// Hover: after a short dwell, a module's panel comes out (barPanelOpen = hover),
// or the open envelope moves to it. A grabbed card never opens one.
let barHoverTimer = 0;
function barHoverStart(el, kindOverride) {
  clearTimeout(barHoverTimer);
  const kind = kindOverride || el.dataset.bar;
  if (!ENVELOPE_KINDS.includes(kind)) return;
  const o = outputById(el.closest('[data-out]')?.dataset.out) || FOCUSED;
  barHoverTimer = setTimeout(() => onOutput(o, () => {
    if (gesture || drag) return;
    const open = !!EXT.bar.kind && EXT.bar.kind !== 'osd';
    if (!(P.barPanelOpen === 'hover' || (open && P.barPanels === 'envelope'))) return;
    if (EXT.bar.kind === kind) return;
    switchEnvelope(kind);
  }), P.barPanelDwellMs);
}
function barHoverEnd() { clearTimeout(barHoverTimer); }
function barModuleClick(el, ev) {
  ev.stopPropagation();
  const k = el.dataset.bar;
  setKeyboard('bar:' + (el.dataset.power ? 'power' : el.dataset.app ? 'tray:' + el.dataset.app : k));
  if (k === 'workspaces') return;
  if (k === 'tray') return openBarSurface('tray', el, { app: el.dataset.app });
  openBarSurface(k, el);
}
function changeVolume(d) {
  S.volume = clamp(S.volume + d, 0, 100); S.muted = false;
  const e = EXT.bar;
  if (e.kind && e.kind !== 'osd') { rerenderKind('status'); renderBarSoon(); return; }
  e.anchorSel = '[data-bar="status"]';
  openSurface('osd', { icon: 'volume', value: S.volume }, { anchor: barAnchor($('#bar [data-bar="status"]')) });
  renderBarSoon();
}

/* ---------- popover contents ---------- */
function sessionHTML() {
  const rows = [['lock', 'lock'], ['logout', 'logout'], ['suspend', 'zzz'], ['reboot', 'refresh'], ['poweroff', 'power']];
  return `<div class="sheet"><div class="who"><span class="cube">${LOGO}</span><span><b>tension</b><small>Gnosix 26.11 « Ardoise »</small></span></div>${rows.map(([k, i], n) => `<button class="row ${k === 'poweroff' ? 'danger' : ''}" data-sess="${k}" data-fk="bar:sess:${k}">${ico(i, 16)}<span>${esc(t('sess.' + k))}</span><kbd>${n + 1}</kbd></button>`).join('')}</div>`;
}
function clockHTML() {
  const d = new Date(), y = d.getFullYear(), m = d.getMonth();
  const first = (new Date(y, m, 1).getDay() + 6) % 7, days = new Date(y, m + 1, 0).getDate();
  const loc = P.lang === 'fr' ? 'fr-FR' : 'en-GB';
  const wd = Array.from({ length: 7 }, (_, i) => new Date(2024, 0, 1 + i).toLocaleDateString(loc, { weekday: 'narrow' }));
  let cells = '';
  for (let i = 0; i < first; i++) cells += '<span></span>';
  for (let i = 1; i <= days; i++) cells += `<span class="${i === d.getDate() ? 'today' : ''}">${i}</span>`;
  const sp = isRunning('spotify');
  return `<div class="dash"><div class="big">${d.toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' })}</div><div class="date">${esc(d.toLocaleDateString(loc, { weekday: 'long', day: 'numeric', month: 'long' }))}</div>
    <div class="cal"><div class="mh">${esc(d.toLocaleDateString(loc, { month: 'long', year: 'numeric' }))}</div><div class="g">${wd.map(x => `<b>${x}</b>`).join('')}${cells}</div></div>
    <div class="wx">${ico('cloud-rain', 22, '#a5c8ff')}<span>11°<small>${esc(t('dash.weather'))}</small></span></div>
    <div class="media ${sp ? '' : 'off'}">${ico('music', 18, '#3fbf6f')}<span><b>Ardoise</b><small>${esc(sp ? 'Spotify' : t('dash.noMedia'))}</small></span>
      <button data-media="prev" data-fk="bar:media:prev" ${sp ? '' : 'disabled'}>${ico('player-skip-back', 16)}</button><button data-media="play" data-fk="bar:media:play" ${sp ? '' : 'disabled'}>${ico(S.playing ? 'player-pause' : 'player-play', 16)}</button><button data-media="next" data-fk="bar:media:next" ${sp ? '' : 'disabled'}>${ico('player-skip-forward', 16)}</button></div></div>`;
}
function trayHTML(item) {
  const a = APP[item.app], wins = windowsOf(item.app);
  return `<div class="sheet"><h3>${ico(a.icon, 16, a.color)} ${esc(appName(a))}</h3>
    <button class="row" data-tray="show" data-fk="bar:tray:show">${ico('app-window', 16)}<span>${esc(t('tray.show'))}</span></button>
    <button class="row" data-tray="mute" data-fk="bar:tray:mute">${ico('bell-off', 16)}<span>${esc(item.app === 'spotify' ? (S.playing ? t('tray.pause') : t('tray.play')) : t('tray.mute'))}</span></button>
    <div class="hr"></div>
    <button class="row danger" data-tray="quit" data-fk="bar:tray:quit">${ico('x', 16)}<span>${esc(t('tray.quit', { n: wins.length }))}</span></button></div>`;
}
function statusHTML() {
  return `<div class="stat-p">
    <div class="tiles"><button data-st="wifi" class="${S.wifi ? 'on' : ''}" data-fk="bar:st:wifi">${ico('wifi', 18)}<span>Wi-Fi<small>${S.wifi ? 'gnu6-lab' : t('st.off')}</small></span></button>
    <button data-st="bt" class="${S.bt ? 'on' : ''}" data-fk="bar:st:bt">${ico('bluetooth', 18)}<span>Bluetooth<small>${S.bt ? 'RB-UNI' : t('st.off')}</small></span></button>
    <button data-st="dnd" class="${S.dnd ? 'on' : ''}" data-fk="bar:st:dnd">${ico('moon', 18)}<span>${esc(t('st.dnd'))}<small>${S.dnd ? t('st.on') : t('st.off')}</small></span></button>
    <button data-st="mute" class="${S.muted ? 'on' : ''}" data-fk="bar:st:mute">${ico('volume-3', 18)}<span>${esc(t('st.mute'))}<small>${S.muted ? t('st.on') : t('st.off')}</small></span></button></div>
    <label class="sl">${ico('volume', 18)}<input type="range" min="0" max="100" value="${S.volume}" data-sl="volume" data-fk="bar:st:vol"><output>${S.volume}</output></label>
    <label class="sl">${ico('sun', 18)}<input type="range" min="5" max="100" value="${S.brightness}" data-sl="brightness" data-fk="bar:st:bri"><output>${S.brightness}</output></label>
    <div class="batt">${ico('battery-3', 18)}<span>${esc(t('st.battery'))}</span></div></div>`;
}
function notifsHTML() {
  const list = S.notifications;
  return `<div class="notifs"><div class="nh"><b>${esc(t('bar.notifs'))}</b><button data-n="dnd" class="${S.dnd ? 'on' : ''}" data-fk="bar:n:dnd">${ico(S.dnd ? 'bell-off' : 'bell', 14)} ${esc(t('st.dnd'))}</button><button data-n="clear" data-fk="bar:n:clear" ${list.length ? '' : 'disabled'}>${esc(t('n.clear'))}</button></div>
    <div class="nl" data-scroll="n">${list.map(n => `<div class="nn">${ico(n.icon, 20, APP[n.app]?.color || '#c2c1ff')}<span><b>${esc(n.title)}</b><small>${esc(n.body)}</small></span><time>${n.at.toTimeString().slice(0, 5)}</time><button data-ndel="${n.id}" aria-label="×">${ico('x', 14)}</button></div>`).join('') || `<p class="empty-note">${esc(t('n.none'))}</p>`}</div></div>`;
}
function osdHTML(item) {
  return `<div class="osd">${ico(S.muted ? 'volume-3' : 'volume', 20)}<div class="lv"><i style="width:${S.muted ? 0 : S.volume}%"></i></div><output>${S.volume}</output></div>`;
}
function workspacesHTML() {
  const area = winArea(), sc = 44 / area.h;
  return `<div class="wso">${Array.from({ length: 10 }, (_, i) => i + 1).map(n => {
    const rects = layoutWorkspace(S.wm, n, area);
    return `<button data-wso="${n}" class="${n === S.wm.active ? 'on' : ''}" data-fk="bar:wso:${n}"><svg width="${area.w * sc}" height="44">${Object.entries(rects).map(([id, r]) => r ? `<rect x="${(r.x - area.x) * sc}" y="${(r.y - area.y) * sc}" width="${r.w * sc}" height="${r.h * sc}" rx="2" fill="${APP[S.wm.windows[id].app].color}" opacity=".7"/>` : '').join('')}</svg><small>${n}</small></button>`;
  }).join('')}</div>`;
}

function wireBarSurface(root, e) {
  root.querySelectorAll('[data-sess]').forEach(b => b.onclick = () => {
    closeSurface('bar');
    const k = b.dataset.sess;
    if (k === 'lock') { S.locked = true; renderLock(); }
    else notify(null, t('sess.' + k), t('sess.simulated'), 'power');
  });
  root.querySelectorAll('[data-media]').forEach(b => b.onclick = () => { if (b.dataset.media === 'play') S.playing = !S.playing; else notify('spotify', 'Spotify', t('media.' + b.dataset.media)); rerenderKind('clock'); });
  root.querySelectorAll('[data-tray]').forEach(b => b.onclick = () => {
    const app = e.item.app, k = b.dataset.tray;
    closeSurface('bar');
    if (k === 'show') activateApp(app);
    if (k === 'mute') { if (app === 'spotify') S.playing = !S.playing; else notify(app, appName(APP[app]), t('tray.muted')); }
    if (k === 'quit') windowsOf(app).forEach(w => closeWindow(S.wm, w.id));
  });
  root.querySelectorAll('[data-st]').forEach(b => b.onclick = () => {
    const k = b.dataset.st;
    if (k === 'wifi') S.wifi = !S.wifi; if (k === 'bt') S.bt = !S.bt; if (k === 'dnd') S.dnd = !S.dnd; if (k === 'mute') S.muted = !S.muted;
    rerenderKind('status'); renderBarSoon();
  });
  root.querySelectorAll('[data-sl]').forEach(i => i.oninput = () => { S[i.dataset.sl] = +i.value; i.nextElementSibling.textContent = i.value; if (i.dataset.sl === 'volume') S.muted = false; renderBarSoon(); });
  root.querySelectorAll('[data-n]').forEach(b => b.onclick = () => { if (b.dataset.n === 'dnd') S.dnd = !S.dnd; else S.notifications = []; rerenderKind('notifs'); openSurface('notifs'); renderBarSoon(); });
  root.querySelectorAll('[data-ndel]').forEach(b => b.onclick = () => { S.notifications = S.notifications.filter(n => n.id !== +b.dataset.ndel); rerenderKind('notifs'); openSurface('notifs'); renderBarSoon(); });
  root.querySelectorAll('[data-wso]').forEach(b => b.onclick = () => { switchWorkspace(S.wm, +b.dataset.wso); rerenderKind('workspaces'); renderBarSoon(); });
}

function renderLock() {
  const el = $('#lock');
  el.style.display = S.locked ? 'grid' : 'none';
  if (!S.locked) return;
  const d = new Date(), loc = P.lang === 'fr' ? 'fr-FR' : 'en-GB';
  el.innerHTML = `<div><div class="big">${d.toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' })}</div><div>${esc(d.toLocaleDateString(loc, { weekday: 'long', day: 'numeric', month: 'long' }))}</div><button id="unlock">${ico('lock', 16)} ${esc(t('sess.unlock'))}</button></div>`;
  el.querySelector('#unlock').onclick = () => { S.locked = false; renderLock(); };
}
