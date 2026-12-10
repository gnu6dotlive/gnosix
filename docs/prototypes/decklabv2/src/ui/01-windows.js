/* ---------- windows: Hyprland's side of the desktop ---------- */

function winArea() {
  const g = frameGeo(true), R = g.R;
  const a = { x: R.x0, y: R.y0, w: R.x1 - R.x0, h: R.y1 - R.y0 };
  if (P.reserveDeck) {
    const [, ch] = cardDims(), d = P.pad * 2 + (g.vert ? cardDims()[0] : ch);
    if (g.de === 'bottom') a.h -= d; else if (g.de === 'top') { a.y += d; a.h -= d; }
    else if (g.de === 'left') { a.x += d; a.w -= d; } else a.w -= d;
  }
  return a;
}
// (one set per output: 10b-outputs.js swaps them)
let winAnim = new Map();     // id → { x, y, w, h, a, s: Spring, el, closing }
let wsOff = {};              // workspace → Spring (slide offset, in screens: -1…1)
let wsFade = {};             // workspace → Spring (opacity, for the fade animation)
function wsSprings(active) {
  const off = {}, fade = {};
  for (let i = 1; i <= WS_COUNT; i++) { off[i] = new Spring(0); fade[i] = new Spring(i === active ? 1 : 0); }
  return [off, fade];
}
[wsOff, wsFade] = wsSprings(1);
let specialFade = new Spring(0);
let lastActiveWs = 1;

function windowContent(w) {
  const a = APP[w.app];
  const head = `<div class="wh">${ico(a.icon, 15, a.color)}<span>${esc(appName(a))}</span><span class="wt" data-title></span><span class="wpin">${ico('pin', 12)}</span></div>`;
  let body = '';
  switch (w.app) {
    case 'terminal':
      body = `<div class="term"><span class="dim">~/Projects/gnosix</span> <span class="ok">❯</span> cargo xtask ci\nci: 41 of 41 checks passed\noverall: PASS\n<span class="dim">~/Projects/gnosix</span> <span class="ok">❯</span> hyprctl -j monitors | jq '.[].reserved'\n[44,10,10,10]\n<span class="dim">~/Projects/gnosix</span> <span class="ok">❯</span> <span data-typed></span><span class="caret">█</span></div>`; break;
    case 'code':
      body = `<div class="code">${['<b>pub fn</b> deck_profile(cards: &[Card], m: f32) -> Profile {', '    <i>// every contour point keeps the margin m</i>', '    <b>let</b> spans = cards.iter().map(|c| c.inflated_span(m));', '    Profile::from_envelope(spans, m)', '}', '', '<b>impl</b> Card {', '    <b>fn</b> inflated_top(&amp;self, m: f32, u: f32) -> f32 { … }', '}'].map((l, i) => `<div><em>${i + 1}</em>${l}</div>`).join('')}</div>`; break;
    case 'files':
      body = `<div class="fgrid">${['Documents', 'Images', 'Musique', 'Projects', 'Téléchargements', 'Vidéos', 'notes.md', 'deck.json'].map((n, i) => `<span>${ico(i < 6 ? 'folder' : 'file', 34, i < 6 ? '#e7bf72' : '#9c98a6', 1.6)}<small>${n}</small></span>`).join('')}</div>`; break;
    case 'spotify':
      body = `<div class="player"><div class="cover"></div><div><b>Ardoise</b><br><small>Gnosix — 26.11</small><div class="prog"><i style="width:38%"></i></div></div></div>`; break;
    default:
      body = `<div class="page"><div class="ln" style="width:42%;height:22px"></div><div class="ln" style="width:76%"></div><div class="ln" style="width:64%"></div>${Array.from({ length: 6 }, (_, k) => `<span class="blk" style="width:${130 + (k * 53 % 90)}px;height:${80 + (k * 37 % 60)}px"></span>`).join('')}<div class="ln" style="width:70%"></div></div>`;
  }
  return `<div class="wc">${head}<div class="wb">${body}</div><div class="dimmer"></div></div>`;
}

