/* ---------- outputs: the lab's monitors ----------
   Each output is a monitor of its own, as in Hyprland: its root (a copy of
   #screen), its size, its active workspace, and everything the page draws on
   it — the Bar, the Deck, the surfaces, the flights, the gesture under way,
   the keyboard focus. The windows, the common hand, the stash and the
   settings are one for all; J10's local cards are keyed by the output's id.

   The code that draws runs on one output at a time: useOutput(o) puts that
   output's state into the page's globals (and $ looks inside its root). The
   page rests on the focused output between frames and events. */

const SCREEN2 = { portrait: [1080, 1920], landscape: [1920, 1080], qhd: [2560, 1440] };
const OUT_GAP = 48;          // between two outputs on the stage, in screen pixels
let pristine = null;         // a clean copy of #screen, taken before the first draw
let outputsSig = '';
let savedOuts = null;        // the outputs' workspaces from the layout memory

// Hyprland gives a new monitor the first workspace no one shows, an empty one if it can.
function freeWs() {
  const shown = new Set(OUTS.map(shownWs));
  const used = new Set(Object.values(S.wm.windows).map(w => w.ws));
  for (let n = 1; n <= WS_COUNT; n++) if (!shown.has(n) && !used.has(n)) return n;
  for (let n = 1; n <= WS_COUNT; n++) if (!shown.has(n)) return n;
  return WS_COUNT;
}
// What the layout memory keeps of the outputs: the workspace each one shows.
function outputsMemory() {
  return Object.fromEntries(OUTS.map(o => [o.id, o === OUT ? { active: S.wm.active, previous: S.wm.previous, special: S.wm.special } : { ...o.ws }]));
}

function bagOf() {
  return { pointer, winAnim, wsOff, wsFade, specialFade, lastActiveWs, drawnRects, deckSig, lastFrame, clipStr, drag, gesture, grabExitSlot, held, prev, winHeld, motionFlights, motionLoose, barSig, barDirty, logoS, barShow, barLeaveAt, EXT, dk, W, H, focus: S.focus };
}
function loadBag(b) {
  ({ pointer, winAnim, wsOff, wsFade, specialFade, lastActiveWs, drawnRects, deckSig, lastFrame, clipStr, drag, gesture, grabExitSlot, held, prev, winHeld, motionFlights, motionLoose, barSig, barDirty, logoS, barShow, barLeaveAt, EXT, dk, W, H } = b);
  S.focus = b.focus;
}
function freshBag(w, h, active) {
  const [off, fade] = wsSprings(active);
  return { pointer: null, winAnim: new Map(), wsOff: off, wsFade: fade, specialFade: new Spring(0), lastActiveWs: active, drawnRects: {}, deckSig: '', lastFrame: null, clipStr: '', drag: null, gesture: null, grabExitSlot: null, held: newHeld(), prev: newPrev(), winHeld: null, motionFlights: new Map(), motionLoose: [], barSig: '', barDirty: true, logoS: new Spring(0), barShow: new Spring(0), barLeaveAt: 0, EXT: {}, dk: newDk(), W: w, H: h, focus: newFocus() };
}

// Its workspace state lives in the WM while it is drawn, in o.ws otherwise.
function useOutput(o) {
  if (!o || o === OUT) return;
  if (OUT) {
    OUT.bag = bagOf();
    if (S.wm) OUT.ws = { active: S.wm.active, previous: S.wm.previous, special: S.wm.special };
  }
  OUT = o;
  loadBag(o.bag);
  if (S.wm && o.ws) { S.wm.active = o.ws.active; S.wm.previous = o.ws.previous; S.wm.special = o.ws.special; }
  S.screen = o.id;
}
function withOutput(o, fn) {
  const back = OUT;
  useOutput(o);
  try { return fn(); } finally { useOutput(back); }
}
const outputById = id => OUTS.find(o => o.id === id);
// The workspace each output shows, the one being drawn included.
const shownWs = o => (o === OUT ? S.wm.active : o.ws.active);

