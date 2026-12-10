/* ---------- the Deck ("le jeu"): the hand, the stash, the module tokens ----------
   Decisions J1–J8. The Deck knows nothing of what runs: no dots, no running
   section. Its hand holds armed cards (apps, jokers) for a quick start; its stash
   holds folded windows (a hidden special workspace), in a pocket of the material;
   its module tools are tokens (or cards, or one menu token). */

function moduleForm(g) {
  if (P.moduleForm !== 'context') return P.moduleForm;
  // tokens while the Deck has room, one menu token once it is crowded
  const [cw, ch] = cardDims(), slot = (g.vert ? ch : cw) + GAP;
  return (handView().length + stashList(S.wm).length) * slot > g.F.len * .55 ? 'menu' : 'tokens';
}

function deckItems(g) {
  const items = [];
  for (const key of handView()) {
    if (key.startsWith('joker:')) {
      const id = key.slice(6), a = S.reg.actions[id];
      if (a) items.push({ key, kind: 'joker', id, group: 'hand' });
    } else items.push({ key, kind: 'app', id: key, app: key, group: 'hand' });
  }
  const st = stashList(S.wm);
  if (st.length || (drag && drag.kind === 'win-move')) {
    if (items.length) items.push({ key: 'sep:stash', kind: 'sep' });
    for (const it of stashItems(st)) items.push(it);
    if (!st.length) items.push({ key: 'stash:empty', kind: 'pocket', group: 'stash' });
  }
  items.push({ key: 'sep:mod', kind: 'sep' });
  const form = moduleForm(g);
  if (form === 'menu') items.push({ key: 'mod:menu', kind: 'module', mod: 'menu', icon: 'category', action: null, group: 'modules', form: 'tokens' });
  else for (const k of S.modules) {
    const m = MODULE_CARDS.find(x => x.id === k);
    items.push({ key: k, kind: 'module', id: k, mod: m.mod, icon: m.icon, action: m.action, group: 'modules', form });
  }
  return items;
}
// The stash's form (the operator's choice, P.stashForm): which folded cards
// share a pile, and how many each pile's top card counts.
//   pile    one pack, always one card wide            (A)
//   perApp  one pile per app, capped, the rest in +n  (B)
//   sleeve  an envelope the cards peek out of          (C)
//   spines  cards stood on edge, thin coloured spines  (D)
//   row     every card side by side                     (reference)
const STASH_FORMS = ['pile', 'perApp', 'sleeve', 'spines', 'row'];
function stashItems(st) {
  const form = P.stashForm, wins = st.map(id => S.wm.windows[id]);
  let order = st.map((id, i) => ({ id, app: wins[i].app }));
  if (form === 'perApp') {
    // instances of one app side by side, apps in order of their first stash
    const apps = [...new Set(order.map(o => o.app))];
    order = apps.flatMap(a => order.filter(o => o.app === a));
    const keep = apps.slice(0, Math.max(1, P.stashCap - 1));
    order.forEach(o => { o.pile = apps.length > P.stashCap && !keep.includes(o.app) ? '+' : o.app; });
  } else order.forEach(o => { o.pile = form === 'pile' || form === 'sleeve' ? 'all' : form === 'row' ? o.app : o.id; });
  const items = order.map(o => ({ key: 'stash:' + o.id, kind: 'folded', win: o.id, app: o.app, group: 'stash', pile: o.pile }));
  // the top card of each pile says how many it holds
  items.forEach((it, i) => {
    const n = items.filter(x => x.pile === it.pile).length;
    if (n > 1 && items[i + 1]?.pile !== it.pile && P.stashBadge) it.count = n;
    it.depth = items.slice(0, i).filter(x => x.pile === it.pile).length;
  });
  return items;
}

const itemLabel = it => it.kind === 'app' ? appName(APP[it.app]) : it.kind === 'joker' ? macroName(it.id)
  : it.kind === 'module' ? t('mod.' + it.mod) : it.kind === 'folded' ? (S.wm.windows[it.win]?.title || appName(APP[it.app])) : '';