function ensureWinEl(w) {
  let A = winAnim.get(w.id);
  if (A) return A;
  const el = document.createElement('div');
  el.className = 'win';
  el.dataset.win = w.id;
  el.innerHTML = `<div class="gbar"></div>` + windowContent(w);
  $('#wins').appendChild(el);
  A = { x: new Spring(0), y: new Spring(0), w: new Spring(0), h: new Spring(0), a: new Spring(0), s: new Spring(P.popin / 100), el, fresh: true };
  A.a.t = 1; A.s.t = 1;
  winAnim.set(w.id, A);
  return A;
}

// Where every window is drawn this frame (after animation), for hit tests.
let drawnRects = {};

function windowsFrame(dt) {
  syncWmCfg();
  const wm = S.wm, area = winArea(), k = 300 * P.winAnimMs * P.winAnimMs;
  wm.cursor = pointer ? [pointer[0], pointer[1]] : null;
  // workspace animation: Hyprland's styles slide, slidevert, fade, slidefade, or none
  const anim = P.wsAnim, slides = anim === 'slide' || anim === 'slidevert' || anim === 'slidefade', fades = anim === 'fade' || anim === 'slidefade';
  if (wm.active !== lastActiveWs) {
    const dir = wm.active > lastActiveWs ? 1 : -1;
    wsOff[lastActiveWs].snapTo(0); wsOff[lastActiveWs].t = slides ? -dir : 0;
    wsOff[wm.active].snapTo(slides ? dir : 0); wsOff[wm.active].t = 0;
    wsFade[lastActiveWs].snapTo(1); wsFade[lastActiveWs].t = 0;
    wsFade[wm.active].snapTo(fades ? 0 : 1); wsFade[wm.active].t = 1;
    lastActiveWs = wm.active;
  }
  const instant = P.reduced || anim === 'none';
  for (let i = 1; i <= WS_COUNT; i++) {
    wsOff[i].step(dt, k * .8, 1, instant);
    wsFade[i].step(dt, fades ? k : k * 50, 1, instant);
  }
  // the offset of a workspace on screen, in px
  const offOf = ws => {
    if (ws === SPECIAL) return [0, 0];
    const f = wsOff[ws].v;
    return anim === 'slidevert' ? [0, f * H] : anim === 'slidefade' ? [f * W * .2, 0] : [f * W, 0];
  };
  specialFade.t = wm.special ? 1 : 0;
  specialFade.step(dt, k, 1, P.reduced);

  const visibleWs = [];
  for (let i = 1; i <= WS_COUNT; i++) {
    const moving = Math.abs(wsOff[i].v) > .001 || Math.abs(wsOff[i].t) > 0;
    const shown = slides ? Math.abs(wsOff[i].v) < .999 && moving : wsFade[i].v > .01;
    if (i === wm.active || shown) visibleWs.push(i);
  }
  const targets = {};
  for (const ws of visibleWs) {
    const rects = layoutWorkspace(wm, ws, area);
    for (const [id, r] of Object.entries(rects)) targets[id] = { r: r || { x: 0, y: 0, w: W, h: H }, ws, full: !r };
  }
  if (wm.special || specialFade.v > .01) {
    const rects = layoutWorkspace(wm, SPECIAL, area);
    for (const [id, r] of Object.entries(rects)) targets[id] = { r: r || { x: 0, y: 0, w: W, h: H }, ws: SPECIAL, full: !r };
  }
  $('#specialDim').style.opacity = (specialFade.v * P.dimSpecial).toFixed(3);

  drawnRects = {};
  const active = wm.focus, kbWin = S.focus.keyboard === 'win:' + active;
  for (const [id, A] of winAnim) {
    const w = wm.windows[id], T = targets[id];
    if (!w) {
      // closing: shrink and fade, then go
      A.a.t = 0; A.s.t = .86;
      A.a.step(dt, k * 1.4, 1, P.reduced); A.s.step(dt, k * 1.4, 1, P.reduced);
      if (A.a.v < .02) { A.el.remove(); winAnim.delete(id); continue; }
    } else if (!T || A.hidden) { A.el.style.display = 'none'; continue; }
    if (w && T) {
      const moving = drag && drag.kind === 'win-move' && drag.id === id;
      let r = T.r;
      if (moving) r = { x: pointer[0] - drag.gx * drag.rw, y: pointer[1] - drag.gy * drag.rh, w: drag.rw, h: drag.rh };
      const [ox, oy] = offOf(T.ws);
      if (A.fresh) {
        // pop in where it lands (Hyprland's popin 86 %)
        A.x.snapTo(r.x); A.y.snapTo(r.y); A.w.snapTo(r.w); A.h.snapTo(r.h);
        if (A.flyFrom) { A.a.snapTo(1); A.s.snapTo(1); }
        A.fresh = false;
      }
      A.x.t = r.x; A.y.t = r.y; A.w.t = r.w; A.h.t = r.h;
      const snap = P.reduced || moving;
      for (const s of [A.x, A.y, A.w, A.h]) s.step(dt, k, .95, snap);
      A.a.step(dt, k, 1, P.reduced); A.s.step(dt, k, .85, P.reduced);
      const fade = T.ws === SPECIAL ? specialFade.v : fades ? wsFade[T.ws].v : 1;
      const isActive = id === active;
      const el = A.el;
      el.style.display = 'block';
      el.style.transform = `translate(${A.x.v + ox}px,${A.y.v + oy}px) scale(${A.s.v})`;
      el.style.width = A.w.v + 'px'; el.style.height = A.h.v + 'px';
      el.style.opacity = (A.a.v * fade * (T.full ? 1 : isActive ? P.activeOpacity : P.inactiveOpacity)).toFixed(3);
      el.style.boxShadow = P.shadow && !T.full ? `0 ${P.shadowRange * .3}px ${P.shadowRange}px rgba(0,0,0,${isActive ? .5 : .32})` : 'none';
      groupBarFrame(w, el, isActive);
      el.classList.toggle('pinned', !!w.pinned);
      el.classList.toggle('pseudo', !!w.pseudo);
      el.style.zIndex = T.full ? 40 : moving ? 39 : (w.floating ? 20 : 10) + (T.ws === SPECIAL ? 15 : 0) + (isActive ? 2 : 0);
      el.style.padding = P.borderSize + 'px';
      el.style.borderRadius = (T.full ? 0 : P.winRounding) + 'px';
      el.style.background = isActive
        ? `linear-gradient(${P.gradAngle}deg, ${P.activeA}, ${P.activeB})`
        : P.inactiveBorder;
      el.classList.toggle('kb', isActive && kbWin);
      el.classList.toggle('lastActive', isActive && !kbWin);
      el.querySelector('.wc').style.borderRadius = Math.max(0, (T.full ? 0 : P.winRounding) - P.borderSize) + 'px';
      el.querySelector('.dimmer').style.opacity = P.dimInactive && !isActive ? P.dimStrength : 0;
      const tt = el.querySelector('[data-title]');
      const title = w.title || '';
      if (tt.textContent !== title) tt.textContent = title;
      const typed = el.querySelector('[data-typed]');
      if (typed && typed.textContent !== (S.termText[id] || '')) typed.textContent = S.termText[id] || '';
      el.querySelector('.caret')?.classList.toggle('on', isActive && kbWin);
      if (fade > .5 && Math.abs(ox) < 1 && Math.abs(oy) < 1) drawnRects[id] = { x: A.x.v, y: A.y.v, w: A.w.v, h: A.h.v, z: +el.style.zIndex };
    } else {
      A.el.style.opacity = A.a.v.toFixed(3);
      A.el.style.transform = `translate(${A.x.v}px,${A.y.v}px) scale(${A.s.v})`;
    }
  }
  // new windows
  for (const id of Object.keys(targets)) if (!winAnim.has(id)) ensureWinEl(wm.windows[id]);
}

