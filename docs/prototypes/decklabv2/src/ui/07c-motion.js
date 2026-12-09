/* ---------- motion runtime: plays the contracts of src/motion.js ----------
   One flight engine for every object that travels between two places of the
   shell. A flight is an object with two faces (what it is at its source, what
   it becomes at its target), drawn at their own natural size and scaled to the
   current rect, so the content never reflows mid-air. Its ends are resolved
   live (a function of time), so a target that moves (a card that slides in
   the Deck, a tile that reflows) is still where the flight lands. */

const MOTION = defaultContracts();
let motionFlights = new Map();   // key → flight (one object, one flight)

// The operator's per-contract settings (duration, path, arc, turn), then the
// lab's global tempo.
function contractFor(from, to) {
  const c = resolveContract(MOTION, from, to, P.motion || {});
  if (!c) return null;
  const scaled = { ...c, dur: c.dur * (P.flightMs / 320) };
  return P.reduced ? reducedContract(scaled) : scaled;
}

// play(from, to, opts)
//   key      one object, one flight: a new flight with the same key takes over
//            from where the previous one is (no jump), whatever its direction
//   source   rect, or () => rect        where it starts (default: the live flight)
//   target   rect, or () => rect        where it lands, resolved every frame
//   faces    { from: [html, w, h], to: [html, w, h] }   natural sizes
//   hold     (on) => void   hides / shows the target while the flight is in the air
//   land     () => void     once it has landed (the target shows)
function play(from, to, opts) {
  const c = contractFor(from, to);
  const old = opts.key && motionFlights.get(opts.key);
  let src = typeof opts.source === 'function' ? opts.source() : opts.source;
  if (old) { src = old.rect || src; endFlight(old, false); }
  const tgt = () => (typeof opts.target === 'function' ? opts.target() : opts.target);
  // the target may not exist yet (the first card of an empty stash appears on
  // the next frame): the flight starts anyway and finds it as it travels
  if (!c || !src) { opts.land && opts.land(); return null; }
  const el = document.createElement('div');
  el.className = 'flight';
  const face = (cls, [html, w, h]) => `<div class="mf ${cls}" style="width:${w}px;height:${h}px">${html}</div>`;
  const toFace = opts.faces.to || opts.faces.from;
  el.innerHTML = face('mf-from', opts.faces.from) + (c.turn !== 'none' ? face('mf-to', toFace) : '');
  $('#flights').appendChild(el);
  const F = { key: opts.key, c, el, src, tgt, faces: { from: opts.faces.from, to: toFace }, t0: now(), hold: opts.hold, land: opts.land, rect: src, from, to };
  F.hold && F.hold(true);
  if (opts.key) motionFlights.set(opts.key, F);
  stepFlight(F, 0);
  return F;
}
function endFlight(F, landed) {
  F.el.remove();
  if (F.key && motionFlights.get(F.key) === F) motionFlights.delete(F.key);
  F.hold && F.hold(false);
  if (landed && F.land) F.land();
}
function stepFlight(F, p) {
  const to = F.tgt() || F.lastTo || F.src;
  F.lastTo = to;
  const f = flightAt(F.c, p, F.src, to);
  F.rect = { x: f.x, y: f.y, w: f.w, h: f.h, rot: f.rot };
  const axis = F.c.turn === 'flipY' ? 'rotateY' : 'rotateX';
  F.el.style.width = f.w + 'px'; F.el.style.height = f.h + 'px';
  F.el.style.transform = `translate(${f.x}px,${f.y}px) rotate(${f.rot}deg) ${F.c.turn !== 'none' ? `${axis}(${f.turn}deg)` : ''}`;
  const [a, b] = [F.el.children[0], F.el.children[1]];
  const fit = (node, [, w, h]) => { node.style.transform = `scale(${f.w / w},${f.h / h})`; };
  fit(a, F.faces.from);
  if (b) { fit(b, F.faces.to); a.style.display = f.face === 'from' ? 'block' : 'none'; b.style.display = f.face === 'to' ? 'block' : 'none'; }
}
function motionFrame() {
  const t = now();
  for (const F of [...motionFlights.values(), ...motionLoose]) {
    const p = clamp((t - F.t0) / F.c.dur, 0, 1);
    stepFlight(F, p);
    if (p >= 1) endFlight(F, true);
  }
  motionLoose = motionLoose.filter(F => F.el.isConnected);
}
// flights without a key (a card thrown on a workspace dot) are kept here
let motionLoose = [];
function playLoose(from, to, opts) {
  const F = play(from, to, { ...opts, key: null });
  if (F) motionLoose.push(F);
  return F;
}

/* ---------- faces ---------- */
function windowFace(w, r) { return [`<div class="mf-win">${windowContent(w)}</div>`, Math.max(1, r.w), Math.max(1, r.h)]; }
function cardFace(item, dims) { return [cardHTML({ ...item, key: 'fly:' + item.key }, dims), dims[0], dims[1]]; }
// the back of a card opening into a window: the active border, the app's mark
function tileFace(app, r) {
  const a = APP[app];
  return [`<div class="mf-tile" style="background:linear-gradient(${P.gradAngle}deg, ${P.activeA}, ${P.activeB})"><div>${a ? ico(a.icon, 40, a.color) : ico('joker', 40, '#f5b2e0')}</div></div>`, Math.max(1, r.w), Math.max(1, r.h)];
}