const newDk = () => ({
  amt: new Spring(0), hide: new Spring(0), pu: 0, us: new Map(),
  em: new Map(),        // key → Spring: a card emerging from (1) or sinking into (0) the material
  lift: new Map(),      // key → Spring: a folded card drawn half out of its pocket
  modSpread: new Spring(0), stashSpread: new Spring(0),
  dom: new Map(), leaving: [], booted: false, hoverKey: null,
});
let dk = newDk();   // one per output

// Apply the gesture to the list: a token, a gap, or nothing (decision Q6a).
function itemsWithGesture(items) {
  const G = gesture;
  if (!G || (G.phase !== 'grabbed' && G.phase !== 'reorder') || G.keyboardDrop) return items;
  const key = G.source.key;
  let out = items.slice();
  const tgt = G.phase === 'reorder' ? G.reorderTarget : G.target;
  if (G.source.pile === 'deck') {
    const i = out.findIndex(x => x.key === key);
    if (i < 0) return out;
    if (showsToken(G)) { out[i] = { ...out[i], key: 'token:' + key, kind: 'token', of: out[i] }; return out; }
    out.splice(i, 1);
  } else if (G.source.pile === 'desktop') out = out.filter(x => x.key !== key); // a window held as a card is in the hand, not yet in the pocket
  if (tgt && tgt.kind === 'deck') {
    const grp = out.filter(x => x.group === tgt.group && x.kind !== 'pocket');
    const anchor = grp[tgt.index];
    let at;
    if (anchor) at = out.indexOf(anchor);
    else if (grp.length) at = out.indexOf(grp[grp.length - 1]) + 1;
    else at = tgt.group === 'modules' ? out.length : 0;
    out.splice(at, 0, { key: 'gap', kind: 'gap', group: tgt.group, of: G.source.item });
  }
  // collapse separators that no longer separate anything
  out = out.filter((x, j) => x.kind !== 'sep' || (j > 0 && j < out.length - 1 && out[j - 1].kind !== 'sep'));
  if (out[0]?.kind === 'sep') out.shift();
  return out;
}

const bell = x => x >= 1 ? 0 : .5 * (1 + Math.cos(Math.PI * x));

// Each kind's size in the side's frame: along the edge, and inward (unscaled).
function itemSize(it, g) {
  const [cw, ch] = cardDims(), ts = g.vert ? ch : cw, ns = g.vert ? cw : ch;
  const tok = Math.round(Math.min(cw, ch) * .66);
  const k = it.kind === 'gap' || it.kind === 'token' ? (it.of?.kind || 'app') : it.kind;
  if (k === 'sep') return [SEP, 30];
  if (k === 'module') return (it.form || it.of?.form) === 'cards' ? [ts, ns] : [tok, tok];
  // a folded window is a card, at the hand's size: it lies in the pocket like
  // the others (no half card); stood on its edge (spines) it is a spine that
  // widens back into the card when the pocket opens
  if (k === 'folded' && P.stashForm === 'spines') return [lerp(SPINE, ts, stashOpen()), ns];
  if (k === 'folded' || k === 'pocket') return [ts, ns];
  return [ts, ns];
}
// The room between two neighbours: folded instances of one app stack, module
// tokens pile up until the pointer comes near.
const SPINE = 9;
// how open the pocket is: 0 at rest, 1 when the pointer, the keyboard or a grab is in it
const stashOpen = () => (P.stashSpreadHover === false ? 0 : dk.stashSpread.v);
function spacing(a, b, sizes, i) {
  if (a.kind === 'folded' && b.kind === 'folded') {
    const v = stashOpen(), w = sizes[i][0];
    if (a.pile !== b.pile) return lerp(P.stashForm === 'spines' ? 3 : GAP * .75, GAP, v);
    // the same pile: only a sliver of each card under the next shows
    const sliver = P.stashForm === 'sleeve' ? -w * .55 : P.stashForm === 'row' ? -w * .55 : -w + 4;
    return lerp(sliver, GAP, v);
  }
  if (a.kind === 'module' && b.kind === 'module' && a.form !== 'cards') return lerp(-sizes[i][0] * .42, GAP * .75, dk.modSpread.v);
  return GAP;
}