// Hyprland: a workspace is shown on one monitor. An action that brought the
// output onto a workspace another output shows (a Bar dot, Super+n, a focus
// that followed a window) goes back, and the focus goes to that other output.
function reconcileOutputs() {
  if (!S.wm || OUTS.length < 2) return;
  const other = OUTS.find(o => o !== OUT && o.ws.active === S.wm.active);
  if (!other) return;
  const used = new Set(OUTS.filter(o => o !== OUT).map(o => o.ws.active));
  let back = S.wm.previous;
  if (used.has(back) || back === S.wm.active) { back = 1; while (used.has(back) && back < WS_COUNT) back++; }
  S.wm.active = back;
  focusOutput(other);
}
function focusOutput(o) {
  if (!o || o === FOCUSED) return;
  // the cursor left the old one
  withOutput(FOCUSED, () => { pointer = null; });
  FOCUSED = o;
  useOutput(o);
  renderBarSoon();
}

/* ---------- the outputs' roots and their place on the stage ---------- */

function makeOutput(id, root, w, h, active) {
  root.dataset.out = id;
  root.style.width = w + 'px'; root.style.height = h + 'px';
  for (const svg of root.querySelectorAll('#edge, #guides')) { svg.setAttribute('width', w); svg.setAttribute('height', h); }
  const o = { id, root, w, h, x: 0, y: 0, bag: freshBag(w, h, active), ws: { active, previous: active, special: false } };
  OUTS.push(o);
  withOutput(o, () => {
    for (const slot of ['deck', 'discard', 'bar']) { EXT[slot] = new Ext(slot); $('#surfaces').appendChild(EXT[slot].el); }
  });
  bindOutput(o);
  return o;
}

// The first output is the page's #screen; the second is made from the pristine copy.
// (the second one is added once the windows exist: syncOutputs)
function initOutputs() {
  const root = $('#screen');
  pristine = root.cloneNode(true);
  const main = makeOutput('main', root, 1920, 1080, 1);
  FOCUSED = main;
  useOutput(main);
}

// P.screen2 / P.screen2Side changed (a setting, a preset, a reset): rebuild the second output.
function syncOutputs(force = false) {
  const sig = `${P.screen2}|${P.screen2Side}`;
  if (sig === outputsSig && !force) return;
  outputsSig = sig;
  const main = OUTS[0];
  let side = OUTS[1];
  const dims = SCREEN2[P.screen2];
  if (side && (!dims || side.w !== dims[0] || side.h !== dims[1])) {
    if (FOCUSED === side) focusOutput(main);
    useOutput(main);
    side.root.remove();
    OUTS.splice(1);
    side = null;
  }
  if (!side && dims) {
    const saved = savedOuts && savedOuts.side;
    const ws = saved && saved.active !== shownWs(main) ? saved.active : freeWs();
    const root = pristine.cloneNode(true);
    $('#holder').appendChild(root);
    makeOutput('side', root, dims[0], dims[1], ws);
  }
  placeOutputs();
  fit();
  renderBarSoon();
}