// A group shows its members as tabs above the visible one (Hyprland's groupbar).
function groupBarFrame(w, el, isActive) {
  const bar = el.firstElementChild, wc = el.querySelector('.wc');
  const g = w.group ? S.wm.groups[w.group] : null;
  if (!g) { if (bar.dataset.sig) { bar.dataset.sig = ''; bar.innerHTML = ''; } bar.style.display = 'none'; wc.style.height = '100%'; return; }
  const sig = g.members.join(',') + '|' + g.active + '|' + isActive + '|' + P.lang;
  bar.style.display = 'flex'; bar.style.height = P.groupBar + 'px';
  wc.style.height = `calc(100% - ${P.groupBar + 2}px)`;
  if (bar.dataset.sig === sig) return;
  bar.dataset.sig = sig;
  bar.innerHTML = g.members.map((m, i) => {
    const mw = S.wm.windows[m], a = APP[mw.app];
    return `<span class="gtab ${i === g.active ? 'on' : ''}" data-gtab="${m}">${ico(a.icon, 12, a.color)}<i>${esc(mw.title)}</i></span>`;
  }).join('');
}

function windowAt(x, y) {
  let best = null, z = -1;
  for (const [id, r] of Object.entries(drawnRects)) if (contains(r, x, y) && r.z > z) { best = id; z = r.z; }
  return best;
}