function deckLayout(g, dt = 0) {
  const items = itemsWithGesture(deckItems(g));
  const [cw, ch] = cardDims(), ts = g.vert ? ch : cw, ns = g.vert ? cw : ch, slot = ts + GAP;
  const sizes = items.map(it => itemSize(it, g));
  const gaps = items.map((it, i) => i < items.length - 1 ? spacing(it, items[i + 1], sizes, i) : 0);
  // rest positions
  let u = P.pad;
  const rest = items.map((it, i) => { const a = u; u += sizes[i][0]; const r = { a, b: u, c: (a + u) / 2 }; u += gaps[i]; return r; });
  const restTotal = u + P.pad, restStart = (g.F.len - restTotal) / 2;
  const M = 1 + (P.magnify - 1) * dk.amt.v, reachPx = P.reach * slot, rel = dk.pu - restStart;
  // the wave passes over the hand and the modules; the folded cards lie in their
  // pocket, half sunk behind its lip: they do not swell (the lip would cut them),
  // the hovered one is drawn out instead
  const sc = items.map((it, i) => it.kind === 'sep' || it.kind === 'gap' || it.kind === 'pocket' || it.kind === 'folded' ? 1 : 1 + (M - 1) * bell(Math.abs(rest[i].c - rel) / reachPx));
  u = P.pad;
  const grown = items.map((it, i) => { const a = u; u += sizes[i][0] * sc[i]; const r = { a, b: u, c: (a + u) / 2 }; u += gaps[i]; return r; });
  const total = u + P.pad;
  // keep the rest point under the pointer under it
  let k = 0;
  while (k < items.length - 1 && rel > rest[k].b + GAP / 2) k++;
  let shift = 0;
  if (items.length) {
    const ra = rest[k].a - GAP / 2, rb = rest[k].b + GAP / 2, ga = grown[k].a - GAP / 2, gb = grown[k].b + GAP / 2;
    const f = clamp((rel - ra) / (rb - ra), 0, 1);
    shift = (ra + f * (rb - ra)) - (ga + f * (gb - ga));
  }
  const lim = g.r + P.shoulder + 4;
  const start = clamp(restStart + shift, lim, Math.max(lim, g.F.len - lim - total));
  const fan = P.composition === 'fan';
  const fanned = items.filter(it => it.group === 'hand' && it.kind !== 'gap' || it.kind === 'token');
  const hideOff = dk.hide.v * (P.pad * 2 + ns * P.magnify + P.centerLift + P.frame + P.margin + 8);
  const kk = 900 * P.tempo * P.tempo;
  const cards = items.map((it, i) => {
    let s = sc[i];
    let uc = start + grown[i].c;
    // each card glides to its place (gaps open and close smoothly)
    let us = dk.us.get(it.key);
    if (!us) { us = new Spring(uc); dk.us.set(it.key, us); }
    us.t = uc; us.step(dt, kk, 1, P.reduced || !dt);
    uc = us.v;
    // it emerges from the material when it arrives (no pop)
    let em = dk.em.get(it.key);
    if (!em) { em = new Spring(dk.booted ? 0 : 1); dk.em.set(it.key, em); }
    em.t = 1; em.step(dt, kk * .5, .8, P.reduced || !dt);
    const [ta, na] = sizes[i];
    let lift = 0, rot = 0;
    if (fan && fanned.includes(it)) {
      const n = fanned.length, tt = n < 2 ? 0 : fanned.indexOf(it) / (n - 1) * 2 - 1;
      lift = P.arc * P.centerLift * (1 - tt * tt); rot = P.arc * P.maxRot * tt;
    }
    if (it.kind === 'folded') {
      // a folded card stands at the hand's size; hovered, it rises a little
      let ls = dk.lift.get(it.key);
      if (!ls) { ls = new Spring(0); dk.lift.set(it.key, ls); }
      ls.t = dk.hoverKey === it.key ? 1 : 0; ls.step(dt, kk, .75, P.reduced || !dt);
      lift = ls.v * na * .12;
      // a pack at rest: its cards lie a little askew, the top one straight
      if (P.stashForm === 'pile' && !it.count) rot = ((it.depth % 3) - 1) * 5 * (1 - stashOpen());
      // the envelope: the cards stand in it, their tops out
      if (P.stashForm === 'sleeve') lift += na * .22 * (1 - stashOpen());
    }
    if (it.kind === 'module' && it.mod !== 'menu' && surfaceOpen(it.mod) || it.mod === 'menu' && EXT.deck.kind === 'sheet' && EXT.deck.item?.kind === 'modmenu') {
      s *= .84; lift -= 3; // its panel rose from it: the token sinks into the material
    }
    s *= .35 + .65 * em.v;
    lift -= (1 - em.v) * na * .7;
    const half = na * s / 2, v = P.pad + lift + half - hideOff;
    const r = it.kind === 'module' && it.form !== 'cards' ? ta / 2 * s : (P.cardForm === 'tile' && it.group === 'hand' ? 12 : 5) * s;
    return { it, s, u: uc, v, a: ta * s / 2, b: half, r, th: -rot * Math.PI / 180, ts: ta * s, ns: na * s, ta, na, em: em.v };
  });
  for (const key of dk.us.keys()) if (!items.some(x => x.key === key)) dk.us.delete(key);
  for (const key of dk.lift.keys()) if (!items.some(x => x.key === key)) dk.lift.delete(key);
  // the stash pocket: where the folded cards rest, in the side's frame
  const st = cards.filter(c => c.it.group === 'stash');
  const pocket = st.length ? { a: Math.min(...st.map(c => c.u - c.ts / 2)) - 6, b: Math.max(...st.map(c => c.u + c.ts / 2)) + 6, top: P.pad + st[0].na + 3 - hideOff, lip: P.pad + st[0].na * .82 - hideOff } : null;
  return { items, cards, start, total, ts, ns, cw, ch, hideOff, pocket };
}

