// One output's view: it projects the scene (store), the windows (wm) and the
// output's own motion state. It owns no truth: roles and labels come from the
// entity kinds, the frame from the topology, the windows from the wm.
import { KINDS } from '../scene/kinds.js';
import { layoutWorkspace } from '../wm/wm.js';
import { holePoints, materialPath, holeOutline, sideFrame, toScreen, toSide, screenRotation } from '../topology/material.js';
import { shared, CORNERS } from '../topology/field.js';
import { createMatterGL, parseColor } from './matter-gl.js';
import { MATERIAL_PARAMS, matterColor } from './material-law.js';
import { sideProfile, cardsContributor, blockContributor, regularityErrors, marginErrors, containErrors } from '../topology/profile.js';
import { negotiate } from '../topology/negotiate.js';
import { accessibleName, accessibleDescription } from '../a11y/a11y.js';
import { icon } from '../icons.js';
import { isHorizontal, toRail } from '../topology/rail.js';
import { envelopeHTML, railContributors, toastHTML, ENVELOPE_PAD, ENVELOPE_TABS } from './bar.js';
import { deckTargets, deckGeometry, cardAt, groupGaps, deckOptions, tokenSize, TOKEN_MIN, DECK } from './deck-layout.js';
import { FANNED_FORMS } from '../scene/stash.js';
import { createExtrusion, retarget, jump, stepExtrusion, setConfig, contentClip, current } from './extrude.js';
const SPINE = 9;
import { approach } from './ease.js';
import { springConfig } from '../motion/spring.js';
import { AnalyticSpring } from '../vendor/in-gnu6/spring-analytic.js';
import { bumpTargets, bumpContributor, budSpots, dropStages, BUD, BUD_PARTS, OSD_DEPTH } from './barmatter.js';
import { place, typewriterStep, breath, stagger, SPANS, BUBBLE, BUBBLE_GAP, elapsed, isLive } from './dictation.js';
import { appColor, appName, appIcon, macroIcon, MODULE_ICONS, MODULE_FACES, CATEGORIES, APP_META, catalogApps } from './seed.js';
import { stackContent, MODES, JOKERS } from '../appstack/search.js';
// the AppStack's columns (the shell's: at most six)
const STACK_COLS = 6;
import { createFlights } from './flights.js';
import { windowFace } from './wincontent.js';
import { resolveContract, retileDuration, retileRect } from '../motion/motion.js';
import { moduleEntity } from '../tx/tx.js';
import { drawnRect } from '../motion/motion.js';
import { stashList } from '../wm/wm.js';
import { settingsHTML, pageHTML, pageVoice, PAGES, filterTable, fillLab } from './settings.js';
import { getLang, tr } from './i18n.js';
import { guidesSVG, heatSVG, graphSVG } from '../lab/overlays.js';

export const SHAPE = { margin: 6, fillet: 24, round: 8, holeRadius: 18, sheetPad: 10, panelPad: 14, panelGap: 16 };
// A card's sheet: its actions (the labels are the menu items' names).
export const SHEET_ITEMS = [['open', 'Ouvrir', () => icon('app-window')], ['new', 'Nouvelle fenêtre', () => icon('plus')], ['pin', 'Épingler au Deck', () => icon('pin')], ['stash', 'Ranger dans la cache', () => icon('archive')]];
const NS = 'http://www.w3.org/2000/svg';
// a name the operator typed (a macro's), into markup
const esc = t => String(t).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const el = (tag, cls, attrs = {}) => { const e = document.createElement(tag); if (cls) e.className = cls; for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v); return e; };

