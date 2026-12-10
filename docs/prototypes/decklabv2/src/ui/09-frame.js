/* ---------- the frame loop ---------- */

let lastFrame = null, lastT = now(), clipStr = '', lastLayoutSave = 0;

function deckCentreFor(e, g, L) {
  const kind = e.kind || e.closing, half = (e.target?.span || 0) / 2;
  e.finalC = null;
  const tok = e.fromKey && L.cards.find(c => c.it.key === e.fromKey);
  if (tok && risesFromToken(e)) {
    // J6: it widens around its token, kept on screen; while it rises it is the token's column
    const lim = g.r + P.shoulder + half;
    // its place is taken once, when it opens: the token may glide under it, the panel stays
    if (e.kind && e.finalHold == null) e.finalHold = clamp(tok.u, lim, g.F.len - lim);
    e.finalC = e.kind ? e.finalHold : clamp(tok.u, lim, g.F.len - lim);
    return e.rise != null ? (e.kind ? e.finalHold : e.rise) : e.finalC;
  }
  if (kind === 'tab' || kind === 'sheet') {
    const c = e.item && L.cards.find(c => c.it.key === e.item.key);
    const cu = c ? c.u : e.c.t;
    const a = L.start + half, b = L.start + L.total - half;
    return a <= b ? clamp(cu, a, b) : L.start + L.total / 2;
  }
  const lim = g.r + P.shoulder + half;
  return clamp(L.start + L.total / 2, lim, g.F.len - lim);
}
function discardCentre(g, L) {
  const w = (EXT.discard.target?.span || 76) / 2, after = L.start + L.total + P.shoulder + 26 + w;
  if (after + w + g.r + P.shoulder < g.F.len) return after;
  return L.start - P.shoulder - 26 - w;
}

// One frame: every output draws in turn, then what is one for all.
function frame() {
  const t0 = now(), dt = Math.min(.1, (t0 - lastT) / 1000);
  lastT = t0;
  syncOutputs();
  for (const o of OUTS) { useOutput(o); frameOutput(t0, dt); }
  useOutput(FOCUSED);
  // layout memory: persist a changed arrangement at most twice a second
  if (t0 - lastLayoutSave > 500) { lastLayoutSave = t0; layoutMemoryTick(); }
  checksFrame(t0);
  requestAnimationFrame(frame);
}

