// One output's view: it projects the scene (store), the windows (wm) and the
// output's own motion state. It owns no truth: roles and labels come from the
// entity kinds, the frame from the topology, the windows from the wm.
import { KINDS } from '../scene/kinds.js';
import { layoutWorkspace } from '../wm/wm.js';
import { holePoints, materialPath, holeOutline, sideFrame, toScreen, toSide, screenRotation } from '../topology/material.js';
import { sideProfile, cardsContributor, regularityErrors, marginErrors } from '../topology/profile.js';
import { isHorizontal } from '../topology/rail.js';
import { deckTargets, deckGeometry, cardAt } from './deck-layout.js';
import { approach } from './ease.js';
import { appColor, appName, appIcon, MODULE_ICONS } from './seed.js';

export const SHAPE = { margin: 6, fillet: 24, round: 8, holeRadius: 18 };
const NS = 'http://www.w3.org/2000/svg';
const el = (tag, cls, attrs = {}) => { const e = document.createElement(tag); if (cls) e.className = cls; for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v); return e; };

export function createView(store, wm, outputId, host) {
  const v = { id: outputId, hover: null, states: new Map(), topoAt: -1, profileMs: [], last: null };
  const root = el('div', 'out', { 'data-out': outputId, role: 'region' });
  const wins = el('div', 'wins');
  const svg = document.createElementNS(NS, 'svg'); svg.setAttribute('class', 'material');
  const mat = document.createElementNS(NS, 'path'); mat.setAttribute('fill-rule', 'evenodd'); mat.setAttribute('class', 'mat');
  const edge = document.createElementNS(NS, 'path'); edge.setAttribute('class', 'edge');
  svg.append(mat, edge);
  const bar = el('div', 'bar'), deck = el('div', 'deck');
  root.append(wins, svg, bar, deck);
  host.append(root);
  v.root = root;

  const entitiesOf = (kind, within) => Object.values(store.scene.entities)
    .filter(e => e.output === outputId && e.kind === kind && (!within || e.within === within))
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
  // project an entity's role and name, from its kind (never decided here)
  const project = (node, e) => {
    const k = KINDS[e.kind];
    if (k.role) node.setAttribute('role', k.role); else node.removeAttribute('role');
    node.setAttribute('aria-label', e.label || e.title || e.id);
    node.dataset.entity = e.id; node.dataset.kind = e.kind;
  };
  const nodes = new Map();
  const nodeFor = (e, parent, tag = 'button') => {
    let n = nodes.get(e.id);
    if (!n) { n = el(tag, e.kind); n.type = 'button'; parent.append(n); nodes.set(e.id, n); }
    project(n, e);
    return n;
  };

  // ---- topology: recomputed only after a topology revision ----
  function topology() {
    if (v.topoAt === store.topologyRevision && v.topo) return v.topo;
    const out = store.scene.outputs[outputId], fr = store.frame(outputId), { w, h } = out.rect;
    const ins = fr.insets;
    const R = { x0: ins.left, y0: ins.top, x1: w - ins.right, y1: h - ins.bottom };
    const barE = entitiesOf('bar')[0], deckE = entitiesOf('deck')[0];
    root.style.width = w + 'px'; root.style.height = h + 'px';
    root.setAttribute('aria-label', out.desc);
    svg.setAttribute('viewBox', `0 0 ${w} ${h}`); svg.setAttribute('width', w); svg.setAttribute('height', h);
    // the Bar: its rail rectangle and its modules along it
    const rail = out.rail, t = out.metrics.thickness, horiz = isHorizontal(rail);
    const railR = { left: [0, 0, t, h], right: [w - t, 0, t, h], top: [0, 0, w, t], bottom: [0, h - t, w, t] }[rail];
    if (barE) {
      project(bar, barE);
      Object.assign(bar.style, { left: railR[0] + 'px', top: railR[1] + 'px', width: railR[2] + 'px', height: railR[3] + 'px', flexDirection: horiz ? 'row' : 'column' });
      for (const m of entitiesOf('module', barE.id)) {
        const n = nodeFor(m, bar);
        n.dataset.module = m.module;
        if (!n.firstChild && MODULE_ICONS[m.module]) n.innerHTML = MODULE_ICONS[m.module]();
      }
    }
    // the cards (their order) and the Deck's side frame
    const cards = deckE ? entitiesOf('card', deckE.id) : [];
    for (const c of cards) {
      const n = nodeFor(c, deck);
      if (!n.firstChild) { n.innerHTML = `<span class="pip" aria-hidden="true">${appIcon(c.app)}</span><span class="nm" aria-hidden="true"></span>`; }
      n.style.setProperty('--app', appColor(c.app));
      const nm = n.querySelector('.nm');
      nm.textContent = appName(c.app);
      // the name's own width, measured once per topology: shown only where the
      // card is wide enough to hold it whole (never an ellipsis)
      nm.style.display = '';
      n.dataset.nameW = Math.ceil(nm.scrollWidth) + 8;
    }
    for (const [id, n] of nodes) if (!store.scene.entities[id] || store.scene.entities[id].output !== outputId) { n.remove(); nodes.delete(id); }
    if (deckE) project(deck, deckE);
    const F = sideFrame(R, deckE?.edge || 'bottom');
    v.topo = { out, fr, R, F, cards, w, h, side: deckE?.edge || 'bottom' };
    v.topoAt = store.topologyRevision;
    return v.topo;
  }

  // ---- every frame: motion (the hover wave) and the shape that follows it ----
  function frame(dt, reduced) {
    const T = topology();
    const ids = T.cards.map(c => c.id);
    const targets = deckTargets(ids.length, T.F.len, v.hover);
    const states = ids.map((id, i) => {
      const cur = v.states.get(id) || { ...targets[i] };
      const nxt = { s: approach(cur.s, targets[i].s, dt, 70, reduced), rot: approach(cur.rot, targets[i].rot, dt, 90, reduced), lift: approach(cur.lift, targets[i].lift, dt, 70, reduced) };
      v.states.set(id, nxt);
      return nxt;
    });
    const geo = deckGeometry(states, T.F.len);
    const t0 = performance.now();
    const prof = sideProfile([cardsContributor(geo, SHAPE.margin)], { fillet: SHAPE.fillet, round: SHAPE.round, len: T.F.len });
    const pts = holePoints(T.R, SHAPE.holeRadius, prof ? { [T.side]: prof } : {});
    v.profileMs.push(performance.now() - t0); if (v.profileMs.length > 120) v.profileMs.shift();
    mat.setAttribute('d', materialPath(T.w, T.h, pts));
    edge.setAttribute('d', holeOutline(pts));
    geo.forEach((c, i) => {
      const n = nodes.get(ids[i]);
      const [x, y] = toScreen(T.F, c.u, c.v), rot = screenRotation(T.F, c.th);
      n.style.width = 2 * c.a + 'px'; n.style.height = 2 * c.b + 'px';
      n.style.transform = `translate(${x - c.a}px, ${y - c.b}px) rotate(${rot}deg)`;
      n.style.borderRadius = c.r + 'px';
      n.querySelector('.nm').style.display = 2 * c.a >= +n.dataset.nameW ? '' : 'none';
    });
    v.last = { geo, prof };
    // windows of the output's active workspace, in its work area (the Deck covers them)
    const out = T.out, area = T.fr.workArea, ws = out.ws.active;
    const rects = layoutWorkspace(wm, ws, { x: area.x - out.rect.x, y: area.y - out.rect.y, w: area.w, h: area.h });
    const seen = new Set();
    for (const [id, r] of Object.entries(rects)) {
      if (!r) continue;
      seen.add(id);
      let n = wins.querySelector(`[data-win="${id}"]`);
      if (!n) { n = el('div', 'win', { 'data-win': id }); n.innerHTML = '<div class="tb"><span class="dot"></span><span class="tt"></span></div>'; wins.append(n); }
      const w = wm.windows[id];
      n.querySelector('.tt').textContent = !w.title || w.title === w.app ? appName(w.app) : w.title;
      n.style.setProperty('--app', appColor(w.app));
      n.classList.toggle('active', wm.focus === id);
      Object.assign(n.style, { left: r.x + 'px', top: r.y + 'px', width: r.w + 'px', height: r.h + 'px' });
    }
    for (const n of [...wins.children]) if (!seen.has(n.dataset.win)) n.remove();
  }

  // pointer → the side's frame → the hover wave (local state: a motion)
  root.addEventListener('pointermove', ev => {
    const T = v.topo; if (!T) return;
    const r = root.getBoundingClientRect(), k = r.width / T.w;
    const x = (ev.clientX - r.left) / k, y = (ev.clientY - r.top) / k;
    const [u, vv] = toSide(T.F, x, y);
    // over a card, or in the band just above the row (wider once hovering, so
    // the wave does not flicker at its top edge)
    const band = v.hover == null ? 100 : 150;
    v.hover = v.last && (cardAt(v.last.geo, u, vv) >= 0 || (vv >= -20 && vv < band)) ? u : null;
  });
  root.addEventListener('pointerleave', () => { v.hover = null; });

  // live checks on what is on screen now
  function checks() {
    topology();
    const rows = [];
    if (v.last?.prof) {
      rows.push({ name: `${outputId}: contour régulier`, errors: regularityErrors(v.last.prof.v, { fillet: SHAPE.fillet, round: SHAPE.round }) });
      rows.push({ name: `${outputId}: marge au-dessus des cartes`, errors: marginErrors(v.last.prof.v, v.last.geo, SHAPE.margin) });
    }
    const small = [];
    for (const [id, n] of nodes) {
      const need = KINDS[store.scene.entities[id]?.kind]?.minTarget || 0;
      if (need && (n.offsetWidth < need || n.offsetHeight < need)) small.push(`${id}: ${n.offsetWidth}×${n.offsetHeight} < ${need}`);
    }
    rows.push({ name: `${outputId}: cibles à leur taille minimale`, errors: small });
    return rows;
  }
  return Object.assign(v, { frame, topology, checks });
}