function placeOutputs() {
  const [main, side] = OUTS;
  main.x = 0; main.y = 0;
  if (side) {
    side.x = P.screen2Side === 'left' ? -(side.w + OUT_GAP) : main.w + OUT_GAP;
    side.y = Math.round((main.h - side.h) / 2);   // centres level
  }
}
function outputsBox() {
  const x0 = Math.min(...OUTS.map(o => o.x)), y0 = Math.min(...OUTS.map(o => o.y));
  const x1 = Math.max(...OUTS.map(o => o.x + o.w)), y1 = Math.max(...OUTS.map(o => o.y + o.h));
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

// The output under a point of the page (client coordinates).
function outputAt(cx, cy) {
  return OUTS.find(o => { const r = o.root.getBoundingClientRect(); return cx >= r.left && cx < r.right && cy >= r.top && cy < r.bottom; }) || null;
}

/* ---------- input: each event runs on its output ---------- */

// Run a handler on an output, then settle: one workspace per output, and the
// page back on the focused output.
function onOutput(o, fn) {
  useOutput(o);
  try { fn(); } finally { reconcileOutputs(); useOutput(FOCUSED); }
}
function bindOutput(o) {
  const root = o.root;
  root.addEventListener('pointerdown', ev => { if (o !== FOCUSED && !busy()) focusOutput(o); onOutput(FOCUSED, () => onPointerDown(ev)); });
  // the click that follows a press spent on closing a menu does nothing more (J5)
  root.addEventListener('click', ev => { if (now() < swallowClickUntil) { ev.stopPropagation(); ev.preventDefault(); swallowClickUntil = 0; } }, true);
  root.addEventListener('pointerleave', () => withOutput(o, () => { if (!gesture && !drag) pointer = null; }));
  root.addEventListener('contextmenu', ev => { ev.preventDefault(); onOutput(o, () => { if (stashHeldWindowCard()) return; if (drag && drag.kind === 'win-move') cancelWinDrag(); }); });
}
// A gesture or a window drag holds the pointer on its output until it ends.
const busy = () => !!(gesture || drag);
function onWindowPointerMove(ev) {
  const o = outputAt(ev.clientX, ev.clientY);
  if (o && o !== FOCUSED) { if (!busy()) focusOutput(o); else carryTo(o); }
  onOutput(FOCUSED, () => onPointerMove(ev));
}

/* ---------- step 2: what the pointer carries crosses to the other output ----------
   A grabbed card (from a Deck, the AppStack, or a window held as a card) and a
   window being moved follow the pointer onto the other output, where every
   target is that output's own: its Deck, its tiles, its Bar. Each output
   counts from its own corner, so the carried coordinates change frame. A
   press not yet grabbed, a reorder inside a Deck, and a resize stay home. */
function carryTo(o) {
  const g = gesture, d = drag;
  if (g && g.phase !== 'grabbed') return false;
  if (d && d.kind !== 'win-move') return false;
  if (!g && !d) return false;
  const from = OUT, dx = from.x - o.x, dy = from.y - o.y;
  const h = held, wh = winHeld;
  // the origin lets go: its held card hides, its Deck closes the gap, its discard goes
  gesture = null; drag = null; winHeld = null; grabExitSlot = null; held = newHeld();
  closeSurface('discard');
  focusOutput(o);
  if (g) {
    gesture = { ...g, x: g.x + dx, y: g.y + dy, x0: g.x0 + dx, y0: g.y0 + dy, source: { ...g.source, el: null }, target: null, home: g.home || from.id };
    for (const k of ['x', 'y']) { const sp = h[k], by = k === 'x' ? dx : dy; sp.v += by; sp.t += by; }
    h.shown = false;           // drawn again in this output's #held
    held = h;
    winHeld = wh;
    onGrab();
  }
  if (d) carryWindowMove(d, dx, dy);
  return true;
}

// A window moved across outputs joins the workspace the new output shows; the
// layouts it passed through are kept, so a cancel puts every one of them back.
function carryWindowMove(d, dx, dy) {
  const w = S.wm.windows[d.id];
  if (!w) return;
  const ws = S.wm.active;
  const visits = { ...(d.visits || {}) };
  if (d.homeWs == null) d.homeWs = w.ws;
  if (visits[ws] == null && ws !== d.homeWs) visits[ws] = snapshotLayout(S.wm, ws);
  if (w.floating) { w.float.x += dx; w.float.y += dy; }
  moveToWorkspace(S.wm, d.id, ws, true);
  drag = { ...d, visits, x0: d.x0 + dx, y0: d.y0 + dy, ox: d.ox != null ? d.ox + dx : d.ox, oy: d.oy != null ? d.oy + dy : d.oy, hint: null, hintKey: null, carried: true };
}