// The Deck's material: the inflated envelope of its cards, plus its extrusions.
function deckMaterial(g, L, blocks) {
  const solid = L.cards.filter(c => c.it.kind !== 'sep' && c.it.kind !== 'gap').map(c => {
    if (c.it.kind === 'pocket') return { ...c, v: P.pad + c.na / 2 - L.hideOff, b: c.na / 2 };
    // a folded card drawn out of its pocket stays inside the material: one shape, nothing pokes out
    if (c.it.kind !== 'token') return c;
    const rr = Math.min(c.a, c.b) * .62;
    return { ...c, a: rr, b: rr, r: rr, th: 0 };
  });
  // a gap still holds the column (its neighbours' envelope bridges it)
  const base = deckProfile(solid, { m: P.margin, k: P.smooth, fillet: P.shoulder });
  const cardTop = Math.max(0, ...solid.map(c => c.v + c.b));
  // a panel that rose from a token keeps the base it opened on, so its content
  // holds still while the token sinks and the magnification relaxes (J6)
  const resolved = blocks.map(b => {
    let h = Math.max(0, base.H(b.c));
    // a Deck surface must clear the cards that stand out of the material,
    // and the material must follow it up or the surface's top floats on the
    // bare desktop (the sheet's header then looks detached from its box)
    if (b.slot === 'deck') h = Math.max(h, cardTop + P.margin);
    const e = EXT[b.slot];
    if (e && e.kind && e.finalHold != null) { e.baseHold = Math.max(e.baseHold ?? 0, h); h = e.baseHold; }
    return { ...b, top: h + b.ext };
  });
  const prof = deckProfile(solid, { m: P.margin, k: P.smooth, fillet: P.shoulder }, resolved);
  prof.solid = solid;
  prof.blocks = resolved;
  prof.baseH = base.H;
  return prof;
}