function frameOutput(t0, dt) {
  barRevealFrame(dt, t0);
  const g = frameGeo(), k = 260 * P.tempo * P.tempo;
  windowsFrame(dt);
  renderBar();
  logoFrame(dt);
  gestureTick();

  // hover over the Deck: wave, name tab, hiding
  let h = null;
  if (pointer && lastFrame) h = hitDeck(lastFrame.g, lastFrame.L, lastFrame.prof, pointer[0], pointer[1]);
  const deckBusy = EXT.deck.kind && EXT.deck.kind !== 'tab';
  const grabbing = gesture && gesture.phase !== 'pressed';
  if (h && h.over && !deckBusy && !grabbing) { dk.amt.t = 1; dk.pu = h.u; } else dk.amt.t = 0;
  dk.hoverKey = h && h.over && !grabbing ? h.item?.key ?? null : null;
  // module tokens fan out when approached, used, or reached by the keyboard
  const kbKey = S.focus.keyboard?.startsWith('deck:') ? S.focus.keyboard.slice(5) : '';
  dk.modSpread.t = (h && h.over && h.item?.group === 'modules') || PANELS.some(surfaceOpen) || kbKey.startsWith('mod:') || gesture?.source.item?.kind === 'module' ? 1 : 0;
  dk.stashSpread.t = (h && (h.inPocket || h.item?.group === 'stash')) || kbKey.startsWith('stash:') || gesture?.source.group === 'stash' ? 1 : 0;
  dk.modSpread.step(dt, k, .8, P.reduced); dk.stashSpread.step(dt, k, .8, P.reduced);
  if (!deckBusy && !grabbing) {
    if (h && h.over && h.item && dk.hide.v < .2) {
      if (EXT.deck.kind !== 'tab' || EXT.deck.item.key !== h.item.key) openSurface('tab', { key: h.item.key, label: itemLabel(h.item) });
    }
  }
  if (P.hides) {
    const atEdge = h && h.edge && lastFrame && h.u >= lastFrame.L.start - 40 && h.u <= lastFrame.L.start + lastFrame.L.total + 40;
    const keep = deckBusy || grabbing || (h && (h.over || h.block)) || (S.focus.keyboard?.startsWith('deck:') && S.focus.by === 'kb');
    if (atEdge || keep) { dk.hide.t = 0; dk.leaveAt = t0 + 500; } else if (t0 > (dk.leaveAt || 0)) dk.hide.t = 1;
  } else dk.hide.t = 0;

  // close policies: what counts as "hovering" each slot
  const inRect = r => pointer && r && contains(r, pointer[0], pointer[1]);
  const deckHover = !!(h && (h.over || h.block)) || inRect(EXT.deck.rect);
  policyFrame('deck', EXT.deck.kind === 'tab' ? !!(h && h.over && h.item && h.item.key === EXT.deck.item.key) : deckHover);
  const anchorEl = EXT.bar.anchorSel ? $('#bar ' + EXT.bar.anchorSel) : null;
  if (anchorEl && EXT.bar.kind) EXT.bar.anchor = barAnchor(anchorEl);
  policyFrame('bar', inRect(EXT.bar.rect) || (anchorEl && inRect(inflate(elRect(anchorEl), 4))));

  risePhase(EXT.deck);
  dk.amt.step(dt, k, .92, P.reduced);
  dk.hide.step(dt, k * .5, .92, P.reduced);
  for (const e of Object.values(EXT)) {
    const kk = e.slot === 'discard' ? k * 1.6 : k;
    e.span.step(dt, kk, .92, P.reduced); e.ext.step(dt, kk, .92, P.reduced); e.c.step(dt, kk, .92, P.reduced);
  }

  // the Deck and its material
  const L = deckLayout(g, dt);
  const blocks = [];
  const bd = surfaceBlock('deck', deckCentreFor(EXT.deck, g, L)); if (bd) blocks.push(bd);
  const bx = surfaceBlock('discard', discardCentre(g, L)); if (bx) blocks.push(bx);
  const prof = deckMaterial(g, L, blocks);
  // the Bar's popovers, on the Bar's side of the hole
  const be = EXT.bar, bspan = (be.target?.span || 0) / 2, blen = g.BF.len;
  // a popover whose anchor sits near an end of the Bar fuses with that corner: it
  // starts at the frame's other side, square, without rounding or fillet there
  const want = be.anchor ?? 0;
  let banchor = clamp(want, g.r + P.shoulder + bspan, blen - g.r - P.shoulder - bspan), flush = 0;
  if (P.cornerSnap && be.target && want - bspan < g.r + P.cornerSnapPx) { flush = -1; banchor = bspan; }
  else if (P.cornerSnap && be.target && want + bspan > blen - g.r - P.cornerSnapPx) { flush = 1; banchor = blen - bspan; }
  const bb = surfaceBlock('bar', banchor);
  let barProf = null;
  if (bb) {
    const vis = { ...bb, top: bb.ext }, mat = { ...vis };
    if (flush < 0) mat.a = -(bb.rc + bb.rf + 4);
    if (flush > 0) mat.b = blen + bb.rc + bb.rf + 4;
    barProf = blocksProfile([mat]);
    barProf.flushA = flush < 0 ? bb.ext : 0; barProf.flushB = flush > 0 ? bb.ext : 0;
    barProf.blocks = [vis];
  }
  be.flush = flush;
  lastFrame = { g, L, prof };

  // one material, cut from the screen
  const profiles = { [g.de]: prof };
  if (barProf) profiles[P.barEdge] = barProf;
  const pts = holePoints(g.R, g.r, profiles);
  const d = materialPath(W, H, pts);
  if (d !== clipStr) {
    clipStr = d;
    $('#shell').style.clipPath = `path(evenodd,"${d}")`;
    $('#edgePath').setAttribute('d', holeOutline(pts));
  }
  placeDeck(g, L, dt);
  // the cards' exposed tops: a Deck surface must sit above them
  const deckClear = Math.max(0, ...L.cards.filter(c => c.it.kind !== 'sep' && c.it.kind !== 'gap').map(c => c.v + c.b)) + P.margin;
  placeSurface('deck', g.F, prof.blocks.find(b => b.slot === 'deck'), g.de, deckClear);
  placeSurface('discard', g.F, prof.blocks.find(b => b.slot === 'discard'), g.de);
  placeSurface('bar', g.BF, barProf ? barProf.blocks[0] : null, P.barEdge);
  heldFrame(dt);
  winHoldTick();
  motionFrame();
  // notifications show on the focused output
  if (OUT === FOCUSED) renderToasts(); else if ($('#toasts').firstChild) $('#toasts').replaceChildren();
  guidesFrame(g, L, prof);
  if (OUT === FOCUSED && Math.floor(t0 / 250) !== Math.floor((t0 - dt * 1000) / 250)) readout(g, L);
}

