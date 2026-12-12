// The flight runtime of one output: it plays the contracts of motion/motion.js.
// One object, one flight (by key); a new flight for the same key takes over
// from the old one's pose and face. The faces are drawn at their natural size
// and scaled, so content never reflows mid-air. Nothing here decides a path or
// a duration: the contract does.
import { resolveContract, reducedContract, createFlight, stepFlight, takeover } from '../motion/motion.js';

// tune(): the operator's tempo over every flight (scale) and whether a card
// turns over into a window (flip: false lands it face up, unturned)
export function createFlights(layer, reg, { overrides = () => ({}), reduced = () => false, tune = () => ({}) } = {}) {
  const live = new Map();
  const contractFor = (from, to) => {
    let c = resolveContract(reg, from, to, overrides());
    if (!c) return c;
    const { scale = 1, flip = true } = tune();
    if (scale !== 1) c = { ...c, dur: Math.max(60, c.dur * scale) };
    if (!flip && to === 'desktop.window' && from !== 'held.window' && c.turn !== 'none') c = { ...c, turn: 'none' };
    return reduced() ? reducedContract(c) : c;
  };
  function end(F, landed) {
    F.el.remove();
    if (live.get(F.key) === F) live.delete(F.key);
    F.hide?.(false);
    if (landed) F.land?.();
  }
  // play(key, from, to, { source, target, faces: [[html, w, h], [html, w, h]], landFace, hide(on), land(), entity, output })
  function play(key, from, to, o) {
    const c = contractFor(from, to);
    const old = live.get(key);
    if (!c) { if (old) end(old, false); o.land?.(); return null; }
    const now = performance.now();
    let flight;
    if (old) { flight = takeover(old.flight, c, { to: o.target, t: now, landFace: o.landFace }); end(old, false); }
    else flight = createFlight(c, { from: o.source, to: o.target, entity: o.entity, output: o.output, t0: now, phi1: c.turn === 'none' ? 0 : 180 });
    const el = document.createElement('div');
    el.className = 'flight';
    el.setAttribute('aria-hidden', 'true');
    const [fa, fb] = old ? old.faces : o.faces;
    el.innerHTML = `<div class="mf">${fa[0]}</div><div class="mf">${(fb || fa)[0]}</div>`;
    layer.append(el);
    const F = { key, flight, el, faces: [fa, fb || fa], hide: o.hide, land: o.land, axis: c.turn === 'flipY' ? 'rotateY' : 'rotateX' };
    F.hide?.(true);
    live.set(key, F);
    draw(F, now);
    return F;
  }
  function draw(F, now) {
    const s = stepFlight(F.flight, now);
    F.el.style.width = s.w + 'px'; F.el.style.height = s.h + 'px';
    F.el.style.transform = `translate(${s.x}px, ${s.y}px) rotate(${s.rot}deg) ${F.axis}(${s.turn}deg)`;
    const [a, b] = F.el.children;
    for (const [node, [, w, h], on] of [[a, F.faces[0], s.face === 0], [b, F.faces[1], s.face === 1]]) {
      node.style.width = w + 'px'; node.style.height = h + 'px';
      node.style.transform = `scale(${s.w / w}, ${s.h / h})`;
      node.style.display = on ? 'block' : 'none';
    }
    return s;
  }
  function frame(now) {
    for (const F of [...live.values()]) if (draw(F, now).done) end(F, true);
  }
  // (contract: the one a flight between two places would play now)
  return { play, frame, live, contract: contractFor };
}