function hitDeck(g, L, prof, x, y) {
  const [u, v] = toSide(g.F, x, y);
  const lo = (L.cards[0]?.u ?? 0) - L.ts, hi = (L.cards.at(-1)?.u ?? 0) + L.ts;
  const over = u >= lo && u <= hi && v <= prof.baseH(u) + 2 && v >= -g.ins[g.de] - 2;
  let item = null, card = null;
  if (over) {
    let best = 1e9;
    for (const c of L.cards) {
      if (c.it.kind === 'sep' || c.it.kind === 'gap' || c.it.kind === 'pocket') continue;
      const d = Math.abs(c.u - u);
      if (d < best && d <= c.ts / 2 + GAP / 2) { best = d; item = c.it; card = c; }
    }
  }
  let block = null;
  for (const b of prof.blocks) if (u >= b.a && u <= b.b && v <= b.top + 1 && v >= prof.baseH(u) - 2) block = b;
  const inPocket = !!(L.pocket && u >= L.pocket.a && u <= L.pocket.b && v <= L.pocket.top + 8 && v >= -g.ins[g.de] - 2);
  return { u, v, over, item, card, block, inPocket, edge: v <= -g.ins[g.de] + 3 };
}

// Insertion index for a drop at u, among the group's cards (the dragged one aside).
function deckIndexAt(L, group, u, skipKey) {
  const grp = L.cards.filter(c => c.it.group === group && c.it.kind !== 'gap' && c.it.key !== skipKey && c.it.kind !== 'token' && c.it.kind !== 'pocket');
  let i = 0;
  while (i < grp.length && u > grp[i].u) i++;
  return i;
}

/* ---------- faces ---------- */
// Screen size of an item's element (unscaled): its along/inward size, turned to the side.
function itemDims(it, g = frameGeo()) {
  const [ta, na] = itemSize(it, g);
  return g.vert ? [na, ta] : [ta, na];
}
function cardHTML(it, dims, extra = '') {
  const f = P.cardForm, dark = P.cardFace === 'dark';
  const [cw, ch] = dims || itemDims(it);
  if (it.kind === 'sep' || it.kind === 'gap' || it.kind === 'pocket') return '';
  const box = `data-key="${esc(it.key)}" style="width:${cw}px;height:${ch}px" ${extra}`;
  if (it.kind === 'token') {
    const of = it.of, icon = of.kind === 'app' ? APP[of.app].icon : of.kind === 'joker' ? 'joker' : of.icon;
    return `<div class="card token" ${box}><span class="coin-t">${ico(icon, Math.round(Math.min(cw, ch) * .42), 'currentColor', 1.8)}</span></div>`;
  }
  if (it.kind === 'folded') {
    // a folded window is a card, the hand's size: its back, an app-coloured
    // spine, the app's icon and the instance count
    const a = APP[it.app], [fw, fh] = cardDims();
    const badge = it.count ? `<b class="fcount">${it.count}</b>` : '';
    return `<div class="card folded f-${P.stashForm} ${dark ? 'dark' : ''}" ${box}><i class="fspine" style="background:${a.color}"></i><span class="fb">${ico(a.icon, Math.round(Math.min(fw, fh) * .4), a.color, 1.8)}</span>${badge}</div>`;
  }
  if (it.kind === 'module' && it.form !== 'cards') {
    return `<div class="card mtoken ${dark ? 'dark' : ''}" ${box}><span class="mt-ring"></span>${ico(it.icon, Math.round(cw * .44), 'currentColor', 2)}</div>`;
  }
  if (f === 'tile') {
    const col = it.kind === 'app' ? APP[it.app].color : it.kind === 'joker' ? '#f5b2e0' : '#e5e1e7';
    const icon = it.kind === 'app' ? APP[it.app].icon : it.kind === 'joker' ? 'joker' : it.icon;
    return `<div class="card tile ${it.kind}" ${box}>${ico(icon, Math.round(cw * .6), col)}</div>`;
  }
  if (it.kind === 'module') return `<div class="card play ${dark ? 'dark' : ''}" ${box}><div class="back"><div class="art"><span class="coin">${ico(it.icon, 16, '#232a4d', 2.2)}</span></div></div></div>`;
  if (it.kind === 'joker') return `<div class="card play joker ${dark ? 'dark' : ''}" ${box}><div class="jback"><div class="art">${ico(S.reg.actions[it.id]?.icon || 'joker', Math.round(cw * .42), '#f5b2e0', 2)}</div><span class="jk">★</span></div></div>`;
  const a = APP[it.app], [suit, red] = SUITS[a.cat] || ['♣', false], L = esc(appName(a)[0].toUpperCase());
  const art = ico(a.icon, Math.round(cw * (f === 'tarot' ? .5 : .46)), a.color, 2);
  const mode = S.armMode[it.key] === 'launch' ? `<span class="mode" title="${esc(t('arm.mode.launch'))}">${ico('plus', 10, 'currentColor', 2.6)}</span>` : '';
  return `<div class="card play ${f === 'tarot' ? 'tarot' : ''} ${dark ? 'dark' : ''}" ${box}><div class="face"><div class="fr"></div><span class="idx tl ${red ? 'red' : ''}">${L}<i>${suit}</i></span><span class="idx br ${red ? 'red' : ''}">${L}<i>${suit}</i></span><div class="art" ${f === 'tarot' ? 'style="bottom:14px"' : ''}>${art}</div>${f === 'tarot' ? `<div class="name">${esc(appName(a))}</div>` : ''}${mode}</div></div>`;
}