export function createView(store, wm, outputId, host, { motion, overrides, reduced, prefs = {}, emit = () => {}, windowDrag = () => null, controls = () => null, notices = () => null, dictation = () => null, focusBy = () => 'ptr', busy = () => false, moduleCarried = () => false, stackFreq = () => ({}), drawings = () => null } = {}) {
  const v = { id: outputId, hover: null, states: new Map(), topoAt: -1, langAt: null, profileMs: [], last: null, hidden: new Set(), rects: {}, drawn: {}, retile: null, barShow: 0, pointer: null, leaveAt: null, overModule: null, overSince: 0 };
  const root = el('div', 'out', { 'data-out': outputId, role: 'region' });
  const wins = el('div', 'wins');
  const svg = document.createElementNS(NS, 'svg'); svg.setAttribute('class', 'material');
  const mat = document.createElementNS(NS, 'path'); mat.setAttribute('fill-rule', 'evenodd'); mat.setAttribute('class', 'mat');
  const edge = document.createElementNS(NS, 'path'); edge.setAttribute('class', 'edge');
  svg.append(mat, edge);
  const bar = el('div', 'bar'), deck = el('div', 'deck'), surfaces = el('div', 'surfaces'), flightLayer = el('div', 'flights');
  // the matter: the wallpaper blurred and tinted, cut by the same path as the
  // outline (as v2; no backdrop-filter, whose clip a scaled output loses)
  const matter = el('div', 'matter');
  matter.innerHTML = '<div class="wp"></div><div class="tint"></div>';
  // the lab's drawings (9a): over everything, never a target, hidden from the tree
  const labdraw = document.createElementNS(NS, 'svg'); labdraw.setAttribute('class', 'labdraw'); labdraw.setAttribute('aria-hidden', 'true');
  // the matter in WebGL (10 · M3): its tint and its edge, painted from the
  // hole's field; the SVG path stays the clip and the fallback
  const glCanvas = el('canvas', 'mattergl', { 'aria-hidden': 'true' });
  // (its colours: the tokens, read through a probe that never shows)
  const glProbe = el('i', 'matprobe', { 'aria-hidden': 'true' });
  // (M5: the wallpaper's colours and the ink, each through a probe of its own)
  const WP_PROBES = ['wp-1', 'wp-2', 'wp-3', 'wp-4', 'wp-5', 'wp-6', 'wp-dot', 'ink'];
  for (const t of WP_PROBES) { const b = el('b'); b.style.backgroundColor = `var(--${t})`; glProbe.append(b); }
  root.append(wins, matter, glCanvas, svg, bar, deck, surfaces, flightLayer, labdraw, glProbe);
  let matterGL;   // undefined until first asked; null without WebGL 2
  const glOf = () => { if (matterGL === undefined) { matterGL = createMatterGL(glCanvas); v.matterGL = matterGL; } return matterGL; };
  let glColors = null, glColorsKey = null;
  const materialParams = () => Object.fromEntries(MATERIAL_PARAMS.map(p => [p.key, prefs[p.key] ?? p.def]));
  const colorsOf = () => {
    const key = (document.documentElement.getAttribute('style') || '') + document.documentElement.dataset.theme;
    if (key !== glColorsKey) {
      const cs = getComputedStyle(glProbe), c = [...glProbe.children].map(b => parseColor(getComputedStyle(b).backgroundColor));
      glColors = { tint: parseColor(cs.backgroundColor), edge: parseColor(cs.color), wp: c.slice(0, 6), dot: c[6], ink: c[7] };
      glColorsKey = key;
    }
    return glColors;
  };
  // the lock (LOCK-01): one surface per output, above everything it covers;
  // main.js paints it, the style changing only what it paints
  const lock = el('div', 'lock');
  lock.hidden = true;
  lock.setAttribute('role', 'dialog');
  lock.setAttribute('aria-modal', 'true');
  root.append(lock);
  v.lock = lock;
  v.flights = createFlights(flightLayer, motion, { overrides, reduced, tune: () => ({ scale: (prefs.flightMs ?? 320) / 320, flip: prefs.flip !== false }) });
  host.append(root);
  v.root = root;

  const entitiesOf = (kind, within) => Object.values(store.scene.entities)
    .filter(e => e.output === outputId && e.kind === kind && (!within || e.within === within))
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));
  // project an entity's role and name, from its kind (never decided here)
  const project = (node, e) => {
    const k = KINDS[e.kind];
    if (k.role) node.setAttribute('role', k.role); else node.removeAttribute('role');
    node.setAttribute('aria-label', accessibleName(e));
    const desc = accessibleDescription(e);
    if (desc) node.setAttribute('aria-description', desc); else node.removeAttribute('aria-description');
    node.dataset.entity = e.id; node.dataset.kind = e.kind;
  };
  // the Notifications module: the bell (crossed out under « Ne pas déranger ») and the count
  const notifsFace = (n, m) => {
    const st = m.state || {}, sig = `${st.count || 0}|${!!st.dnd}`;
    if (n.dataset.sig === sig) return;
    n.dataset.sig = sig;
    n.innerHTML = (st.dnd ? icon('bell-off') : icon('bell')) + (st.count ? `<b class="badge" aria-hidden="true">${st.count > 99 ? '99+' : st.count}</b>` : '');
  };
  const nodes = new Map();
  const nodeFor = (e, parent, tag = 'button') => {
    let n = nodes.get(e.id);
    if (!n) { n = el(tag, e.kind === 'deckmodule' ? 'card deckmodule' : e.kind === 'modmenu' ? 'card deckmodule modmenu' : e.kind === 'trayitem' ? 'module trayitem' : e.kind); n.type = 'button'; parent.append(n); nodes.set(e.id, n); }
    project(n, e);
    return n;
  };

  // ---- topology: recomputed only after a topology revision ----
  // the Session cube (Q-35, the v2's logoAnim): open while the session's
  // panel is, its lid lifts or it turns a sixth of a turn (the hexagon lands
  // on itself); « Aucune » keeps it still. Instant under reduced motion.
  function cubeFrame(T, dt, reduced) {
    const env = T.envelopes[0], open = env?.tab === 'session' ? 1 : 0;
    v.cube = prefs.logoAnim === 'none' ? 0 : approach(v.cube ?? 0, open, dt, 60, reduced);
    if (Math.abs(v.cube - open) < 1e-3) v.cube = prefs.logoAnim === 'none' ? 0 : open;
    const k = v.cube, sig = `${prefs.logoAnim}|${k.toFixed(3)}`;
    if (v.cubeSig === sig) return;
    v.cubeSig = sig;
    for (const n of nodes.values()) {
      const cube = n.querySelector?.('.gx [data-cube]');
      if (!cube) continue;
      const lid = cube.querySelector('[data-lid]');
      if (prefs.logoAnim === 'spin') { cube.setAttribute('transform', `rotate(${(k * 60).toFixed(2)} 12 12)`); lid.removeAttribute('transform'); }
      else { cube.removeAttribute('transform'); lid.setAttribute('transform', `translate(${(-1.2 * k).toFixed(2)} ${(-3.4 * k).toFixed(2)}) rotate(${(-14 * k).toFixed(2)} 3.5 7.2)`); }
    }
  }
  // a fanned pile's windows: each a small card (a spine at rest, for spines)
  function fanPaint(n, apps, O, vert) {
    let fan = n.querySelector(':scope > .fan');
    n.classList.toggle('fanned', apps.length > 0);
    if (!apps.length) { fan?.remove(); return; }
    if (!fan) { fan = el('span', 'fan', { 'aria-hidden': 'true' }); n.prepend(fan); }
    const sig = apps.join();
    if (fan.dataset.sig !== sig) { fan.dataset.sig = sig; fan.innerHTML = apps.map(a => `<i class="fc" style="--app:${appColor(a)}"><span class="pip">${appIcon(a)}</span></i>`).join(''); }
    const s = v.stashSpread ?? 0, f = fanSpan(apps.length, O.ta, O.gap, s), along = vert ? n.offsetHeight : n.offsetWidth, start = (along - f.total) / 2;
    fan.dataset.spines = String(prefs.stashForm === 'spines' && s < 0.5);
    [...fan.children].forEach((c, k) => {
      const at = start + k * f.step;
      if (vert) Object.assign(c.style, { top: at + 'px', height: f.w + 'px', left: '', width: '' }); else Object.assign(c.style, { left: at + 'px', width: f.w + 'px', top: '', height: '' });
      c.style.setProperty('--face', prefs.stashForm === 'spines' ? Math.round(s * 100) + '%' : '100%');
    });
  }
  // the fan's step and each card's length: half of each shows (the v2's
  // sliver, sleeve and row), or a spine 9 px wide and 3 apart; open, the cards
  // stand side by side
  function fanSpan(n, w, gap, s) {
    const spines = prefs.stashForm === 'spines';
    const cw = spines ? SPINE + (w - SPINE) * s : w, step = spines ? SPINE + 3 + (w + gap - SPINE - 3) * s : w * 0.45 + (w * 0.55 + gap) * s;
    return { w: cw, step, total: cw + (n - 1) * step };
  }
  function topology() {
    // a language change re-renders the surfaces from scratch (their text and
    // their measured size change with it)
    if (v.langAt !== getLang()) {
      v.langAt = getLang();
      v.topoAt = -1;   // the names and the surfaces are rebuilt, not cached
      for (const [id, n] of nodes) {
        const k = store.scene.entities[id]?.kind;
        if (k === 'sheet' || k === 'envelope' || k === 'panel' || k === 'appstack' || k === 'toast') { n.remove(); nodes.delete(id); }
      }
    }
    if (v.topoAt === store.topologyRevision && v.topo) return v.topo;
    const out = store.scene.outputs[outputId], fr = store.frame(outputId), { w, h } = out.rect;
    // the hole is the frame less the reservations, but not the Deck's own:
    // a Deck that reserves its band stands where it stands, only the windows'
    // work area gives it room (v2:src/ui/01-windows.js:6)
    const ins = { ...fr.insets };
    for (const r of fr.reservations) if (r.id === `deck.${outputId}`) ins[r.edge] -= r.thickness;
    const R = { x0: ins.left, y0: ins.top, x1: w - ins.right, y1: h - ins.bottom };
    const barE = entitiesOf('bar')[0], deckE = entitiesOf('deck')[0];
    root.style.width = w + 'px'; root.style.height = h + 'px';
    root.setAttribute('aria-label', tr(out.desc));
    svg.setAttribute('viewBox', `0 0 ${w} ${h}`); svg.setAttribute('width', w); svg.setAttribute('height', h);
    // the Bar: its rail rectangle and its modules along it
    const rail = out.rail, t = out.metrics.thickness, horiz = isHorizontal(rail);
    const railR = { left: [0, 0, t, h], right: [w - t, 0, t, h], top: [0, 0, w, t], bottom: [0, h - t, w, t] }[rail];
    if (barE) {
      project(bar, barE);
      Object.assign(bar.style, { left: railR[0] + 'px', top: railR[1] + 'px', width: railR[2] + 'px', height: railR[3] + 'px', flexDirection: horiz ? 'row' : 'column' });
      [...entitiesOf('module', barE.id), ...entitiesOf('trayitem', barE.id)].sort((a, b) => a.order - b.order).forEach((m, k) => {
        const n = nodeFor(m, bar);
        n.style.order = k;
        // a running app's icon (the v2's tray): its menu opens on a click
        if (m.kind === 'trayitem') { if (!n.firstChild) n.innerHTML = appIcon(m.app); n.style.setProperty('--app', appColor(m.app)); return; }
        n.dataset.module = m.module;
        // the Bar's order is the scene's (a module moved, 8j): a flex order,
        // so no node moves in the DOM and the focus stays where it is
        n.style.order = k;
        if (m.module === 'notifs') notifsFace(n, m);
        else if (!n.firstChild && MODULE_ICONS[m.module]) n.innerHTML = MODULE_ICONS[m.module]();
      });
    }
    // the cards (their order) and the Deck's side frame
    // (a module the menu token stands for leaves the row, Q-33)
    const cards = deckE ? [...entitiesOf('card', deckE.id), ...entitiesOf('modmenu', deckE.id), ...entitiesOf('deckmodule', deckE.id).filter(m => !m.inMenu), ...entitiesOf('stash', deckE.id)].sort((a, b) => (a.order ?? 0) - (b.order ?? 0)) : [];
    for (const c of cards.filter(x => x.kind === 'stash')) {
      const n = nodeFor(c, deck);
      if (!n.firstChild) n.innerHTML = `<span class="pip" aria-hidden="true"></span><span class="count" aria-hidden="true"></span>`;
    }
    for (const c of cards.filter(x => x.kind === 'card' || x.kind === 'deckmodule' || x.kind === 'modmenu')) {
      const n = nodeFor(c, deck);
      // a Bar module moved into the Deck has no app: its face is the module's
      // a joker's face is its macro's icon (8o)
      const face = c.kind === 'modmenu' ? icon('category') : !c.app && MODULE_FACES[c.module] ? MODULE_FACES[c.module]() : c.macro ? macroIcon(controls()?.reg.actions[c.macro]?.icon) : appIcon(c.app);
      // an app's card carries the v2's corners: its initial and its suit (8v, V3)
      const cat = c.kind === 'card' && !c.macro && CATEGORIES.find(x => x[0] === APP_META[c.app]?.cat);
      if (!n.firstChild) { n.innerHTML = `<span class="pip" aria-hidden="true">${face}</span><span class="nm" aria-hidden="true"></span>${c.kind === 'card' ? `<span class="mode" aria-hidden="true">${icon('plus')}</span>` : ''}${cat ? '<span class="idx tl" aria-hidden="true"></span><span class="idx br" aria-hidden="true"></span>' : ''}`; }
      if (cat) for (const ix of n.querySelectorAll('.idx')) { ix.innerHTML = `${appName(c.app).normalize('NFD')[0].toUpperCase()}<i>${cat[2]}</i>`; ix.classList.toggle('red', cat[2] === '♦' || cat[2] === '♥'); }
      n.style.setProperty('--app', appColor(c.app));
      const nm = n.querySelector('.nm');
      // a joker's name is its macro's (8u: its key is not a name)
      nm.textContent = c.macro ? tr(c.label) : c.app ? appName(c.app) : tr(c.label);
      // the name's own width, measured once per topology: shown only where the
      // card is wide enough to hold it whole (never an ellipsis)
      nm.style.display = '';
      // (the corners keep their place: the name fits between them, 8v)
      // a tarot card's name runs across its foot (one corner only): it shrinks to fit;
      // on a card, a name shown takes the foot and its lower corner steps aside (8v)
      n.dataset.nameW = Math.ceil(nm.scrollWidth) + (prefs.cardForm === 'tarot' ? 6 : 8);
    }
    // the sheets: a menu of items, measured once when it opens (its size is a
    // topology input: the shape grows around it)
    const sheets = Object.values(store.scene.entities).filter(e => e.output === outputId && e.kind === 'sheet');
    for (const sh of sheets) {
      let n = nodes.get(sh.id);
      if (!n) {
        n = el('div', 'sheet'); surfaces.append(n); nodes.set(sh.id, n);
        // a mode is a radio item: it keeps the sheet open (8q, J1)
        n.innerHTML = tr(sheetItems(sh).map(([k, label, ic, checked]) => checked === undefined
          ? `<button type="button" class="mi" role="menuitem" tabindex="-1" data-entity="${sh.id}.${k}" data-action="${k}">${ic}<span>${label}</span></button>`
          : `<button type="button" class="mi radio" role="menuitemradio" aria-checked="${checked}" tabindex="-1" data-entity="${sh.id}.${k}" data-action="${k}">${ic}<span>${label}</span></button>`).join(''));
      }
      project(n, sh);
      n.setAttribute('aria-label', tr(`Actions de ${accessibleName(store.scene.entities[sh.attachedTo])}`));
    }
    // the Bar's envelope: the panel of the module it follows (no tabs, Q-04 B);
    // the module is its disclosure button
    const envelopes = Object.values(store.scene.entities).filter(e => e.output === outputId && e.kind === 'envelope');
    for (const env of envelopes) {
      let n = nodes.get(env.id);
      if (!n) { n = el('div', 'envelope'); surfaces.append(n); nodes.set(env.id, n); }
      project(n, env);
      n.setAttribute('aria-label', env.tab.startsWith('tray:') ? appName(env.tab.slice(5)) : tr(env.tab === 'osd' ? 'Volume' : ENVELOPE_TABS.find(t => t[0] === env.tab)?.[1] || ''));
      if (n.dataset.tab !== env.tab) {
        // a glide from one module to the next: the content in place leaves on
        // a strip while the next one comes in (Q-32, the shell's FOCUS-01B);
        // the old face is a copy, hidden and inert
        const was = n.dataset.tab, shown = was && n.style.visibility !== 'hidden' && n.offsetWidth, keep = shown && prefs.barPanels !== 'perModule' && prefs.envGlide;
        // a panel per module (10 · M2): the old face goes back into its own
        // module as a ghost while the new one comes out of the next
        if (shown && prefs.barPanels === 'perModule' && !reduced()) { v.envOldNode?.remove(); const g = n.cloneNode(true); ghostify(g); surfaces.append(g); v.envOldNode = g; }
        n.querySelector(':scope > .envold')?.remove();
        const old = keep ? el('div', 'envold') : null;
        if (old) { old.innerHTML = [...n.children].map(c => c.outerHTML).join(''); old.setAttribute('aria-hidden', 'true'); old.inert = true; Object.assign(old.style, { width: n.style.width, height: n.style.height }); }
        renderEnvelope(env, n);
        if (old) { n.append(old); v.strip = { old, from: was, to: env.tab, pending: true }; } else v.strip = null;
      }
    }
    for (const m of [...entitiesOf('module', barE?.id), ...entitiesOf('trayitem', barE?.id)]) {
      const mn = nodes.get(m.id), open = envelopes.some(e => e.tab === (m.kind === 'trayitem' ? `tray:${m.app}` : m.module));
      if (!mn) continue;
      mn.setAttribute('aria-expanded', String(open));
      if (open) mn.setAttribute('aria-controls', `env.${outputId}.panel`); else mn.removeAttribute('aria-controls');
    }
    // a toast out of the rail: a new notification's face, measured once; the
    // live region says it, the face is not read twice
    const toasts = Object.values(store.scene.entities).filter(e => e.output === outputId && e.kind === 'toast');
    for (const t of toasts) {
      let n = nodes.get(t.id);
      if (!n) { n = el('div', 'toast'); surfaces.append(n); nodes.set(t.id, n); }
      project(n, t);
      n.setAttribute('aria-hidden', 'true');
      const N = notices(), notice = N && N.list.find(x => x.id === t.notice);
      if (notice && n.dataset.nid !== String(notice.id) + getLang()) { n.dataset.nid = String(notice.id) + getLang(); n.innerHTML = tr(toastHTML(notice, t.id)); }
    }
    // a panel out of the Deck (DECK-PANEL-01): the Réglages, a dialog
    const panels = Object.values(store.scene.entities).filter(e => e.output === outputId && e.kind === 'panel');
    for (const p of panels) {
      let n = nodes.get(p.id);
      if (!n) { n = el('div', 'panel settings'); surfaces.append(n); nodes.set(p.id, n); renderPanel(p, n); }
      project(n, p);
      n.setAttribute('aria-labelledby', `${p.id}.name`); n.removeAttribute('aria-label');
      layoutPanel(p, n);
    }
    // the AppStack: every app of the catalogue, as cards (8n)
    const appstacks = Object.values(store.scene.entities).filter(e => e.output === outputId && e.kind === 'appstack');
    for (const a of appstacks) {
      let n = nodes.get(a.id);
      if (!n) { n = el('div', 'appstack'); surfaces.append(n); nodes.set(a.id, n); }
      project(n, a);
      n.setAttribute('aria-labelledby', `${a.id}.name`); n.removeAttribute('aria-label');
      renderAppStack(a, n);
    }
    for (const [id, n] of nodes) if (!store.scene.entities[id] || store.scene.entities[id].output !== outputId || store.scene.entities[id].inMenu) {
      // a surface that closes leaves its matter to go back into its module: its
      // face stays, inert and hidden from assistive technology, until then (10 · M2)
      if (n.classList.contains('envelope') && v.envX && !reduced()) { v.envNodeGhost?.remove(); v.envNodeGhost = ghostify(n); }
      else if (n.classList.contains('toast') && v.toastX && !reduced()) { v.toastNodeGhost?.remove(); v.toastNodeGhost = ghostify(n); }
      else if (v.ext.has(id)) ghostOf(id, n); else n.remove();
      nodes.delete(id);
    }
    if (deckE) project(deck, deckE);
    const F = sideFrame(R, deckE?.edge || 'bottom');
    v.topo = { out, fr, R, F, Frail: sideFrame(R, rail), rail, t, cards, sheets, envelopes, toasts, panels, appstacks, barE, w, h, side: deckE?.edge || 'bottom' };
    v.topoAt = store.topologyRevision;
    return v.topo;
  }

  // ---- every frame: motion (the hover wave) and the shape that follows it ----
  function frame(dt, reduced) {
    const T = topology();
    // names and descriptions follow paint transactions too (a state changed)
    if (v.paintAt !== store.revision) {
      v.paintAt = store.revision;
      for (const [id, n] of nodes) { const e = store.scene.entities[id]; if (e && (e.kind === 'module' || e.kind === 'card' || e.kind === 'stash' || e.kind === 'deckmodule')) project(n, e); if (e?.module === 'notifs') notifsFace(n, e); if (e?.kind === 'card') n.classList.toggle('launch', e.state?.mode === 'launch'); }
      // a card's mode, in its open sheet (a paint: the items keep their size)
      for (const sh of T.sheets) { const n = nodes.get(sh.id), host = store.scene.entities[sh.attachedTo]; if (n && host?.kind === 'card') for (const r of n.querySelectorAll('.mi.radio')) r.setAttribute('aria-checked', String((host.state?.mode || 'join') === r.dataset.action.slice(5))); }
      // a panel's page is paint: its size was measured over every page
      // (read from the scene now: the topology's copy predates the change)
      for (const { id } of T.panels) { const p = store.scene.entities[id], n = nodes.get(id); if (p && n && n.dataset.page !== p.page) renderPage(p, n); }
      // the AppStack's field, rail and grid follow its state (a paint, N12)
      for (const { id } of T.appstacks) { const a = store.scene.entities[id], n = nodes.get(id); if (a && n) renderAppStack(a, n); }
    }
    const ids = T.cards.map(c => c.id);
    // an open panel holds the hand at rest: the wave would move the panel's
    // whole block, and a page that moves under the pointer cannot be read
    // the row's options (8v): the cards' form and size, the wave, the fan
    // (the hand only); a change of form re-projects the cards (their names)
    const vertDeck = !isHorizontal(T.side), O = deckOptions(prefs, vertDeck), form = `${prefs.cardForm}|${prefs.cardFace}|${prefs.cardSize}`;
    if (deck.dataset.look !== form) { deck.dataset.look = form; deck.dataset.form = prefs.cardForm || 'playing'; deck.dataset.face = prefs.cardFace || 'ivory'; v.topoAt = -1; }
    // the modules' form (Q-33): round tokens (the menu's always), or cards
    const tokens = prefs.moduleForm !== 'cards', tok = tokenSize(prefs, O);
    O.sizes = T.cards.map(c => c.kind === 'modmenu' || (c.kind === 'deckmodule' && tokens) ? [tok, tok, true] : null);
    // a fanned cache (the v2's sleeve, spines, row): a pile as long as its
    // windows fanned, half of each showing (or a spine), apart once opened
    const fanned = FANNED_FORMS.includes(prefs.stashForm);
    if (fanned) {
      const sIdx = T.cards.map((c, i) => c.kind === 'stash' ? i : -1).filter(i => i >= 0), geo0 = v.last?.geo, ae = document.activeElement;
      const near = v.hover != null && geo0 && sIdx.some(i => geo0[i] && Math.abs(v.hover - geo0[i].u) <= geo0[i].a + 16);
      const kbIn = ae?.dataset?.kind === 'stash' && root.contains(ae), sheet = T.sheets.some(sh => store.scene.entities[sh.attachedTo]?.kind === 'stash');
      v.stashSpread = approach(v.stashSpread ?? 0, prefs.stashSpreadHover && (near || kbIn || sheet) ? 1 : 0, dt, 70 / (prefs.tempo || 1), reduced);
      for (const i of sIdx) { const n = store.scene.entities[T.cards[i].id]?.state?.apps?.length || 0; if (n) O.sizes[i] = [Math.max(TOKEN_MIN, fanSpan(n, O.ta, O.gap, v.stashSpread).total), O.na, false]; }
    }
    const gaps = groupGaps(T.cards.map(c => c.kind), prefs.deckGroups, SHAPE, O);
    // the tokens lie overlapped at rest and fan out when approached, used or
    // reached by the keyboard (the v2's modSpread, « Jetons serrés au repos »)
    if (prefs.moduleForm !== 'cards' && prefs.tokStack) {
      const mods = T.cards.map((c, i) => c.kind === 'deckmodule' ? i : -1).filter(i => i >= 0), geo0 = v.last?.geo;
      const near = v.hover != null && geo0 && mods.length && mods.every(i => geo0[i]) && v.hover >= geo0[mods[0]].u - geo0[mods[0]].a - 24 && v.hover <= geo0[mods.at(-1)].u + geo0[mods.at(-1)].a + 24;
      const ae = document.activeElement, kbOn = ae?.dataset?.kind === 'deckmodule' && root.contains(ae);
      const used = T.panels.length > 0 || T.appstacks.length > 0 || (T.envelopes[0]?.returnTo || '').startsWith(`card.${outputId}.module.`);
      v.modSpread = approach(v.modSpread ?? 0, near || kbOn || used || moduleCarried() ? 1 : 0, dt, 70 / (prefs.tempo || 1), reduced);
      for (let i = 0; i < gaps.length; i++) if (T.cards[i].kind === 'deckmodule' && T.cards[i + 1]?.kind === 'deckmodule') gaps[i] = -tok * 0.42 + (O.gap * 0.75 + tok * 0.42) * v.modSpread;
    }
    const targets = deckTargets(ids.length, T.F.len, T.panels.length ? null : v.hover, O, gaps, T.cards.map(c => c.kind === 'card'));
    v.targets = new Map(ids.map((id, i) => [id, targets[i]]));
    const states = ids.map((id, i) => {
      const cur = v.states.get(id) || { ...targets[i] };
      const k = 1 / (prefs.tempo || 1), nxt = { s: approach(cur.s, targets[i].s, dt, 70 * k, reduced), rot: approach(cur.rot, targets[i].rot, dt, 90 * k, reduced), lift: approach(cur.lift, targets[i].lift, dt, 70 * k, reduced) };
      v.states.set(id, nxt);
      return nxt;
    });
    const geo = deckGeometry(states, T.F.len, O, gaps);
    // hidden until the edge (the v2's « Masqué jusqu'au bord »): the cards
    // sink past the frame and the matter closes over them; they rise when
    // the pointer reaches the edge or something holds the Deck
    const hideOff = deckHideFrame(T, dt, reduced, O);
    cubeFrame(T, dt, reduced);
    if (hideOff > 0.01) for (const c of geo) c.v -= hideOff;
    const t0 = performance.now();
    // a sheet stands on the Deck above its card: its content box, then its block
    const blocks = [];
    for (const sh of T.sheets) {
      const i = ids.indexOf(sh.attachedTo), c = geo[i];
      if (!c || !sh.size) continue;
      const pad = SHAPE.sheetPad, [al, ac] = onSide(T, sh.size), w = al + 2 * pad;
      const a = Math.max(SHAPE.round, Math.min(T.F.len - SHAPE.round - w, c.u - w / 2)), b = a + w;
      const base = Math.max(...geo.map(g => g.v + g.b)) + SHAPE.margin;
      const box = { a: a + pad, b: b - pad, bottom: base + pad, top: base + pad + ac };
      blocks.push({ sh, a, b, top: box.top + pad, box, src: footOf(c, base) });
    }
    for (const p of T.panels) {
      if (!p.size) continue;
      const i = ids.indexOf(p.anchor), c = geo[i];
      const pad = SHAPE.panelPad, [al, ac] = onSide(T, p.size), w = al + 2 * pad, mid = c ? c.u : T.F.len / 2;
      const a = Math.max(SHAPE.round, Math.min(T.F.len - SHAPE.round - w, mid - w / 2)), b = a + w;
      const base = Math.max(...geo.map(g => g.v + g.b)) + SHAPE.margin;
      const box = { a: a + pad, b: b - pad, bottom: base + pad, top: base + pad + ac };
      blocks.push({ sh: p, a, b, top: box.top + pad, box, src: footOf(c, base, mid) });
    }
    for (const a of T.appstacks) {
      if (!a.size) continue;
      const pad = SHAPE.panelPad, [al, ac] = onSide(T, a.size), w = al + 2 * pad, mid = T.F.len / 2;
      const aa = Math.max(SHAPE.round, Math.min(T.F.len - SHAPE.round - w, mid - w / 2)), b = aa + w;
      const base = Math.max(...geo.map(g => g.v + g.b)) + SHAPE.margin;
      const box = { a: aa + pad, b: b - pad, bottom: base + pad, top: base + pad + ac };
      blocks.push({ sh: a, a: aa, b, top: box.top + pad, box, src: footOf(geo[ids.indexOf(a.returnTo)], base, mid) });
    }
    // the dictation's bubble (8x): on the card, a block of the Deck's own
    // matter out of the microphone's card (Q-21); elsewhere a surface of its own
    const dictBlock = bubbleFrame(T, ids, geo, dt, reduced);
    if (dictBlock) blocks.push(dictBlock);
    const tabBlock = cardTabFrame(T, ids, geo);
    if (tabBlock) blocks.push(tabBlock);
    // 10 · M2: every block grows out of its card or module and goes back into it
    const drawnBlocks = extrudeBlocks(blocks, dt, reduced);
    const tabDrawn = drawnBlocks.find(k => k.sh.kind === 'cardtab');
    const prof = sideProfile([cardsContributor(geo, SHAPE.margin), ...drawnBlocks.map(k => blockContributor({ a: k.a, b: k.b, top: k.top, rc: SHAPE.round + 2 }))], { fillet: SHAPE.fillet, round: SHAPE.round, len: T.F.len });
    // the Bar: revealed by a motion; its band and its envelope are the rail
    // side of the one shape
    const show = barFrame(T, dt, reduced);
    const env = T.envelopes[0];
    const d = T.fr.reservations.some(r => r.id === T.barE?.id) ? 0 : show * Math.max(0, T.t - (T.Frail.len ? T.fr.insets[T.rail] : 0));
    const horizR = isHorizontal(T.rail);
    const toast = T.toasts[0];
    const along = s => s && { along: horizR ? s.w : s.h, across: horizR ? s.h : s.w };
    const railArgs = { len: T.Frail.len, d, envelope: along(env?.size), toast: along(toast?.size), anchor: env ? moduleAnchor(T, env) : null,
      snap: prefs.cornerSnap, snapPx: prefs.cornerSnapPx, corner: SHAPE.holeRadius, shoulder: SHAPE.fillet };
    let rc = railContributors(railArgs);
    v.railArgs = railArgs;
    rc = railExtrude(T, env, toast, rc, d, dt, reduced);
    barMatterFrame(T, env, rc, d, dt, reduced);
    let railProf = rc.list.length ? sideProfile(rc.list, { fillet: SHAPE.fillet, round: SHAPE.round, len: T.Frail.len }) : null;
    if (railProf) { railProf.flushA = rc.flush.a; railProf.flushB = rc.flush.b; }
    const profiles = {};
    if (prof) profiles[T.side] = prof;
    if (railProf && T.rail !== T.side) profiles[T.rail] = railProf;
    const corner = CORNERS[prefs.holeCorner] || CORNERS.circle;
    const pts = holePoints(T.R, SHAPE.holeRadius, profiles, 1.5, corner);
    v.profileMs.push(performance.now() - t0); if (v.profileMs.length > 120) v.profileMs.shift();
    const path = materialPath(T.w, T.h, pts);
    mat.setAttribute('d', path);
    matter.style.clipPath = `path(evenodd, "${path}")`;
    edge.setAttribute('d', holeOutline(pts));
    v.hole = pts;
    // WebGL paints the same law; SVG when asked, or without WebGL 2
    const mode = prefs.matterRender !== 'svg' && glOf() ? 'webgl' : 'svg';
    if (root.dataset.matter !== mode) { root.dataset.matter = mode; v.glKey = null; }
    if (mode === 'webgl') {
      const c = colorsOf(), params = materialParams(), key = `${path}|${corner}|${glColorsKey}|${JSON.stringify(params)}`;
      if (key !== v.glKey) {
        v.glKey = key;
        const sides = Object.fromEntries(Object.entries(profiles).map(([k, P]) => [k, shared(P)]));
        // (M5: the frame and what it was painted with, for the parity check)
        v.glFrame = { w: T.w, h: T.h, R: T.R, r: SHAPE.holeRadius, p: corner, sides, colors: c, params };
        matterGL.draw({ w: T.w, h: T.h, R: T.R, r: SHAPE.holeRadius, p: corner, sides, tint: c.tint, edge: c.edge, ink: c.ink, dot: c.dot, wp: c.wp, params });
      }
    }
    geo.forEach((c, i) => {
      const n = nodes.get(ids[i]);
      const [x, y] = toScreen(T.F, c.u, c.v), rot = screenRotation(T.F, c.th);
      const [cw, ch] = vertDeck ? [2 * c.b, 2 * c.a] : [2 * c.a, 2 * c.b];
      n.style.width = cw + 'px'; n.style.height = ch + 'px';
      n.style.transform = `translate(${x - cw / 2}px, ${y - ch / 2}px) rotate(${rot}deg)`;
      n.style.borderRadius = c.r + 'px';
      n.classList.toggle('token', !!O.sizes[i]);
      const nm = n.querySelector('.nm');
      if (nm) {
        // (a token carries no name: its face, and its label for the reader)
        const room = O.sizes[i] ? 0 : cw / +n.dataset.nameW, tarot = prefs.cardForm === 'tarot';
        nm.style.display = room >= (tarot ? 0.7 : 1) ? '' : 'none';
        n.classList.toggle('named', room >= 1 && !tarot);
        nm.style.scale = tarot && room < 1 ? String(room) : '';
      }
    });
    // the stash pile: the top window's mark and the count, inside the card
    for (const c of T.cards.filter(x => x.kind === 'stash')) {
      const n = nodes.get(c.id), e = store.scene.entities[c.id], st = e.state || {};
      n.style.setProperty('--app', st.top ? appColor(st.top) : 'transparent');
      n.classList.toggle('empty', !st.count);
      const pip = n.querySelector('.pip');
      if (pip.dataset.top !== (st.top || '')) { pip.dataset.top = st.top || ''; pip.innerHTML = st.top ? appIcon(st.top) : icon('archive'); }
      n.querySelector('.count').textContent = st.count > 1 && prefs.stashBadge ? st.count : '';
      fanPaint(n, fanned ? st.apps || [] : [], O, vertDeck);
    }
    cardTabPaint(T, tabDrawn);
    for (const k of drawnBlocks) {
      if (k.sh.kind === 'dictation' || k.sh.kind === 'cardtab') continue;
      const n = k.ghost || nodes.get(k.sh.id);
      if (!n) continue;
      const [x0, y0] = toScreen(T.F, k.box.a, k.box.top), [x1, y1] = toScreen(T.F, k.box.b, k.box.bottom);
      Object.assign(n.style, { left: Math.min(x0, x1) + 'px', top: Math.min(y0, y1) + 'px', width: Math.abs(x1 - x0) + 'px', height: Math.abs(y1 - y0) + 'px' });
      clipToMatter(T.F, n, k, k.sh.kind === 'sheet' ? SHAPE.sheetPad : SHAPE.panelPad);
      if (k.sh.kind === 'sheet') Object.assign(n.style, { overflowY: k.sh.fit === 'scroll' ? 'auto' : 'hidden', columnCount: k.sh.columns || 1 });
      if (k.sh.kind === 'appstack') n.style.overflowY = k.sh.fit === 'scroll' ? 'auto' : 'hidden';
    }
    // the envelope and the toast stand at their place, clipped by the matter
    // that carries them out (10 · M2); a ghost at the place it had
    const placeAt = (n, box) => { const [x0, y0] = toScreen(T.Frail, box.a, box.top), [x1, y1] = toScreen(T.Frail, box.b, box.bottom); Object.assign(n.style, { left: Math.min(x0, x1) + 'px', top: Math.min(y0, y1) + 'px', width: Math.abs(x1 - x0) + 'px', height: Math.abs(y1 - y0) + 'px', visibility: '' }); };
    const envNode = env && nodes.get(env.id);
    if (envNode && rc.boxT) { placeAt(envNode, rc.boxT); clipToMatter(T.Frail, envNode, { box: rc.boxT, drawn: rc.envDrawn }, ENVELOPE_PAD); }
    else if (envNode) envNode.style.visibility = 'hidden';
    const toastNode = toast && nodes.get(toast.id);
    if (toastNode && rc.toastBox) { placeAt(toastNode, rc.toastBox); clipToMatter(T.Frail, toastNode, { box: rc.toastBox, drawn: rc.toastDrawnM }, ENVELOPE_PAD); }
    else if (toastNode) toastNode.style.visibility = 'hidden';
    for (const g of rc.ghostPaint) clipToMatter(T.Frail, g.node, { box: g.box, drawn: g.drawn }, ENVELOPE_PAD);
    v.bandD = d;
    bubblePaint(T, reduced);
    // (the bubble's block is measured once it is grown whole)
    v.last = { geo, prof, blocks: drawnBlocks.filter(k => !k.ghost && (k.sh.kind === 'dictation' ? k.grown : k.grown !== false)), railProf, railBox: rc.envGrown ? rc.box : null, railSpan: rc.span, toastBox: rc.toastGrown ? rc.toastBox : null, env };
    // windows of the output's active workspace, in its work area (the Deck covers them)
    const out = T.out, area = T.fr.workArea, ws = out.ws.active;
    const rects = layoutWorkspace(wm, ws, { x: area.x - out.rect.x, y: area.y - out.rect.y, w: area.w, h: area.h });
    // a window being carried follows the pointer in the output it is in; the
    // layout underneath already shows where it would land (live reflow)
    const wd = windowDrag();
    if (wd && wd.id && wd.out === outputId && rects[wd.id]) rects[wd.id] = { ...rects[wd.id], x: wd.x - wd.gx * wd.rw, y: wd.y - wd.gy * wd.rh, w: wd.rw, h: wd.rh };
    const seen = new Set(), now = performance.now(), R = v.retile;
    if (R && (reduced || now - R.t0 >= R.dur)) v.retile = null;
    for (const [id, r] of Object.entries(rects)) {
      if (!r) continue;
      seen.add(id);
      // v.rects is where the window is (the flights aim there); drawn is where
      // it is drawn, which slides there during a retile (8m)
      v.rects[id] = r;
      const d = v.retile && !(wd && wd.id === id) ? retileRect(v.retile.from[id], r, v.retile.c, v.retile.dur, now - v.retile.t0) : r;
      v.drawn[id] = d;
      let n = wins.querySelector(`[data-win="${id}"]`);
      const w = wm.windows[id];
      if (!n) { n = el('div', 'win', { 'data-win': id }); n.innerHTML = '<div class="tb"></div><div class="wb" aria-hidden="true"></div>'; wins.append(n); }
      // its face, in the lab's language
      const wb = n.lastElementChild;
      if (wb.dataset.face !== w.app + getLang()) { wb.dataset.face = w.app + getLang(); wb.innerHTML = tr(windowFace(w.app)); }
      // the title bar: the window's title, or its group's tabs (Hyprland's
      // groupbar); drawn again only when what it shows changes
      const g = w.group && wm.groups[w.group], title = x => !x.title || x.title === x.app ? appName(x.app) : x.title;
      const sig = g ? `g|${g.members.map(m => `${m}:${title(wm.windows[m])}`).join(',')}|${g.active}` : `t|${title(w)}`;
      const tb = n.firstElementChild;
      if (tb.dataset.sig !== sig) {
        tb.dataset.sig = sig;
        tb.innerHTML = g
          ? `<div class="gtabs" role="tablist" aria-label="${tr('Groupe de fenêtres')}">${g.members.map((m, i) => { const mw = wm.windows[m];
            return `<button type="button" class="gtab" role="tab" tabindex="-1" data-gtab="${m}" aria-selected="${i === g.active}" style="--app:${appColor(mw.app)}"><span class="dot"></span><span class="tt">${title(mw)}</span></button>`; }).join('')}</div>`
          : `<span class="dot"></span><span class="tt">${title(w)}</span>`;
      }
      n.classList.toggle('grouped', !!g);
      n.style.setProperty('--app', appColor(w.app));
      n.classList.toggle('active', wm.focus === id);
      // the inactive windows' veil (8y): a colour over the window, no fade
      n.style.setProperty('--dim', wm.cfg.dimInactive && wm.focus !== id ? String(wm.cfg.dimStrength) : '0');
      n.style.zIndex = wd && wd.id === id ? 40 : '';
      n.style.visibility = v.hidden.has(id) ? 'hidden' : '';
      Object.assign(n.style, { left: d.x + 'px', top: d.y + 'px', width: d.w + 'px', height: d.h + 'px' });
    }
    for (const n of [...wins.children]) if (!seen.has(n.dataset.win)) n.remove();
    for (const id of Object.keys(v.rects)) if (!seen.has(id)) { delete v.rects[id]; delete v.drawn[id]; }
    v.flights.frame(performance.now());
    drawFrame(T);
  }

  // The lab's drawings (9a, the v2's guides, heat and focus graph): the
  // frame, the work area and the cards as the view placed them; the one
  // profile; the keyboard model's arrows. Written only when they change.
  v.drawn9 = '';
  function drawFrame(T) {
    const d = drawings();
    let s = '';
    if (d && (d.guides || d.heat || d.graph)) {
      const area = T.fr.workArea, o = T.out.rect;
      if (d.guides) s += guidesSVG({ R: T.R, area: { x: area.x - o.x, y: area.y - o.y, w: area.w, h: area.h }, cards: v.last?.geo || [], F: T.F, m: SHAPE.margin });
      if (d.heat && v.last?.prof) s += heatSVG({ H: v.last.prof.H, cards: v.last.geo, F: T.F, m: SHAPE.margin, R: T.R, label: (w, m) => tr(`marge la plus courte ${w} px · voulue ${m} px`) });
      if (d.graph && d.focus) {
        const rr = root.getBoundingClientRect(), k = rr.width / T.w || 1;
        const rect = id => { const n = id && root.querySelector(`[data-entity="${CSS.escape(id)}"]`); if (!n) return null; const r = n.getBoundingClientRect(); return r.width ? { x: (r.left - rr.left) / k, y: (r.top - rr.top) / k, w: r.width / k, h: r.height / k } : null; };
        const to = {};
        for (const [key, id] of Object.entries(d.focus.to)) { const r = rect(id); if (r) to[key] = r; }
        s += graphSVG({ nodes: d.focus.nodes.map(rect).filter(Boolean), from: rect(d.focus.from), to });
      }
    }
    if (s !== v.drawn9) {
      v.drawn9 = s;
      labdraw.setAttribute('width', T.w); labdraw.setAttribute('height', T.h); labdraw.setAttribute('viewBox', `0 0 ${T.w} ${T.h}`);
      labdraw.innerHTML = s;
    }
  }

  // The Bar's reveal (BAR-03A): shown while the pointer is on its edge or in
  // it or in its envelope, while the keyboard is in it, or always; it hides
  // barHideMs after the pointer leaves. Its panels open on a hover dwell.
  // ---- the envelope's glide (Q-32): from where it is drawn to where it
  // stands, along the declared contract, in place of a cut ----
  // ---- 10 · M2: the envelope out of its module, on springs: it opens from
  // the module's footprint, migrates to the next module keeping its motion
  // (« Glissement du panneau »; its content passes on the strip, Q-32), and
  // goes home when closed; a panel per module leaves the old one going home
  // while the next comes out of its own. The toast comes out of the band. ----
  const KR = { along: ['ma', 'mb', 'ba', 'bb'], depth: 'depth' }, KT = { along: ['a', 'b'], depth: 'depth' };
  v.envX = null; v.envTab = null; v.envGhosts = []; v.toastX = null; v.toastId = null; v.toastGhosts = [];
  v.glide = null;
  // a module's footprint along the rail (its centre and half its length)
  function moduleFoot(T, env) {
    const m = env.tab.startsWith('tray:') ? store.scene.entities[env.returnTo] : moduleEntity(store.scene, outputId, env.tab === 'osd' ? 'status' : env.tab), n = m && nodes.get(m.id);
    if (!n || !n.isConnected) return null;
    const rr = root.getBoundingClientRect(), k = rr.width / T.w || 1, r = n.getBoundingClientRect();
    if (!r.width && !r.height) return null;
    const half = (isHorizontal(T.rail) ? r.width : r.height) / k / 2;
    return { u: toSide(T.Frail, (r.left + r.width / 2 - rr.left) / k, (r.top + r.height / 2 - rr.top) / k)[0], half };
  }
  function envFoot(T, env, tgt) {
    const f = moduleFoot(T, env), u = f ? f.u : (tgt.ba + tgt.bb) / 2, h = f ? Math.max(8, f.half) : 16;
    // M4: with bumps, the panel is born out of its module's bump
    const m = env.tab.startsWith('tray:') ? env.returnTo : moduleEntity(store.scene, outputId, env.tab === 'osd' ? 'status' : env.tab)?.id;
    return { ma: u - h, mb: u + h, ba: u - h, bb: u + h, depth: prefs.barBumps ? v.bumpAt.get(m)?.value ?? 0 : 0 };
  }
  // a Bar module's foot along the rail: its centre and half its length
  function railFoot(T, id) {
    const n = id && nodes.get(id);
    if (!n || !n.isConnected) return null;
    const rr = root.getBoundingClientRect(), k = rr.width / T.w || 1, r = n.getBoundingClientRect();
    if (!r.width && !r.height) return null;
    const half = (isHorizontal(T.rail) ? r.width : r.height) / k / 2;
    return { u: toSide(T.Frail, (r.left + r.width / 2 - rr.left) / k, (r.top + r.height / 2 - rr.top) / k)[0], half };
  }
  const geoOf = r => r && { ma: r.ma, mb: r.mb, ba: r.ba, bb: r.bb, depth: r.depth };
  function railExtrude(T, env, toast, rc, d, dt, reduced) {
    const cfg = matterSpring(), style = prefs.extrudeStyle, s = dt * (prefs.tempo || 1) / 1000;
    const perModule = prefs.barPanels === 'perModule', glide = prefs.envGlide && !perModule;
    let drawn = null, envGrown = true;
    if (env && rc.target) {
      const tgt = rc.target, foot = envFoot(T, env, tgt);
      if (!v.envX) {
        // reopened while it goes home: it takes its matter back and turns where it is
        // (the envelope is one surface; one per module, only its own panel)
        const gi = v.envGhosts.findLastIndex(g => !perModule || g.tab === env.tab);
        const back = gi >= 0 ? v.envGhosts.splice(gi, 1)[0] : null;
        back?.node.remove();
        v.envX = back ? back.x : createExtrusion(foot, tgt, KR, cfg); v.envTab = env.tab; v.envOpened = false; v.envNodeGhost?.remove(); v.envNodeGhost = null;
      }
      else if (v.envTab !== env.tab) {
        if (perModule && v.envOldNode) { v.envGhosts.push({ x: retarget(v.envX, { closing: true }), node: v.envOldNode, box: v.envBoxT, d, tab: v.envTab }); v.envOldNode = null; v.envX = createExtrusion(foot, tgt, KR, cfg); v.envOpened = false; }
        else if (!glide) { retarget(v.envX, { src: foot, dst: tgt }); jump(v.envX, tgt); v.envOpened = true; }
        else { v.stripFrom = current(v.envX); v.envOpened = true; }   // gliding: the strip passes the content
        v.envTab = env.tab;
      }
      retarget(v.envX, { src: foot, dst: tgt, closing: false });
      setConfig(v.envX, cfg);
      const r = stepExtrusion(v.envX, s, { style, reduced });
      envGrown = r.grown; drawn = r.grown ? null : geoOf(r);
      if (r.grown) v.envOpened = true;
      v.envBoxT = rc.boxT;
      stripStep(T, tgt, r);
    } else if (v.envX) {
      // closed: its matter goes home, its face with it
      if (v.envNodeGhost) v.envGhosts.push({ x: retarget(v.envX, { closing: true }), node: v.envNodeGhost, box: v.envBoxT, d, tab: v.envTab });
      v.envNodeGhost = null; v.envX = null; v.envTab = null; endStrip();
    }
    // the ghosts going home
    const ghosts = [], ghostPaint = [];
    v.envGhosts = v.envGhosts.filter(g => {
      setConfig(g.x, cfg);
      const r = stepExtrusion(g.x, s, { style, reduced });
      if (r.gone || !g.box) { g.node.remove(); return false; }
      ghosts.push(geoOf(r));
      const dd = d - g.d, box = { ...g.box, bottom: g.box.bottom + dd, top: g.box.top + dd };
      ghostPaint.push({ node: g.node, box, drawn: { a: r.ma, b: r.mb, top: d + r.depth } });
      return true;
    });
    // the toast: out of the band at its place, back into it when it goes
    let toastDrawn = null, toastGrown = true;
    const tt = rc.toastTarget;
    if (toast && tt) {
      const mid = (tt.a + tt.b) / 2, foot = { a: mid - 12, b: mid + 12, depth: 0 };
      if (!v.toastX || v.toastId !== toast.id) {
        if (v.toastX && v.toastNodeGhost) toastGhost(T, d);
        v.toastNodeGhost = null; v.toastX = createExtrusion(foot, tt, KT, cfg); v.toastId = toast.id;
      }
      retarget(v.toastX, { src: foot, dst: tt, closing: false });
      setConfig(v.toastX, cfg);
      const r = stepExtrusion(v.toastX, s, { style, reduced });
      toastGrown = r.grown; toastDrawn = r.grown ? null : { a: r.a, b: r.b, depth: r.depth };
      v.toastBox = rc.toastBox;
    } else if (v.toastX) {
      if (v.toastNodeGhost) toastGhost(T, d);
      v.toastNodeGhost = null; v.toastX = null; v.toastId = null;
    }
    v.toastGhosts = v.toastGhosts.filter(g => {
      setConfig(g.x, cfg);
      const r = stepExtrusion(g.x, s, { style, reduced });
      // a drop (M4): gathered round where it was, then on its way to the centre
      if (g.drop && !g.drop.going && (reduced || g.x.progress(['a', 'b', 'depth'], g.drop.gather) > 0.85)) { retarget(g.x, { src: g.drop.home, closing: true }); g.drop.going = true; }
      if (r.gone || !g.box) { g.node.remove(); if (g.drop) v.pulse[g.drop.to] = performance.now(); return false; }
      ghosts.push({ ma: r.a, mb: r.b, depth: r.depth, round: !!g.drop });
      const dd = d - g.d, box = { ...g.box, bottom: g.box.bottom + dd, top: g.box.top + dd };
      ghostPaint.push({ node: g.node, box, drawn: { a: r.a, b: r.b, top: d + r.depth } });
      return true;
    });
    const out = (drawn || ghosts.length || toastDrawn) ? railContributors({ ...v.railArgs, drawn, ghosts, toastDrawn }) : rc;
    return Object.assign(out, {
      envDrawn: drawn && { a: drawn.ma, b: drawn.mb, top: d + drawn.depth, carry: !v.envOpened }, envGrown: !!env && envGrown,
      toastDrawnM: toastDrawn && { a: toastDrawn.a, b: toastDrawn.b, top: d + toastDrawn.depth }, toastGrown: !!toast && toastGrown, ghostPaint,
    });
  }
  // ---- 10 · M4: the Bar beyond the v2 (Q-40): bumps, the OSD grown, buds ----
  v.bumpAt = new Map(); v.pulse = {}; v.osdUntil = 0; v.osdWhat = 'volume'; v.buds = null;
  function moduleOsd(what = 'volume') { v.osdUntil = performance.now() + 1300; v.osdWhat = what; }
  const placeBox = (F, n, box) => { const [x0, y0] = toScreen(F, box.a, box.top), [x1, y1] = toScreen(F, box.b, box.bottom); Object.assign(n.style, { left: Math.min(x0, x1) + 'px', top: Math.min(y0, y1) + 'px', width: Math.abs(x1 - x0) + 'px', height: Math.abs(y1 - y0) + 'px' }); };
  function barMatterFrame(T, env, rc, d, dt, reduced) {
    const now = performance.now(), cfg = matterSpring(), s = dt * (prefs.tempo || 1) / 1000, barE = T.barE;
    const mods = barE ? [...entitiesOf('module', barE.id), ...entitiesOf('trayitem', barE.id)] : [];
    const status = mods.find(m => m.module === 'status');
    const osd = prefs.barDirect && status && now < v.osdUntil ? status.id : null;
    const open = env ? (env.tab.startsWith('tray:') ? env.returnTo : moduleEntity(store.scene, outputId, env.tab === 'osd' ? 'status' : env.tab)?.id) : null;
    const tg = bumpTargets(mods, { on: { bumps: prefs.barBumps, drops: prefs.barDrops }, hover: v.overBar, open, osd, pulse: v.pulse, now });
    // a hidden Bar takes its bumps with it; a reserved one is always there
    const show = T.fr.reservations.some(r => r.id === barE?.id) ? 1 : v.barShow;
    const feet = new Map(), info = {};
    for (const m of mods) {
      const t = tg.get(m.id);
      let sp = v.bumpAt.get(m.id);
      if (!t.depth && !sp) continue;
      if (!sp) { sp = new AnalyticSpring(springConfig(cfg), 0, 0.01); v.bumpAt.set(m.id, sp); }
      sp.config = springConfig(cfg);
      sp.aim(t.depth * show).advance(s, reduced);
      if (!t.depth && sp.settled) { v.bumpAt.delete(m.id); continue; }
      const f = railFoot(T, m.id);
      if (!f) continue;
      feet.set(m.id, f);
      if (sp.value > 0.05) rc.list.push(bumpContributor(f, d, sp.value, t.round));
      info[m.id] = { u: f.u, half: f.half, depth: sp.value, target: t.depth * show, round: t.round };
    }
    for (const id of [...v.bumpAt.keys()]) if (!mods.some(m => m.id === id)) v.bumpAt.delete(id);
    osdPaint(T, status, feet.get(status?.id), d, osd);
    budsFrame(T, env, rc, status, d, s, reduced, now);
    v.bar4 = { bumps: info, osd: osd && info[osd] ? { ...info[osd], what: v.osdWhat } : null, budState: v.buds?.state || null,
      buds: v.buds ? v.buds.parts.map(b => ({ k: b.k, a: b.r?.a, b: b.r?.b, depth: b.r?.depth, spot: b.spot })) : [] };
  }
  // the OSD as the module grown (direct manipulation): the level fills the
  // bump from the rail inward; the matter uncovers it and covers it again
  function osdPaint(T, status, f, d, osd) {
    let n = v.osdNode;
    const dep = v.bumpAt.get(status?.id)?.value ?? 0;
    if (!f || !prefs.barDirect || (dep < 1 && !osd)) { if (n) n.style.display = 'none'; return; }
    if (!n) { n = v.osdNode = el('div', 'modosd', { role: 'status' }); surfaces.append(n); }
    const st = status.state || {}, bri = v.osdWhat === 'brightness', lv = bri ? (st.brightness ?? 70) : st.muted ? 0 : (st.volume ?? 0);
    const sig = `${v.osdWhat}|${lv}|${!!st.muted}|${getLang()}`;
    if (n.dataset.sig !== sig) {
      n.dataset.sig = sig;
      n.innerHTML = `${bri ? icon('sun') : st.muted ? icon('volume-3') : icon('volume')}<output>${lv} %</output>`;
      n.setAttribute('aria-label', tr(bri ? 'Luminosité' : 'Volume'));
    }
    n.style.display = '';
    const w = f.half + 4, box = { a: f.u - w + 3, b: f.u + w - 3, bottom: d + 3, top: d + OSD_DEPTH - 3 };
    const [nx, ny] = T.Frail.n;
    n.style.setProperty('--lv', lv + '%'); n.style.setProperty('--dir', `to ${nx > 0 ? 'right' : nx < 0 ? 'left' : ny > 0 ? 'bottom' : 'top'}`);
    placeBox(T.Frail, n, box);
    clipToMatter(T.Frail, n, { box, drawn: Math.abs(dep - OSD_DEPTH) > 0.5 ? { a: f.u - w, b: f.u + w, top: d + Math.max(0, dep), carry: false } : null }, 0);
  }
  // the status module's buds: out of the module on a hover, gathered by its
  // panel when it opens, and out of the panel again when it closes
  const BUD_ICONS = { wifi: () => icon('wifi'), bt: () => icon('bluetooth'), sound: () => icon('volume'), power: () => icon('plug') };
  function budNode(k) {
    const n = el('div', 'bud', { 'aria-hidden': 'true', 'data-part': k });
    n.addEventListener('click', () => {
      const env = store.scene.entities[`env.${outputId}`], sm = moduleEntity(store.scene, outputId, 'status');
      if (!sm) return;
      if (!env) { const add = openEnvelope('status', sm.id); emit([{ ...add, entity: { ...add.entity, held: true } }]); }
      else emit([{ type: 'entity.set', id: env.id, patch: { tab: 'status', size: null, held: true, returnTo: sm.id } }]);
    });
    surfaces.append(n);
    return n;
  }
  function budFace(n, k, st) {
    const off = (k === 'wifi' && !st.wifi) || (k === 'bt' && !st.bt) || (k === 'sound' && st.muted);
    const text = k === 'sound' ? `${st.muted ? 0 : st.volume ?? 0}` : '';
    const sig = `${off}|${text}|${st.power}`;
    if (n.dataset.sig === sig) return;
    n.dataset.sig = sig;
    n.classList.toggle('off', off);
    n.innerHTML = (k === 'sound' && st.muted ? icon('volume-3') : BUD_ICONS[k]()) + (text ? `<small>${text}</small>` : '');
  }
  function dropBuds() { for (const b of v.buds?.parts || []) b.node.remove(); v.buds = null; }
  function budsFrame(T, env, rc, status, d, s, reduced, now) {
    const statusOpen = env?.tab === 'status';
    if (statusOpen && rc.target) v.statusTarget = { a: rc.target.ma, b: rc.target.mb, depth: rc.target.depth };
    if (v.statusWasOpen && !statusOpen) v.statusLeft = now;
    v.statusWasOpen = statusOpen;
    const f = status && railFoot(T, status.id);
    if (!prefs.barBud || !f) { if (v.buds) dropBuds(); return; }
    let B = v.buds;
    const inBud = b => { if (!v.pointer || !b.r) return false; const [u, w] = toSide(T.Frail, v.pointer.x, v.pointer.y); return u >= b.spot.a - 8 && u <= b.spot.b + 8 && w <= d + b.spot.depth + 8; };
    const near = v.overBar === status.id || (!!B && B.parts.some(inBud));
    if (near) v.budLeave = null; else v.budLeave ??= now;
    const want = !statusOpen && (near || now - v.budLeave < 450);
    const cfg = matterSpring(), style = prefs.extrudeStyle, foot = { a: f.u - f.half, b: f.u + f.half, depth: 0 };
    const spots = budSpots(f.u, T.Frail.len, { corner: SHAPE.holeRadius, shoulder: SHAPE.fillet });
    if (!B && want) {
      // out of the module, or out of the panel that just closed: it divides
      const from = v.statusLeft != null && now - v.statusLeft < 400 && v.statusTarget;
      B = v.buds = { state: 'out', parts: BUD_PARTS.map((k, i) => ({ k, spot: spots[i], x: createExtrusion(from || foot, spots[i], KT, cfg), node: budNode(k), r: null })) };
    }
    if (!B) return;
    const next = statusOpen && v.statusTarget ? 'gather' : want ? 'out' : 'home';
    if (next !== B.state) B.state = next;
    const st = status.state || {};
    let alive = 0;
    for (const b of B.parts) {
      b.spot = spots[B.parts.indexOf(b)];
      if (B.state === 'out') retarget(b.x, { src: foot, dst: b.spot, closing: false });
      else if (B.state === 'gather') retarget(b.x, { dst: v.statusTarget, closing: false });
      else retarget(b.x, { src: foot, closing: true });
      setConfig(b.x, cfg);
      const r = b.r = stepExtrusion(b.x, s, { style, reduced });
      if (r.gone) { b.node.style.display = 'none'; continue; }
      alive++;
      if (r.depth > 0.05 && r.b - r.a > 1) rc.list.push(blockContributor({ a: r.a, b: r.b, top: d + r.depth, rc: Math.max(10, Math.min((r.b - r.a) / 2, r.depth)) }));
      // the face: at its place, uncovered by its bud; gathered, the matter
      // that leaves it covers it from its tip
      budFace(b.node, b.k, st);
      const box = { a: b.spot.a + 2, b: b.spot.b - 2, bottom: d + 3, top: d + b.spot.depth - 3 };
      const e = B.state === 'gather' ? b.x.progress(['a', 'b'], v.statusTarget) : 0;
      const drawn = B.state === 'gather' ? { a: b.spot.a, b: b.spot.b, top: d + b.spot.depth * (1 - e), carry: false } : r.grown ? null : { a: r.a, b: r.b, top: d + Math.max(0, r.depth), carry: false };
      b.node.style.display = '';
      placeBox(T.Frail, b.node, box);
      clipToMatter(T.Frail, b.node, { box, drawn }, 0);
    }
    // gathered whole (its panel stands where they went) or all home: done
    if (!alive || (B.state === 'gather' && B.parts.every(b => b.r?.grown))) dropBuds();
  }
  // a toast that leaves goes back into the band where it stood, or (drops,
  // M4) falls into the notifications module: the centre takes it
  function toastGhost(T, d) {
    const g = { node: v.toastNodeGhost, box: v.toastBox, d }, to = moduleEntity(store.scene, outputId, 'notifs')?.id, home = prefs.barDrops && railFoot(T, to);
    if (home) {
      const [gather, end] = dropStages(current(v.toastX), home);
      g.drop = { gather, home: end, to, going: false };
      g.x = retarget(v.toastX, { dst: gather, closing: false });
    } else g.x = retarget(v.toastX, { closing: true });
    v.toastGhosts.push(g);
  }
  // the strip's progress follows the neck's travel to the next module
  function stripStep(T, tgt, r) {
    const S = v.strip;
    if (!S) { v.glide = null; return; }
    if (S.pending) {
      const from = v.stripFrom || tgt, a0 = (from.ba + from.bb) / 2, a1 = (tgt.ba + tgt.bb) / 2;
      Object.assign(S, { pending: false, sign: a1 >= a0 ? 1 : -1, oldAlong: from.bb - from.ba, newAlong: tgt.bb - tgt.ba, from });
    }
    const den = Math.abs(S.from.ba - tgt.ba) + Math.abs(S.from.bb - tgt.bb);
    const e = den < 0.5 ? 1 : Math.max(0, Math.min(1, 1 - (Math.abs(r.ba - tgt.ba) + Math.abs(r.bb - tgt.bb)) / den));
    v.glide = e < 0.999 ? { e } : null;
    stripFrame(T, e);
    if (e >= 0.999) endStrip();
  }
  // the strip: rigid, the old content and the next side by side, the box a
  // window panning over them; the next comes in from its module's side
  function stripFrame(T, e) {
    const S = v.strip, n = S && nodes.get(`env.${outputId}`);
    if (!S || S.pending || !n) return;
    const oldOff = S.sign > 0 ? -e * S.oldAlong : e * S.newAlong, newOff = S.sign > 0 ? (1 - e) * S.oldAlong : -(1 - e) * S.newAlong;
    const [tx, ty] = T.Frail.t;
    n.style.setProperty('--envx', newOff * tx + 'px'); n.style.setProperty('--envy', newOff * ty + 'px');
    n.style.setProperty('--oldx', oldOff * tx + 'px'); n.style.setProperty('--oldy', oldOff * ty + 'px');
  }
  function endStrip() {
    if (!v.strip) return;
    const n = nodes.get(`env.${outputId}`);
    v.strip.old.remove();
    if (n) for (const k of ['--envx', '--envy', '--oldx', '--oldy']) n.style.removeProperty(k);
    v.strip = null;
  }
  // where a Bar module's centre is along the rail (its envelope's anchor)
  v.deckShow = 1;
  function deckHideFrame(T, dt, reduced, O) {
    let target = 1;
    if (prefs.deckHides) {
      const now = performance.now(), ae = document.activeElement;
      const held = busy() || T.sheets.length || T.panels.length || T.appstacks.length || (focusBy() === 'kb' && !!ae && deck.contains(ae));
      const depth = 2 * DECK.pad + O.na * O.magnify + O.centerLift + SHAPE.margin;
      const near = !!v.pointer && toSide(T.F, v.pointer.x, v.pointer.y)[1] <= (v.deckShow > 0.5 ? depth : 6);
      if (near || held) { v.deckLeaveAt = null; target = 1; }
      else { v.deckLeaveAt ??= now; target = now - v.deckLeaveAt < 500 ? Math.round(v.deckShow) : 0; }
      v.deckShow = approach(v.deckShow, target, dt, 60 / (prefs.tempo || 1), reduced);
      if (Math.abs(v.deckShow - target) < 1e-3) v.deckShow = target;
      deck.toggleAttribute('inert', v.locked || v.deckShow < 0.05);
      return (1 - v.deckShow) * (2 * DECK.pad + O.na * O.magnify + O.centerLift + SHAPE.margin + 8);
    }
    v.deckShow = 1; deck.toggleAttribute('inert', !!v.locked);
    return 0;
  }
  function barFrame(T, dt, reduced) {
    const now = performance.now(), env = T.envelopes[0], envNode = env && nodes.get(env.id);
    // only a focus a key gave pins the Bar (focusBy is the one authority):
    // the pointer's focus (« curseur d'abord ») and a click's do not;
    // :focus-visible is a style, not an owner (DL-002)
    const ae = document.activeElement, kbFocus = !!ae && focusBy() === 'kb';
    const focusIn = kbFocus && (bar.contains(ae) || !!envNode?.contains(ae));
    let near = false;
    if (v.pointer) {
      const [across] = toRail(T.rail, v.pointer.x, v.pointer.y, [T.w, T.h]);
      near = across <= (v.barShow > 0.5 ? T.t : 4);
      if (!near && envNode && envNode.style.visibility !== 'hidden') {
        const r = envNode.getBoundingClientRect(), o = root.getBoundingClientRect(), k = o.width / T.w;
        const x = (r.left - o.left) / k, y = (r.top - o.top) / k, pad = ENVELOPE_PAD + 4;
        near = v.pointer.x >= x - pad && v.pointer.x <= x + r.width / k + pad && v.pointer.y >= y - pad && v.pointer.y <= y + r.height / k + pad;
      }
    }
    let target;
    if (prefs.barReveal === 'always') target = 1;
    // an envelope opened on purpose (the centre from a toast or a shortcut) is held like a click's
    else if (near || focusIn || (env && (prefs.barPanelOpen === 'click' || env.held))) { v.leaveAt = null; target = 1; }
    else { v.leaveAt ??= now; target = now - v.leaveAt < prefs.barHideMs ? Math.round(v.barShow) : 0; }
    // a hover-opened envelope closes once the pointer has been away long enough
    // (never during a gesture: no surface changes under the hand)
    if (env && prefs.barPanelOpen === 'hover' && !env.held && !near && !focusIn && !busy() && v.leaveAt != null && now - v.leaveAt >= prefs.barHideMs) emit([{ type: 'entity.remove', id: env.id }]);
    // the dwell on a module opens its panel, or switches the envelope to it
    // (one envelope, B: once open, a dwell moves it even when panels open on a
    // click, as in the v2; one panel per module, A: only a click opens another)
    if (v.overModule && !v.overActed && (prefs.barPanelOpen === 'hover' || (env && env.tab !== 'osd' && prefs.barPanels !== 'perModule')) && now - v.overSince >= prefs.barPanelDwellMs) {
      v.overActed = true;
      emit(env ? (env.tab !== v.overModule ? [{ type: 'entity.set', id: env.id, patch: { tab: v.overModule, size: null, returnTo: moduleEntity(store.scene, outputId, v.overModule)?.id } }] : []) : [openEnvelope(v.overModule)]);
    }
    v.barShow = approach(v.barShow, target, dt, 55 / (prefs.tempo || 1), reduced);
    if (Math.abs(v.barShow - target) < 1e-3) v.barShow = target;
    const off = (1 - v.barShow) * T.t;
    const tr = { left: `translateX(${-off}px)`, right: `translateX(${off}px)`, top: `translateY(${-off}px)`, bottom: `translateY(${off}px)` }[T.rail];
    bar.style.transform = off > 0.01 ? tr : '';
    bar.toggleAttribute('inert', v.locked || (v.barShow < 0.05 && !focusIn));
    return v.barShow;
  }
  // the envelope comes out of the Bar; Escape gives the focus back to the
  // module that opened it
  const openEnvelope = (tab, from = moduleEntity(store.scene, outputId, tab)?.id) => ({ type: 'entity.add', entity: { id: `env.${outputId}`, kind: 'envelope', output: outputId, attachedTo: `bar.${outputId}`, returnTo: from, tab, openedAt: store.revision } });
  function renderEnvelope(env, n = nodes.get(env.id)) {
    if (!n) return;
    n.innerHTML = tr(envelopeHTML(env, { wm, scene: store.scene, output: outputId, prefs, notices: notices() }));
    n.dataset.tab = env.tab;
  }
  // the Réglages: a nav and a page; the page changes, the size does not
  const panelCtx = p => ({ prefs, scene: store.scene, wm, output: outputId, motion, shape: SHAPE, pid: p.id, controls: controls() });
  function renderPanel(p, n = nodes.get(p.id)) {
    if (!n) return;
    n.innerHTML = tr(settingsHTML(p.id, p.page, panelCtx(p)));
    fillLab(n, panelCtx(p));
    n.dataset.page = p.page;
    n.querySelector('.setnav').addEventListener('scroll', () => joinRow(n));
    layoutPanel(p, n);
  }
  function renderPage(p, n = nodes.get(p.id)) {
    if (!n) return;
    const pg = n.querySelector('.setpage');
    pg.dataset.page = p.page; pg.dataset.voice = pageVoice(p.page);
    pg.innerHTML = tr(pageHTML(p.page, panelCtx(p)));
    fillLab(pg, panelCtx(p));
    filterTable(pg);
    pg.scrollTop = 0;
    for (const b of n.querySelectorAll('.setnav [data-page]')) b.setAttribute('aria-current', b.dataset.page === p.page ? 'page' : 'false');
    n.dataset.page = p.page;
    joinRow(n);
  }
  // 9d: where along the rail the envelope's module sits (its centre, in the
  // rail frame's u), read from its node in the output's own pixels (the
  // output is scaled to the stage); the reveal moves the Bar across, never along
  function moduleAnchor(T, env) {
    // a tray menu stands at its app's icon, the volume's OSD at the status module
    const m = env.tab.startsWith('tray:') ? store.scene.entities[env.returnTo] : moduleEntity(store.scene, outputId, env.tab === 'osd' ? 'status' : env.tab), n = m && nodes.get(m.id);
    if (!n || !n.isConnected) return null;
    const rr = root.getBoundingClientRect(), k = rr.width / T.w || 1, r = n.getBoundingClientRect();
    if (!r.width && !r.height) return null;
    return toSide(T.Frail, (r.left + r.width / 2 - rr.left) / k, (r.top + r.height / 2 - rr.top) / k)[0];
  }
  // the panel's inner grid, from what was negotiated at open (p.layout)
  function layoutPanel(p, n) {
    const L = p.layout; if (!L) return;
    n.style.gridTemplateColumns = `${L.nav.w}px ${L.page.w}px`;
    const nav = n.querySelector('.setnav'), pg = n.querySelector('.setpage');
    Object.assign(nav.style, { columnCount: L.nav.cols, columnGap: SHAPE.panelGap + 'px', overflowY: L.nav.scroll ? 'auto' : 'hidden' });
    pg.style.overflowY = L.page.scroll ? 'auto' : 'hidden';
    joinRow(n);
  }
  // where you are (gnosix.ds #1, 1): the current row is cut from the page's
  // matter; when it touches the page (the nav's last column) the panel's
  // ::before bridges the gap with two fillets, so the row opens onto its page.
  // A row in another column, or scrolled out of the nav, keeps its matter
  // without a bridge.
  function joinRow(n) {
    const nav = n.querySelector('.setnav'), pg = n.querySelector('.setpage'), row = nav?.querySelector('.nv[aria-current=page]');
    for (const r of nav ? nav.querySelectorAll('.nv.joins') : []) if (r !== row) r.classList.remove('joins');
    const right = row && row.offsetLeft + row.offsetWidth, y = row && row.offsetTop - nav.scrollTop;
    const joins = !!row && right >= nav.offsetLeft + nav.clientWidth - 1 && y >= nav.offsetTop - 0.5 && y + row.offsetHeight <= nav.offsetTop + nav.clientHeight + 0.5;
    row?.classList.toggle('joins', joins);
    if (!joins) { delete n.dataset.join; return; }
    n.dataset.join = '';
    for (const [k, v] of [['--jx', right], ['--jy', y], ['--jw', pg.offsetLeft - right], ['--jh', row.offsetHeight]]) if (n.style.getPropertyValue(k) !== v + 'px') n.style.setProperty(k, v + 'px');
  }
  bar.addEventListener('pointerover', ev => {
    // (M4: the module under the pointer, whatever it is, for its bump)
    v.overBar = ev.target.closest('.module')?.dataset.entity || null;
    // only a module with a panel in the envelope opens it on a dwell (the
    // Réglages and the AppStack, moved into the Bar, open on a click)
    const m = ev.target.closest('[data-module]')?.dataset.module;
    if (m && !ENVELOPE_TABS.some(t => t[0] === m)) { v.overModule = null; return; }
    if (m && m !== v.overModule) { v.overModule = m; v.overSince = performance.now(); v.overActed = false; }
  });
  bar.addEventListener('pointerleave', () => { v.overModule = null; v.overBar = null; });

  // measure a sheet's content once it is in the page, and negotiate its size
  // inside the safe region (columns, then scroll; never clipped)
  function measure() {
    const T = topology(), out = [];
    for (const sh of T.sheets) {
      if (sh.size) continue;
      const n = nodes.get(sh.id);
      const prev = n.style.cssText;
      Object.assign(n.style, { width: 'max-content', height: 'auto', columnCount: 1 });
      const intrinsic = { w: Math.ceil(n.scrollWidth), h: Math.ceil(n.scrollHeight) };
      n.style.cssText = prev;
      const safe = deckRoom(T, SHAPE.sheetPad, 0.6);
      const g = negotiate(intrinsic, safe);
      out.push({ type: 'entity.set', id: sh.id, patch: { size: { w: g.w, h: g.h }, fit: g.mode, columns: g.columns } });
    }
    for (const env of T.envelopes) {
      if (env.size) continue;
      const n = nodes.get(env.id);
      const prev = n.style.cssText;
      const horiz = isHorizontal(T.rail), hole = { w: T.R.x1 - T.R.x0, h: T.R.y1 - T.R.y0 };
      const safe = { w: (horiz ? hole.w - 16 : hole.w * 0.5) - 2 * ENVELOPE_PAD, h: (horiz ? hole.h * 0.6 : hole.h - 16) - 2 * ENVELOPE_PAD };
      Object.assign(n.style, { width: 'max-content', height: 'auto', visibility: 'hidden' });
      const intrinsic = { w: Math.ceil(n.scrollWidth), h: Math.ceil(n.scrollHeight) };
      // the height is measured again at the width it will have: a text may
      // wrap there that did not at max-content (8o: a command line in the
      // centre lost its last line)
      let g = negotiate(intrinsic, safe, { mode: 'scroll' });
      Object.assign(n.style, { width: g.w + 'px' });
      const h2 = Math.ceil(n.scrollHeight);
      n.style.cssText = prev;
      if (h2 > intrinsic.h) g = negotiate({ w: g.w, h: h2 }, safe, { mode: 'scroll' });
      out.push({ type: 'entity.set', id: env.id, patch: { size: { w: g.w, h: g.h }, fit: g.mode } });
    }
    for (const ts of T.toasts) {
      if (ts.size) continue;
      const n = nodes.get(ts.id);
      const prev = n.style.cssText;
      Object.assign(n.style, { width: 'max-content', height: 'auto', visibility: 'hidden' });
      // scrollWidth rounds a fractional width down: one pixel more, or the text wraps
      const intrinsic = { w: Math.ceil(n.scrollWidth) + 1, h: Math.ceil(n.scrollHeight) };
      n.style.cssText = prev;
      out.push({ type: 'entity.set', id: ts.id, patch: { size: intrinsic } });
    }
    for (const p of T.panels) if (!p.size) out.push(measurePanel(p, T));
    // the AppStack: its list is measured at open, and again when the hand
    // changes what it lists (an app armed or disarmed while it is open)
    for (const a of T.appstacks) {
      const n = nodes.get(a.id);
      if (a.size && n.dataset.sizedSig === n.dataset.sig) continue;
      n.dataset.sizedSig = n.dataset.sig;
      const prev = n.style.cssText;
      Object.assign(n.style, { width: 'max-content', height: 'auto', visibility: 'hidden' });
      const intrinsic = { w: Math.ceil(n.scrollWidth), h: Math.ceil(n.scrollHeight) };
      n.style.cssText = prev;
      const safe = deckRoom(T, SHAPE.panelPad, 0.7); if (isHorizontal(T.side)) safe.w = Math.max(240, safe.w); else safe.h = Math.max(240, safe.h);
      const g = negotiate(intrinsic, safe, { mode: 'scroll' });
      out.push({ type: 'entity.set', id: a.id, patch: { size: { w: g.w, h: g.h }, fit: g.mode } });
    }
    return out;
  }
  // a Deck surface's size is on screen (w, h); on the Deck's side it runs
  // along it and stands across it: on a left or right edge, h is along
  const onSide = (T, size) => isHorizontal(T.side) ? [size.w, size.h] : [size.h, size.w];
  // the room a Deck surface may take, on screen: along the side less its
  // rounds and pads, across it a share of the hole
  function deckRoom(T, pad, share) {
    const along = T.F.len - 2 * SHAPE.round - 2 * pad, hw = T.R.x1 - T.R.x0, hh = T.R.y1 - T.R.y0;
    return isHorizontal(T.side) ? { w: along, h: hh * share } : { w: hw * share, h: along };
  }
  // measure the Réglages once at open: the nav (in columns if it must), and
  // the tallest and widest of all pages, so the shape never jumps between
  // pages (decision D3: columns, then scroll; never clipped)
  function measurePanel(p, T) {
    const n = nodes.get(p.id), nav = n.querySelector('.setnav'), pg = n.querySelector('.setpage');
    const prev = [n.style.cssText, nav.style.cssText, pg.style.cssText];
    Object.assign(n.style, { width: 'max-content', height: 'auto', visibility: 'hidden', gridTemplateColumns: 'max-content max-content' });
    // each part at its own height (a grid row would stretch one to the other)
    Object.assign(nav.style, { columnCount: 1, overflowY: 'visible', height: 'auto', alignSelf: 'start' });
    Object.assign(pg.style, { overflowY: 'visible', height: 'auto', width: 'max-content', alignSelf: 'start' });
    const navW = Math.ceil(nav.offsetWidth);
    let pageW = 0, pageH = 0;
    for (const page of PAGES) { pg.dataset.page = page; pg.dataset.voice = pageVoice(page); pg.innerHTML = tr(pageHTML(page, panelCtx(p))); fillLab(pg, panelCtx(p)); pageW = Math.max(pageW, Math.ceil(pg.offsetWidth)); }
    pg.style.width = pageW + 'px';
    for (const page of PAGES) { pg.dataset.page = page; pg.dataset.voice = pageVoice(page); pg.innerHTML = tr(pageHTML(page, panelCtx(p))); fillLab(pg, panelCtx(p)); pageH = Math.max(pageH, Math.ceil(pg.scrollHeight)); }
    pg.dataset.page = p.page; pg.dataset.voice = pageVoice(p.page);
    pg.innerHTML = tr(pageHTML(p.page, panelCtx(p)));
    fillLab(pg, panelCtx(p));
    const gap = SHAPE.panelGap, hole = deckRoom(T, SHAPE.panelPad, 0.72);
    // the nav: one column, or as many as it takes to fit the height
    let nav0 = null;
    for (let cols = 1; cols <= 3; cols++) {
      const w = cols * navW + (cols - 1) * gap;
      if (w + gap + Math.min(pageW, 240) > hole.w) break;
      Object.assign(nav.style, { columnCount: cols, columnGap: gap + 'px', width: w + 'px' });
      nav0 = { w, cols, h: Math.ceil(nav.scrollHeight) };
      if (nav0.h <= hole.h) break;
    }
    n.style.cssText = prev[0]; nav.style.cssText = prev[1]; pg.style.cssText = prev[2];
    nav0 ??= { w: navW, cols: 1, h: Infinity };
    const pw = Math.min(pageW, Math.max(240, hole.w - nav0.w - gap));
    const h = Math.min(Math.max(nav0.h, pageH), hole.h);
    const layout = { nav: { w: nav0.w, cols: nav0.cols, scroll: nav0.h > h }, page: { w: pw, scroll: pageH > h || pw < pageW } };
    return { type: 'entity.set', id: p.id, patch: { size: { w: nav0.w + gap + pw, h }, layout, fit: layout.nav.scroll || layout.page.scroll ? 'scroll' : nav0.cols > 1 ? 'columns' : 'fit' } };
  }
  // the AppStack (8n, the v2 model and the shell's, ROADMAP N1–N12): the
  // field, the rail of categories, the `@` proposals, the grid of appcards
  // and, for one card, its actions. The field is made once (its focus and
  // its caret survive the typing); the rest follows the state, a paint.
  function stackOf(a) {
    const st = a.state || {}, hidden = new Set(prefs.hiddenApps || []);
    const catalog = catalogApps().map(id => ({ id, name: appName(id), catLabel: tr(CATEGORIES.find(c => c[0] === APP_META[id].cat)[1]), ...APP_META[id], keywords: APP_META[id].keywords.map(tr) }));
    return stackContent(catalog, { text: st.text || '', cat: st.cat || 'all', hidden, frequency: stackFreq(), cols: STACK_COLS, cats: CATEGORIES.map(c => c[0]), label: m => tr(m[2]), jokers: stackJokers() });
  }
  // the macros of the table, in its order: the « ★ Jokers » rubric (8u, K2)
  const stackJokers = () => Object.entries(controls()?.reg.actions || {}).filter(([, x]) => x.kind === 'macro').map(([id, x]) => ({ id: 'joker:' + id, macro: id, name: tr(x.name), icon: x.icon }));
  v.stackOf = id => { const a = store.scene.entities[id]; return a ? stackOf(a) : null; };
  function renderAppStack(a, n) {
    if (!n.querySelector('.asfield') || n.dataset.lang !== getLang()) {
      n.dataset.lang = getLang(); n.dataset.rkey = '';
      n.innerHTML = tr(`<div class="ashead"><h2 id="${a.id}.name">Applications</h2><button type="button" class="sx" tabindex="-1" data-entity="${a.id}.close" data-close aria-label="Fermer">${icon('x')}</button></div>`)
        + `<div class="asfield"><span class="asmag" aria-hidden="true">${icon('search')}</span><input type="search" tabindex="-1" autocomplete="off" spellcheck="false" data-entity="${a.id}.q" aria-label="${tr('Rechercher une application')}" placeholder="${tr('Rechercher une application')}"><kbd>Ctrl Espace</kbd></div>`
        + `<div class="asprop" role="listbox" aria-label="${tr('Modes de recherche')}"></div><div class="asact" role="group"></div>`
        + `<div class="asbody"><div class="asrail" role="tablist" aria-orientation="vertical" aria-label="${tr('Catégories')}"></div><div class="asgrid" role="tabpanel"></div></div>`;
    }
    const st = a.state || {}, c = stackOf(a), q = n.querySelector('input');
    if (q.value !== (st.text || '')) q.value = st.text || '';
    const armed = new Set(Object.values(store.scene.entities).filter(e => e.kind === 'card' && e.output === outputId).map(e => e.app));
    const open = new Set(Object.values(wm.windows).map(w => w.app));
    // nothing it shows has changed: the nodes (and the focus in them) stay
    const jokers = stackJokers(), jk = id => jokers.find(j => j.id === id);
    const key = JSON.stringify([st, [...armed], prefs.asShowOpen ? [...open] : 0, c.order, c.rail, c.proposals, getLang(), jokers]);
    if (n.dataset.rkey === key) return;
    n.dataset.rkey = key;
    // the focus inside is given back to the same item once redrawn
    const had = n.contains(document.activeElement) && document.activeElement !== q ? document.activeElement.dataset.entity : null;
    // the proposal of the modes, while `@` and a token are typed
    n.querySelector('.asprop').innerHTML = c.proposals.map(m => { const mode = MODES.find(x => x[0] === m); return `<button type="button" role="option" tabindex="-1" data-entity="${a.id}.mode.${m}" data-mode="${m}"><span>${tr(mode[2])}</span><kbd>${m === 'n' ? '' : '@' + m}</kbd></button>`; }).join('')
      + (c.intent === 'proposing' && !c.proposals.length ? `<p class="note">${tr('Aucun mode ne correspond.')}</p>` : '');
    // while a mode is proposed, the proposals are the content (the shell's)
    n.querySelector('.asprop').hidden = c.intent !== 'proposing';
    n.querySelector('.asbody').hidden = c.intent === 'proposing';
    // the rail: All, then the suits that hold an application; counts while searching
    // (« ★ Jokers » last, K1)
    n.querySelector('.asrail').innerHTML = c.rail.map(r => { const cat = CATEGORIES.find(x => x[0] === r.cat), label = r.cat === 'all' ? tr('Tout') : r.cat === JOKERS ? tr('Jokers') : tr(cat[1]);
      return `<button type="button" role="tab" tabindex="-1" data-entity="${a.id}.cat.${r.cat}" data-cat="${r.cat}" aria-selected="${r.cat === c.scope}" class="${r.empty ? 'empty' : ''}"><span class="suit" aria-hidden="true">${cat ? cat[2] : r.cat === JOKERS ? '★' : ''}</span><span class="cl">${label}</span>${r.count != null ? `<span class="cn">${r.count}</span>` : ''}</button>`; }).join('');
    // the grid: sections (the frequent row, the letters) or the results
    const tile = (id, fq) => { const marks = (armed.has(id) ? `<span class="mk armed" title="${tr('Armée dans la main')}">${icon('cards')}</span>` : '') + (prefs.asShowOpen && open.has(id) ? `<span class="mk open" title="${tr('Ouverte')}">${icon('app-window')}</span>` : '');
      // a joker: its macro's name and icon, « joker » in its name (the hand's, K2, K7)
      const j = jk(id), name = j ? esc(j.name) : appName(id), state = [j ? 'joker' : '', armed.has(id) ? tr('armée') : '', prefs.asShowOpen && open.has(id) ? tr('ouverte') : ''].filter(Boolean).join(', ');
      return `<button type="button" class="astile${st.menu === id ? ' menu' : ''}" tabindex="-1" data-entity="${a.id}.app.${id.replace(':', '.')}${fq ? '.fq' : ''}" data-app="${id}" aria-label="${name}${state ? ', ' + state : ''}"><span class="face" style="--app:${appColor(id)}"><span class="pip">${j ? macroIcon(j.icon) : appIcon(id)}</span></span><span class="an">${name}</span><span class="marks">${marks}</span></button>`; };
    const cols = Math.max(1, Math.min(STACK_COLS, c.searching ? c.order.length : STACK_COLS));
    n.querySelector('.asgrid').innerHTML = c.order.length
      ? c.sections.filter(sec => sec.ids.length).map(sec => `<div class="assec">${sec.heading ? `<h3>${sec.frequent ? tr(sec.heading) : sec.heading}</h3>` : ''}<div class="astiles" style="--cols:${cols}">${sec.ids.map(id => tile(id, sec.frequent)).join('')}</div></div>`).join('')
      : `<p class="note">${tr(c.intent === 'unknown' ? 'Ce mode n’existe pas : rien n’est cherché.' : c.scope === JOKERS && !jokers.length ? 'Aucune macro : Réglages › Contrôles › Macros en crée une.' : 'Aucun résultat.')}</p>`;
    // a card's actions (its fiche, in the AppStack: one shape), N3
    const act = n.querySelector('.asact');
    act.hidden = !st.menu;
    if (st.menu) {
      const id = st.menu, isArmed = armed.has(id), common = Object.values(store.scene.entities).some(e => e.kind === 'card' && e.app === id && e.scope === 'common');
      // a joker's (K5): play it, arm or disarm it, edit its macro
      const arms = isArmed ? [['disarm', common ? 'Désarmer partout' : 'Désarmer', () => icon('archive')]] : [['arm', 'Armer partout', () => icon('cards')], ['armlocal', 'Armer ici', () => icon('map-pin')]];
      const items = jk(id) ? [['play', 'Jouer le joker', () => icon('player-play')], ...arms, ['editmacro', 'Modifier la macro…', () => icon('edit')]] : [['new', 'Nouvelle fenêtre', () => icon('plus')], ...(isArmed ? [['disarm', common ? 'Désarmer partout' : 'Désarmer', () => icon('archive')]] : [['arm', 'Armer partout', () => icon('cards')], ['armlocal', 'Armer ici', () => icon('map-pin')]])];
      const aname = jk(id) ? esc(jk(id).name) : appName(id);
      act.setAttribute('aria-label', aname);
      act.innerHTML = `<span class="aname">${aname}</span>` + items.map(([k, label, ic]) => `<button type="button" tabindex="-1" data-entity="${a.id}.act.${k}" data-act="${k}" data-app="${id}">${ic()}<span>${tr(label)}</span></button>`).join('');
    }
    // the shape changes only when the grid does (N12): its signature
    n.dataset.sig = [c.intent === 'proposing' ? 'p' + c.proposals.length : '', st.menu ? 'm' : '', c.rail.map(r => r.cat + (r.count != null ? '#' : '')).join(','), cols, c.sections.filter(x => x.ids.length).map(x => (x.heading ? 'h' : '') + x.ids.length).join(',')].join('|');
    n.dataset.state = JSON.stringify(st);
    if (had) { const back = n.querySelector(`[data-entity="${CSS.escape(had)}"]`); if (back) { back.tabIndex = 0; back.focus(); } }
  }
  // redrawn now (a change of state must be focusable at once)
  v.renderStacks = () => { for (const a of Object.values(store.scene.entities)) if (a.kind === 'appstack' && a.output === outputId && nodes.get(a.id)) renderAppStack(a, nodes.get(a.id)); };
  // a card's sheet holds its actions; the stash's sheet, its folded windows
  function sheetItems(sh) {
    const host = store.scene.entities[sh.attachedTo];
    if (host?.kind === 'stash') {
      // a pile lists its own windows (8q): all of them, its app's, or « + »'s
      // (the apps no other pile of this Deck holds)
      const pile = host.state?.pile, others = new Set(Object.values(store.scene.entities).filter(e => e.kind === 'stash' && e.within === host.within && e.state?.pile && e.state.pile !== '+').map(e => e.state.pile));
      const list = stashList(wm).filter(id => !pile || (pile === '+' ? !others.has(wm.windows[id].app) : wm.windows[id].app === pile));
      return list.length ? list.map(id => [`draw.${id}`, `Ressortir ${appName(wm.windows[id].app)}`, appIcon(wm.windows[id].app)]) : [['none', 'La cache est vide', icon('archive')]];
    }
    // a joker (8o, the v2's sheet): play it, edit its macro; no join or launch
    // the modules' menu (Q-33): one row per module it stands for, its face and name
    if (host?.kind === 'modmenu') return Object.values(store.scene.entities).filter(e => e.within === host.within && e.inMenu).sort((a, b) => a.order - b.order)
      .map(m => [`mod.${m.id}`, m.label, !m.app && MODULE_FACES[m.module] ? MODULE_FACES[m.module]() : appIcon(m.app)]);
    if (host?.macro) return [['play', 'Jouer le joker', icon('player-play')], ['editmacro', 'Modifier la macro…', icon('edit')],
      ['disarm', host.scope === 'common' ? 'Désarmer partout' : 'Désarmer', icon('archive')]];
    const items = SHEET_ITEMS.map(([k, label, ic]) => [k, label, ic()]);
    // an armed card's mode (J1): two radio items, the sheet stays open
    if (host?.kind === 'card' && host.scope) {
      const mode = host.state?.mode || 'join';
      items.push(['mode.join', 'Un clic rejoint l’instance', icon('arrow-back-up'), mode === 'join'], ['mode.launch', 'Un clic lance une instance', icon('copy-plus'), mode === 'launch']);
      items.push(['disarm', host.scope === 'common' ? 'Désarmer partout' : 'Désarmer', icon('archive')]);
    }
    return items;
  }
  function items() {
    const m = {};
    for (const sh of topology().sheets) m[sh.id] = [...(nodes.get(sh.id)?.querySelectorAll('.mi') || [])].map(n => n.dataset.entity);
    for (const env of topology().envelopes) m[env.id] = [...(nodes.get(env.id)?.querySelectorAll('[data-entity]') || [])].filter(n => !n.disabled && !n.closest('.envold')).map(n => n.dataset.entity);
    // the Réglages: close, the nav, then the page's live controls (a disabled one is skipped)
    for (const p of topology().panels) m[p.id] = [...(nodes.get(p.id)?.querySelectorAll('[data-entity]') || [])].filter(n => !n.disabled && n.getAttribute('aria-disabled') !== 'true').map(n => n.dataset.entity);
    // the AppStack: its field first (its keyboard home), then what is shown
    for (const a of topology().appstacks) { const ns = [...(nodes.get(a.id)?.querySelectorAll('[data-entity]') || [])].filter(n => !n.closest('[hidden]')); m[a.id] = [...ns.filter(n => n.matches('input')), ...ns.filter(n => !n.matches('input'))].map(n => n.dataset.entity); }
    return m;
  }
  // A launch is about to change the tiling: the windows already there slide
  // from where they are drawn to their new tiles, a declared layout motion
  // that ends before the flight from `landFrom` lands (Q-09 A).
  v.startRetile = (landFrom, ms = prefs.retileMs) => {
    const layout = resolveContract(motion, 'desktop.layout', 'desktop.layout', overrides());
    const landing = resolveContract(motion, landFrom, 'desktop.window', overrides());
    const dur = layout && landing ? retileDuration(layout, landing, ms ?? layout.dur) : 0;
    v.retile = dur > 0 && !reduced() ? { t0: performance.now(), dur, c: layout, from: { ...v.drawn } } : null;
  };
  // rects in the output's space, for the flights: as drawn (scale included)
  v.winRect = id => v.rects[id] && { ...v.rects[id], rot: 0 };
  v.cardRect = id => {
    const T = v.topo, i = T?.cards.findIndex(c => c.id === id), c = i >= 0 && v.last?.geo[i];
    if (!c) return null;
    const [x, y] = toScreen(T.F, c.u, c.v);
    const vert = !isHorizontal(T.side);
    return drawnRect(x, y, vert ? 2 * c.b : 2 * c.a, vert ? 2 * c.a : 2 * c.b, 1, screenRotation(T.F, c.th));
  };

  // ---- the dictation's bubble (8x, the shell's DICTATION-UX-02; Q-21) ----
  // One output at a time; it takes no click; it grows out of where it stands
  // and its parts are uncovered by a cut, never faded. On the card, it is an
  // extrusion of the Deck (a block of its profile); in the companion and
  // corner forms, a surface of its own placed by the shell's `place`.
  // The name over a hovered card (the v2's 'tab'): a small block of the Deck's
  // own matter standing on the card, its name inside (hidden from assistive
  // technology: the card's accessible name says it). It goes when the pointer
  // leaves the card, and stays away while a surface or a carried card is there.
  const tab = { node: null, label: '', w: 0, id: null };
  function cardTabFrame(T, ids, geo) {
    const held = T.sheets.length || T.panels.length || T.appstacks.length || busy();
    let i = !prefs.cardTab || held || v.hover == null || !v.pointer ? -1 : cardAt(geo, ...toSide(T.F, v.pointer.x, v.pointer.y));
    // « Reste »: the last name stays until the next card (or a surface)
    if (i < 0 && prefs.polTab === 'persist' && !held && prefs.cardTab) i = ids.indexOf(tab.id);
    tab.id = i >= 0 ? ids[i] : null;
    const n = i >= 0 && nodes.get(ids[i]);
    if (!n) return null;
    if (!tab.node) { tab.node = el('div', 'cardtab', { 'aria-hidden': 'true' }); surfaces.append(tab.node); }
    const label = n.querySelector('.nm')?.textContent || tr(n.getAttribute('aria-label') || '');
    if (!label) return null;
    if (tab.label !== label) { tab.label = label; tab.node.textContent = label; tab.node.hidden = false; tab.node.style.width = ''; tab.w = Math.ceil(tab.node.scrollWidth); }
    const c = geo[i], [al, ac] = onSide(T, { w: Math.max(56, tab.w + 20), h: prefs.tabH }), base = c.v + c.b + SHAPE.margin;
    const a = Math.max(SHAPE.round, Math.min(T.F.len - SHAPE.round - al, c.u - al / 2));
    const box = { a, b: a + al, bottom: base, top: base + ac }, pad = 6;
    return { sh: { kind: 'cardtab', id: `cardtab.${outputId}` }, a: box.a - pad, b: box.b + pad, top: box.top + pad, box, src: footOf(c, base), label };
  }
  function cardTabPaint(T, k) {
    if (!tab.node) return;
    tab.node.hidden = !k;
    if (!k) return;
    if (k.ghost) tab.node.textContent = k.label;   // closing: the name it had
    const [x0, y0] = toScreen(T.F, k.box.a, k.box.top), [x1, y1] = toScreen(T.F, k.box.b, k.box.bottom);
    Object.assign(tab.node.style, { left: Math.min(x0, x1) + 'px', top: Math.min(y0, y1) + 'px', width: Math.abs(x1 - x0) + 'px', height: Math.abs(y1 - y0) + 'px' });
    clipToMatter(T.F, tab.node, k, 6);
  }
  // ---- 10 · M2: the extrusion of the Deck's surfaces (sheets, panels, the
  // AppStack, the name over a card): each block on its springs, from its
  // card's footprint to its place and back; a closed one stays as a ghost
  // (its face, inert, hidden from assistive technology) until it is home ----
  v.ext = new Map();
  const KD = { along: ['a', 'b'], depth: 'top' };
  const matterSpring = () => prefs.matterSpring === 'regle' ? { stiffness: prefs.matterK, damping: prefs.matterC, mass: prefs.matterM } : prefs.matterSpring;
  // where a surface comes from: its card's span at the matter's edge (or a
  // narrow neck at the middle when it has no card)
  const footOf = (c, base, mid = 0) => c ? { a: c.u - c.a, b: c.u + c.a, top: base } : { a: mid - 24, b: mid + 24, top: base };
  function extrudeBlocks(blocks, dt, reduced) {
    const cfg = matterSpring(), style = prefs.extrudeStyle, out = [], live = new Set();
    for (const k of blocks) {
      if (k.sh.kind === 'dictation' || !k.src) { out.push(k); continue; }
      const key = k.sh.id, dst = { a: k.a, b: k.b, top: k.top };
      live.add(key);
      let E = v.ext.get(key);
      if (!E) { E = { x: createExtrusion(k.src, dst, KD, cfg), ghost: null }; v.ext.set(key, E); }
      else retarget(E.x, { src: k.src, dst, closing: false });
      // reopened while it was going home: the live face takes over from there
      if (E.ghost && E.ghost !== true) E.ghost.remove();
      E.ghost = null;
      setConfig(E.x, cfg); E.k = k;
      const r = stepExtrusion(E.x, dt * (prefs.tempo || 1) / 1000, { style, reduced });
      if (r.grown) E.opened = true;   // from now on a resize uncovers, it does not carry
      out.push({ ...k, a: r.a, b: r.b, top: r.top, grown: r.grown, drawn: r.grown ? null : { ...r, carry: !E.opened } });
    }
    for (const [key, E] of v.ext) {
      if (live.has(key)) continue;
      if (!E.ghost && E.k.sh.kind === 'cardtab') E.ghost = true;   // the name's node is its own ghost
      if (!E.ghost) { v.ext.delete(key); continue; }
      if (!E.x.closing) retarget(E.x, { closing: true });
      const r = stepExtrusion(E.x, dt * (prefs.tempo || 1) / 1000, { style, reduced });
      if (r.gone) { if (E.ghost !== true) E.ghost.remove(); v.ext.delete(key); continue; }
      out.push({ ...E.k, a: r.a, b: r.b, top: r.top, grown: false, drawn: r, ghost: E.ghost });
    }
    return out;
  }
  function ghostify(n) {
    // (the focus never stays on a face going home: as when it was removed)
    if (n.contains(document.activeElement)) document.activeElement.blur();
    n.classList.add('ghost'); n.inert = true; n.setAttribute('aria-hidden', 'true');
    for (const x of [n, ...n.querySelectorAll('[data-entity], [id], [role], [aria-live]')]) { x.removeAttribute('data-entity'); x.removeAttribute('id'); x.removeAttribute('role'); x.removeAttribute('aria-live'); }
    return n;
  }
  function ghostOf(id, n) {
    const E = v.ext.get(id);
    if (E.ghost && E.ghost !== true) E.ghost.remove();
    E.ghost = ghostify(n);
  }
  // the content's clip by the drawn matter: uncovered in place, or carried by
  // its edge (« porte »); a surface at rest is not clipped
  function clipToMatter(F, n, k, pad) {
    if (!k.drawn) { if (n.style.clipPath) { n.style.clipPath = ''; n.style.translate = ''; } return; }
    const c = contentClip(k.box, k.drawn, pad, prefs.extrudeContent === 'porte' && k.drawn.carry !== false), B = k.box, sh = c.shift;
    const rect = (a, b, bot, top) => { const [x0, y0] = toScreen(F, a, top), [x1, y1] = toScreen(F, b, bot); return { l: Math.min(x0, x1), t: Math.min(y0, y1), r: Math.max(x0, x1), btm: Math.max(y0, y1) }; };
    const nr = rect(B.a, B.b, B.bottom + sh, B.top + sh), vr = rect(B.a + c.a, B.b - c.b, B.bottom + sh + c.bottom, B.top + sh - c.top);
    const [ox, oy] = toScreen(F, 0, sh), [zx, zy] = toScreen(F, 0, 0);
    n.style.translate = sh ? `${ox - zx}px ${oy - zy}px` : '';
    n.style.clipPath = `inset(${Math.max(0, vr.t - nr.t)}px ${Math.max(0, nr.r - vr.r)}px ${Math.max(0, nr.btm - vr.btm)}px ${Math.max(0, vr.l - nr.l)}px)`;
  }
  const bub = { node: null, open: 0, mode: null, shown: 0, since: -1, text: '', face: 'idle', x: null, y: null, sides: null, rect: null, from: 'bottom', W: BUBBLE.w, H: 0, sig: '' };
  v.bub = bub;   // the lab reads it (its extrusion on the card)
  function bubbleNode() {
    if (bub.node) return bub.node;
    const n = el('div', 'dictbubble');
    n.innerHTML = '<div class="bh"><span class="dot" aria-hidden="true"></span><span class="st" role="status"></span><span class="tm" aria-hidden="true"></span></div><p class="tx"><span></span></p>';
    surfaces.append(n); bub.node = n;
    return n;
  }
  function bubbleFrame(T, ids, geo, dt, reduced) {
    const D = dictation();
    // the card's face (and the Bar's mark while listening), as published
    const face = D?.face || 'idle', live = isLive(face), sig = `${face}|${store.topologyRevision}|${store.revision}`;
    if (bub.sig !== sig) {
      bub.sig = sig;
      for (const [id, n] of nodes) {
        const e = store.scene.entities[id];
        if (e?.module === 'dictation') { n.classList.toggle('rec', live); n.classList.toggle('off', face === 'unavailable'); n.dataset.dict = face; n.setAttribute('aria-pressed', String(live)); }
        else if (e?.module === 'status') n.classList.toggle('mic', face === 'recording');
      }
    }
    if (!D) return null;
    if (live) {
      bub.face = face; bub.text = D.text;
      if (bub.since !== D.since) { bub.since = D.since; bub.shown = 0; bub.sides = null; bub.x = null; }
    }
    if (!live && !bub.mode) return null;
    const n = bubbleNode();
    // the room the shell leaves free here: the hole, less the Deck and the Bar's band
    const deckTop = Math.max(0, ...geo.map(g => g.v + g.b)) + SHAPE.margin;
    const free = [T.R.x0, T.R.y0, T.R.x1, T.R.y1];
    const cut = (side, d) => { if (side === 'bottom') free[3] -= d; else if (side === 'top') free[1] += d; else if (side === 'left') free[0] += d; else free[2] -= d; };
    cut(T.side, deckTop); if (v.bandD) cut(T.rail, v.bandD);
    // its content: the state, the timer, the text (typed, its last lines in view)
    bub.shown = typewriterStep(bub.shown, bub.text.length, dt / 1000, reduced);
    const W = Math.max(160, Math.min(BUBBLE.w, free[2] - free[0] - 2 * BUBBLE_GAP));
    n.style.width = W + 'px';
    n.querySelector('.st').textContent = tr(bub.face === 'transcribing' ? 'Transcription…' : 'En écoute');
    n.querySelector('.tm').textContent = elapsed((performance.now() - bub.since) / 1000);
    const span = n.querySelector('.tx span'), shownText = bub.text.slice(0, Math.floor(bub.shown));
    if (span.textContent !== shownText) span.textContent = shownText;
    const textH = shownText ? Math.min(span.offsetHeight, BUBBLE.lines * BUBBLE.line) : 0;
    n.querySelector('.tx').style.height = textH + 'px';
    const H = 2 * BUBBLE.pad + BUBBLE.header + (textH ? 6 + textH : 0);
    bub.W = W; bub.H = H;
    // where: extruded from the card (the card form, its card in this Deck,
    // the dictation begun here, no other block standing on the Deck), else the
    // shell's place (a card form without its card takes the corner)
    const here = D.startedOn === outputId, ci = ids.indexOf(`card.${outputId}.module.dictation`), c = ci >= 0 ? geo[ci] : null;
    const crowded = T.panels.length + T.appstacks.length + T.sheets.length > 0;
    let mode = null, anchor = null;
    if (live && D.form === 'card' && c && here && !crowded) mode = 'card';
    else if (live) {
      anchor = place({ form: D.form, free, pointer: v.pointer && [v.pointer.x, v.pointer.y], startedHere: here, card: null,
        deckOnTop: T.side === 'top', deckBeside: T.side === 'left' ? true : T.side === 'right' ? false : null, size: [W, H], pointerGap: D.gap, sides: bub.sides });
      if (anchor) mode = 'free';
    }
    // a change of place closes the bubble where it is before it opens anew
    let target = mode ? 1 : 0;
    if (bub.mode && mode !== bub.mode && bub.open > 0.01) target = 0;
    else if (mode !== bub.mode) { bub.mode = mode; bub.x = null; bub.ext = null; bub.sp = null; }
    const cfg = matterSpring(), s = dt * (prefs.tempo || 1) / 1000;
    const hide = () => { bub.open = 0; bub.mode = null; bub.ext = null; bub.sp = null; bub.cut = null; n.style.display = 'none'; return null; };
    if (!bub.mode) return hide();
    if (bub.mode === 'card') {
      // (its card gone while it closes: it goes at once, with nothing to grow from)
      if (!c) return hide();
      // on the card: a block of the Deck's matter, extruded out of the
      // microphone's card (its neck the card's span, its depth from the edge)
      const horiz = T.side === 'top' || T.side === 'bottom', pad = SHAPE.sheetPad;
      const along = (horiz ? W : H) + 2 * pad, across = horiz ? H : W;
      const a = Math.max(SHAPE.round, Math.min(T.F.len - SHAPE.round - along, c.u - along / 2)), b = a + along;
      const box = { a: a + pad, b: b - pad, bottom: deckTop + pad, top: deckTop + pad + across };
      const dst = { a, b, top: box.top + pad }, foot = footOf(c, deckTop);
      if (!bub.ext) bub.ext = createExtrusion(foot, dst, KD, cfg);
      retarget(bub.ext, { src: foot, dst, closing: !target });
      setConfig(bub.ext, cfg);
      const r = stepExtrusion(bub.ext, s, { style: prefs.extrudeStyle, reduced });
      if (r.gone) return hide();
      n.style.display = '';
      n.classList.remove('free');
      bub.open = Math.max(0, Math.min(1, (r.top - deckTop) / (across + 2 * pad)));
      const [x0, y0] = toScreen(T.F, box.a, box.top), [x1, y1] = toScreen(T.F, box.b, box.bottom);
      bub.rect = { x: Math.min(x0, x1), y: Math.min(y0, y1), w: Math.abs(x1 - x0), h: Math.abs(y1 - y0) };
      // its cut: the part of its box the drawn matter holds, `pad` in from it
      const [u0, w0] = toScreen(T.F, Math.max(box.a, r.a + pad), Math.min(box.top, r.top - pad)), [u1, w1] = toScreen(T.F, Math.min(box.b, r.b - pad), box.bottom);
      const R = bub.rect, l = Math.min(u0, u1) - R.x, t = Math.min(w0, w1) - R.y, rr = R.x + R.w - Math.max(u0, u1), bb = R.y + R.h - Math.max(w0, w1);
      bub.cut = [t, rr, bb, l].map(x => Math.max(0, x));
      bub.from = T.side;
      return { sh: { id: null, kind: 'dictation' }, a: r.a, b: r.b, top: r.top, box, grown: r.grown };
    }
    // free: a surface of its own (Q-21), opened by the matter's spring
    if (!bub.sp) bub.sp = new AnalyticSpring(springConfig(cfg), 0, 0.001);
    bub.sp.config = springConfig(cfg);
    bub.sp.aim(target).advance(s, reduced);
    if (!target && bub.sp.settled) return hide();
    bub.open = Math.max(0, Math.min(1, bub.sp.value));
    bub.cut = null;
    n.style.display = '';
    n.classList.add('free');
    if (anchor) {
      bub.sides = [anchor.rightOfPointer, anchor.growsDown];
      // the companion follows the pointer with a slight delay
      bub.x = bub.x == null ? anchor.x : approach(bub.x, anchor.x, dt, 60, reduced);
      bub.y = bub.y == null ? anchor.y : approach(bub.y, anchor.y, dt, 60, reduced);
      bub.from = anchor.growsDown ? 'top' : 'bottom';
    }
    bub.rect = { x: bub.x, y: bub.y, w: W, h: H };
    return null;
  }
  // the bubble's paint: its place, the cut that grows it from the edge it
  // hangs from, its parts uncovered in turn, the dot's breath (Q-21)
  function bubblePaint(T, reduced) {
    const n = bub.node;
    if (!n || !bub.mode || !bub.rect) return;
    const r = bub.rect, o = bub.open, round = bub.mode === 'free' ? ' round var(--r-surface)' : '';
    Object.assign(n.style, { left: r.x + 'px', top: r.y + 'px', width: r.w + 'px', height: r.h + 'px' });
    // on the card the drawn matter cuts it on every side; free, it opens from the edge it hangs from
    const gone = bub.cut ? bub.cut.map(x => `${x}px`).join(' ') : { top: `0 0 ${(1 - o) * r.h}px 0`, bottom: `${(1 - o) * r.h}px 0 0 0`, left: `0 ${(1 - o) * r.w}px 0 0`, right: `0 0 0 ${(1 - o) * r.w}px` }[bub.from];
    n.style.clipPath = `inset(${gone}${round})`;
    const part = (sel, [s0, span]) => { n.querySelector(sel).style.clipPath = `inset(0 ${(1 - stagger(o, s0, span)) * 100}% 0 0)`; };
    part('.st', SPANS.header); part('.tm', SPANS.timer); part('.tx', SPANS.text);
    const dot = n.querySelector('.dot');
    dot.style.scale = String(stagger(o, ...SPANS.header) * (bub.face === 'recording' ? breath(performance.now() / 1000, reduced) : 1));
    n.dataset.face = bub.face; n.dataset.mode = bub.mode;
  }

  // pointer → the side's frame → the hover wave (local state: a motion)
  root.addEventListener('pointermove', ev => {
    const T = v.topo; if (!T) return;
    const r = root.getBoundingClientRect(), k = r.width / T.w;
    const x = (ev.clientX - r.left) / k, y = (ev.clientY - r.top) / k;
    v.pointer = { x, y };
    const [u, vv] = toSide(T.F, x, y);
    // over a card, or in the band just above the row (wider once hovering, so
    // the wave does not flicker at its top edge)
    const band = v.hover == null ? 100 : 150;
    v.hover = v.last && (cardAt(v.last.geo, u, vv) >= 0 || (vv >= -20 && vv < band)) ? u : null;
  });
  root.addEventListener('pointerleave', () => { v.hover = null; v.pointer = null; });

  // live checks on what is on screen now
  function checks() {
    topology();
    // the same rows every time (8t, DL-016): a row with nothing to measure
    // (no profile yet, a Bar hidden whole) is there, without an error
    const rows = [];
    rows.push({ name: `${outputId}: contour régulier`, errors: v.last?.prof ? regularityErrors(v.last.prof.v, { fillet: SHAPE.fillet, round: SHAPE.round }) : [] });
    rows.push({ name: `${outputId}: marge au-dessus des cartes`, errors: v.last?.prof ? marginErrors(v.last.prof.v, v.last.geo, SHAPE.margin) : [] });
    const small = [];
    for (const [id, n] of nodes) {
      const need = KINDS[store.scene.entities[id]?.kind]?.minTarget || 0;
      if (need && (n.offsetWidth < need || n.offsetHeight < need)) small.push(`${id}: ${n.offsetWidth}×${n.offsetHeight} < ${need}`);
    }
    for (const n of surfaces.querySelectorAll('[role=menuitem]')) if (n.offsetHeight < 24) small.push(`${n.dataset.entity}: ${n.offsetHeight} px de haut`);
    rows.push({ name: `${outputId}: cibles à leur taille minimale`, errors: small });
    const cut = [];
    for (const k of v.last?.blocks || []) {
      cut.push(...containErrors(v.last.prof.v, { a: k.box.a, b: k.box.b, top: k.box.top }));
      const n = nodes.get(k.sh.id);
      if (n && k.sh.fit !== 'scroll' && (n.scrollHeight > n.clientHeight + 1 || n.scrollWidth > n.clientWidth + 1)) cut.push(`${k.sh.id}: contenu coupé (${n.scrollWidth}×${n.scrollHeight} dans ${n.clientWidth}×${n.clientHeight})`);
    }
    rows.push({ name: `${outputId}: contour régulier côté Bar`, errors: v.last?.railProf ? regularityErrors(v.last.railProf.v, { fillet: SHAPE.fillet, round: SHAPE.round }) : [] });
    if (v.last?.railProf) {
      if (v.last.railBox) cut.push(...containErrors(v.last.railProf.v, v.last.railBox));
      if (v.last.toastBox) cut.push(...containErrors(v.last.railProf.v, v.last.toastBox));
      const tn = v.topo?.toasts[0] && nodes.get(v.topo.toasts[0].id);
      if (tn && v.last.toastBox && (tn.scrollHeight > tn.clientHeight + 1 || tn.scrollWidth > tn.clientWidth + 1)) cut.push(`${tn.dataset.entity}: contenu coupé (${tn.scrollWidth}×${tn.scrollHeight} dans ${tn.clientWidth}×${tn.clientHeight})`);
      const en = v.last.env && nodes.get(v.last.env.id);
      if (en && !v.glide && v.last.env.fit !== 'scroll' && (en.scrollHeight > en.clientHeight + 1 || en.scrollWidth > en.clientWidth + 1)) cut.push(`${v.last.env.id}: contenu coupé (${en.scrollWidth}×${en.scrollHeight} dans ${en.clientWidth}×${en.clientHeight})`);
    }
    for (const n of surfaces.querySelectorAll('.envelope [data-entity], .panel [data-entity]')) if (n.offsetHeight && n.offsetHeight < 24) small.push(`${n.dataset.entity}: ${n.offsetHeight} px de haut`);
    for (const p of v.topo.panels) {
      const n = nodes.get(p.id); if (!n || !p.layout) continue;
      const over = (x, may) => !may && (x.scrollHeight > x.clientHeight + 1 || x.scrollWidth > x.clientWidth + 1);
      if (over(n, false)) cut.push(`${p.id}: contenu coupé (${n.scrollWidth}×${n.scrollHeight} dans ${n.clientWidth}×${n.clientHeight})`);
      const nav = n.querySelector('.setnav'), pg = n.querySelector('.setpage');
      if (over(nav, p.layout.nav.scroll)) cut.push(`${p.id}: navigation coupée (${nav.scrollWidth}×${nav.scrollHeight} dans ${nav.clientWidth}×${nav.clientHeight})`);
      if (over(pg, p.layout.page.scroll)) cut.push(`${p.id}: page ${p.page} coupée (${pg.scrollWidth}×${pg.scrollHeight} dans ${pg.clientWidth}×${pg.clientHeight})`);
    }
    for (const a of v.topo.appstacks) {
      const n = nodes.get(a.id);
      // the list may grow after an arming: it scrolls, and only a horizontal cut is a defect
      if (n && n.scrollWidth > n.clientWidth + 1) cut.push(`${a.id}: contenu coupé en largeur (${n.scrollWidth} dans ${n.clientWidth})`);
    }
    rows.push({ name: `${outputId}: les surfaces contiennent leur contenu`, errors: cut });
    return rows;
  }
  return Object.assign(v, { frame, topology, checks, measure, items, nodes, renderEnvelope, openEnvelope, renderPanel, renderPage, moduleOsd, materialLaw: matterColor });
}