function guidesFrame(g, L, prof) {
  const el = $('#guides');
  let s = '';
  if (P.heat) {
    // the margin, measured: every contour point coloured by its distance to the nearest card
    const cards = prof.solid;
    let worst = Infinity;
    for (let u = prof.deckLo - P.shoulder; u <= prof.deckHi + P.shoulder; u += 3) {
      const v = prof.H(u);
      let dmin = Infinity;
      for (const c of cards) dmin = Math.min(dmin, cardDistance(c, u, v));
      if (!isFinite(dmin)) continue;
      worst = Math.min(worst, dmin);
      const ok = dmin >= P.margin - .05, near = dmin < P.margin + 6;
      const [x, y] = toScreen(g.F, u, v);
      s += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="2.2" fill="${!ok ? '#ff5a5a' : near ? '#ffd166' : '#5ad19a'}"/>`;
    }
    s += `<text x="${g.R.x0 + 30}" y="${g.R.y0 + 40}" fill="#fff" font-size="16" font-family="IBM Plex Mono,monospace">${esc(t('heat.min', { d: isFinite(worst) ? worst.toFixed(2) : '—', m: P.margin }))}</text>`;
  }
  if (P.guides) {
    const R = g.R;
    s += `<rect x="${R.x0}" y="${R.y0}" width="${R.x1 - R.x0}" height="${R.y1 - R.y0}" fill="none" stroke="#63bfff" stroke-dasharray="6 6"/>`;
    const a = winArea();
    s += `<rect x="${a.x + P.gapsOut}" y="${a.y + P.gapsOut}" width="${a.w - 2 * P.gapsOut}" height="${a.h - 2 * P.gapsOut}" fill="none" stroke="#5ad19a" stroke-dasharray="3 5"/>`;
    for (const c of prof.solid) {
      const pts = [];
      for (let i = 0; i <= 32; i++) {
        const an = i / 32 * Math.PI * 2, ca = Math.cos(an), sa = Math.sin(an);
        // the inflated outline, sampled
        let lo = 0, hi = c.a + c.b + P.margin * 2;
        for (let it = 0; it < 18; it++) { const mid = (lo + hi) / 2; if (cardDistance(c, c.u + ca * mid, c.v + sa * mid) < P.margin) lo = mid; else hi = mid; }
        const [x, y] = toScreen(g.F, c.u + ca * lo, c.v + sa * lo);
        pts.push(`${x.toFixed(1)},${y.toFixed(1)}`);
      }
      s += `<polygon points="${pts.join(' ')}" fill="none" stroke="#ff9a57" stroke-opacity=".6"/>`;
    }
  }
  if (P.graph) {
    // the focus graph: from the keyboard node, where each arrow leads
    const nodes = focusNodes(), from = currentNodeId(), n0 = nodes.find(n => n.id === from);
    for (const n of nodes) s += `<rect x="${n.rect.x}" y="${n.rect.y}" width="${n.rect.w}" height="${n.rect.h}" fill="none" stroke="#8bdde7" stroke-opacity=".35"/>`;
    if (n0) for (const dd of ['l', 'r', 'u', 'd']) {
      const to = nodes.find(n => n.id === neighbour(nodes, from, dd));
      if (!to) continue;
      const c0 = [n0.rect.x + n0.rect.w / 2, n0.rect.y + n0.rect.h / 2], c1 = [to.rect.x + to.rect.w / 2, to.rect.y + to.rect.h / 2];
      s += `<line x1="${c0[0]}" y1="${c0[1]}" x2="${c1[0]}" y2="${c1[1]}" stroke="#8bdde7" stroke-width="3" marker-end="url(#arr)"/><text x="${(c0[0] + c1[0]) / 2 + 6}" y="${(c0[1] + c1[1]) / 2 - 6}" fill="#8bdde7" font-size="14">${{ l: '←', r: '→', u: '↑', d: '↓' }[dd]}</text>`;
    }
  }
  el.innerHTML = `<defs><marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="#8bdde7"/></marker></defs>` + s;
}

function readout(g, L) {
  const ins = frameGeo(true).ins, k = S.focus.keyboard || '—';
  $('#readout').textContent = `reserved [${ins.left},${ins.top},${ins.right},${ins.bottom}] · ${P.layout} · ${OUTS.length > 1 ? OUT.id + ' ' : ''}ws ${S.wm.special ? 'S' : S.wm.active} · ${t('ro.kb')} ${k} · ${t('ro.gesture')} ${gesture ? gesture.phase : '—'}`;
}