/* ---------- the DOM: keyed, so cards come and go with motion ---------- */
let deckSig = '';
function cardSig(it) { return JSON.stringify([it.kind, it.app, it.id, it.mod, it.form, it.of?.key, it.kind === 'folded' ? S.wm.windows[it.win]?.title : '', it.kind === 'app' ? S.armMode[it.key] : '', it.count || 0, it.kind === 'folded' ? P.stashForm : '']); }
function syncDeckDOM(L, g) {
  const el = $('#deck');
  const style = JSON.stringify([P.cardForm, P.cardFace, P.cardSize, P.lang, deckEdge(), S.reg.rev]);
  if (style !== deckSig) {
    // a change of style: rebuild at once, without arrival motion
    deckSig = style;
    for (const rec of dk.dom.values()) rec.el.remove();
    dk.dom.clear();
  }
  const want = new Set();
  for (const c of L.cards) {
    const it = c.it;
    if (it.kind === 'gap') continue;
    want.add(it.key);
    const sig = cardSig(it);
    let rec = dk.dom.get(it.key);
    if (rec && rec.sig !== sig) { rec.el.remove(); rec = null; }
    if (!rec) {
      const tmp = document.createElement('div');
      tmp.innerHTML = it.kind === 'sep' ? `<div class="sep" data-key="${it.key}"></div>` : it.kind === 'pocket' ? `<div class="pocket-empty" data-key="${it.key}"></div>` : cardHTML(it, itemDims(it, g));
      const node = tmp.firstElementChild;
      el.appendChild(node);
      rec = { el: node, sig };
      dk.dom.set(it.key, rec);
    }
  }
  for (const [key, rec] of dk.dom) if (!want.has(key)) {
    // leaving: it sinks back into the material from where it stands
    dk.dom.delete(key);
    const em = dk.em.get(key) || new Spring(1);
    dk.em.delete(key);
    rec.el.removeAttribute('data-key');
    rec.el.classList.add('leaving');
    dk.leaving.push({ el: rec.el, em, base: rec.base || '', s: rec.s || 1 });
  }
}
function placeDeck(g, L, dt = 0) {
  syncDeckDOM(L, g);
  dk.booted = true;
  const focusKey = S.focus.keyboard?.startsWith('deck:') ? S.focus.keyboard.slice(5) : null;
  L.cards.forEach((c, i) => {
    const rec = dk.dom.get(c.it.key);
    if (!rec) return;
    const e = rec.el;
    const [x, y] = toScreen(g.F, c.u, c.v);
    if (c.it.kind === 'sep') {
      const len = 30, vert = g.vert;
      e.style.width = (vert ? len : 1) + 'px'; e.style.height = (vert ? 1 : len) + 'px';
      e.style.transform = `translate(${x - (vert ? len / 2 : .5)}px,${y - (vert ? .5 : len / 2)}px) scale(${c.em})`;
      return;
    }
    const [w, h] = itemDims(c.it, g);
    if (c.it.kind === 'pocket' || c.it.kind === 'folded') { e.style.width = w + 'px'; e.style.height = h + 'px'; }
    const rot = screenRotation(g.F, c.th);
    rec.base = `translate(${x - w / 2}px,${y - h / 2}px) rotate(${rot}deg)`; rec.s = c.s;
    e.style.transform = `${rec.base} scale(${c.s})`;
    // in a pile, the later card lies on the earlier one
    // a folded card drawn out of the pocket passes in front of the lip
    e.style.zIndex = c.it.kind === 'folded' ? ((dk.lift.get(c.it.key)?.v || 0) > .02 ? 95 : 6 + i) : 5;
    // a window still folding into its card: the card shows when the flight lands
    e.style.visibility = foldFlying.has(c.it.key) ? 'hidden' : '';
    e.classList.toggle('kfocus', P.shellRing && S.focus.by !== 'ptr' && focusKey === c.it.key);
    e.classList.toggle('rec', c.it.mod === 'mic' && S.mic);
    e.classList.toggle('open', c.it.kind === 'module' && (surfaceOpen(c.it.mod) || c.it.mod === 'menu' && EXT.deck.item?.kind === 'modmenu'));
    e.classList.toggle('lifting', !!(gesture && gesture.phase === 'pressed' && gesture.source.key === c.it.key));
  });
  dk.leaving = dk.leaving.filter(Lv => {
    Lv.em.t = 0; Lv.em.step(dt, 500 * P.tempo * P.tempo, 1, P.reduced);
    if (Lv.em.v < .03) { Lv.el.remove(); return false; }
    Lv.el.style.transform = `${Lv.base} scale(${Lv.s * (.35 + .65 * Lv.em.v)})`;
    return true;
  });
  placePocket(g, L);
}