/* ---------- running apps, launching, focus ---------- */
function windowsOf(app) { return Object.values(S.wm.windows).filter(w => w.app === app); }
function isRunning(app) { return windowsOf(app).length > 0; }
let titleSeq = {};
function launchApp(app, where = {}) {
  titleSeq[app] = (titleSeq[app] || 0) + 1;
  const n = titleSeq[app];
  const ws = where.ws ?? currentWs(S.wm);
  const area = winArea();
  // where Hyprland would split: smart_split / force_split / use_active_for_splits, from the cursor
  let hint = where.hint || null;
  if (!hint && ws === currentWs(S.wm)) { layoutWorkspace(S.wm, ws, area); hint = openHint(S.wm, ws, area, pointer?.[0], pointer?.[1]); }
  const id = openWindow(S.wm, app, { ws, hint, focus: !where.silent, title: windowTitle(app, n), area });
  if (!where.silent) setKeyboard('win:' + id);
  const A = ensureWinEl(S.wm.windows[id]);
  if (where.fromRect) {
    // the flight already showed the card turning into this window: no pop-in
    A.flyFrom = where.fromRect; A.a.snapTo(1); A.s.snapTo(1);
  }
  return id;
}
function windowTitle(app, n) {
  const T = { terminal: 'zsh — ~/Projects/gnosix', code: 'material.rs — gnosix', firefox: 'Hyprland Wiki — Dwindle Layout', chrome: 'decklabv2', files: 'Projects', discord: '#gnosix', spotify: 'Ardoise', mail: 'Boîte de réception (3)' };
  return (T[app] || appName(APP[app])) + (n > 1 ? ` (${n})` : '');
}
function focusWin(id) {
  if (!S.wm.windows[id]) return;
  focusWindow(S.wm, id);
  setKeyboard('win:' + id);
}
function activateApp(app) {
  // a click on a running card: focus its last window; again: cycle its windows
  const wins = windowsOf(app);
  if (!wins.length) return launchApp(app);
  const order = S.wm.history.filter(id => S.wm.windows[id]?.app === app);
  const cur = S.wm.focus && S.wm.windows[S.wm.focus]?.app === app;
  const next = cur && order.length > 1 ? order[order.length - 1] : order[0] || wins[0].id;
  focusWin(next);
}