// The stash pocket: a hollow in the material (decision J8) and the lip that keeps
// the folded cards half sunk.
function placePocket(g, L) {
  const pk = $('#pocket'), lip = $('#pocketLip');
  const p = L.pocket;
  if (!p) { pk.style.display = lip.style.display = 'none'; return; }
  const box = (a, b, v0, v1) => {
    const [x0, y0] = toScreen(g.F, a, v0), [x1, y1] = toScreen(g.F, b, v1);
    return { left: Math.min(x0, x1) + 'px', top: Math.min(y0, y1) + 'px', width: Math.abs(x1 - x0) + 'px', height: Math.abs(y1 - y0) + 'px', display: 'block' };
  };
  Object.assign(pk.style, box(p.a, p.b, P.pad * .35 - L.hideOff, p.top));
  // the lip is the pocket's mouth, not a block: a thin rim the card sinks under
  // the sleeve (C): the lip grows into the envelope's front, the cards stand in it
  if (P.stashForm === 'sleeve') Object.assign(lip.style, box(p.a - 3, p.b + 3, P.pad * .35 - L.hideOff, p.lip + 2.5 - (p.lip - P.pad) * .35 * stashOpen()));
  else Object.assign(lip.style, box(p.a - 3, p.b + 3, p.lip - 2.5, p.lip + 2.5));
  // the cards are the hand's size now: only the sleeve keeps a front rim,
  // every other form would draw it across the faces
  if (P.stashForm !== 'sleeve') lip.style.display = 'none';
  lip.classList.toggle('sleeve', P.stashForm === 'sleeve');
  // the hollow's shadow falls from its far wall, whatever side the Deck is on
  const n = g.F.n;
  pk.style.setProperty('--sx', (-n[0] * 7) + 'px'); pk.style.setProperty('--sy', (-n[1] * 7) + 'px');
  lip.style.setProperty('--lx', (-n[0]) + 'px'); lip.style.setProperty('--ly', (-n[1]) + 'px');
  const hot = drag && drag.kind === 'win-move' && drag.overPocket || gesture?.target?.kind === 'deck' && gesture.target.group === 'stash';
  pk.classList.toggle('hot', !!hot);
}
