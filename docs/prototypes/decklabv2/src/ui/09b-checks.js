/* ---------- live checks ----------
   The lab checks its own promises while you use it: each row is measured from the
   running state, not assumed. The QA script reads the same rows (decklab.checks()). */

let lastLanding = null; // { via, preview, landed, ok }
function recordLanding(via, preview, id, ws) {
  const landed = layoutWorkspace(S.wm, ws, winArea())[id] || null;
  const same = (a, b) => a && b && ['x', 'y', 'w', 'h'].every(k => Math.abs(a[k] - b[k]) < .5);
  lastLanding = { via, preview, landed, ok: !!same(preview, landed) };
}

function keyboardNodeExists(k) {
  if (!k) return true;
  if (k.startsWith('win:')) return !!S.wm.windows[k.slice(4)];
  if (k.startsWith('surf:')) return !!$(`#screen [data-fk="${CSS.escape(k.slice(5))}"]`);
  if (k.startsWith('deck:')) return !!lastFrame?.L.items.find(i => i.key === k.slice(5));
  if (k.startsWith('bar:ws:')) return !!$(`#bar [data-ws="${k.slice(7)}"]`);
  if (k.startsWith('bar:')) return !!$(`#bar [data-fk="${CSS.escape(k)}"]`);
  return false;
}

function runChecks() {
  const out = [], add = (id, ok, detail = '', warn = false) => out.push({ id, ok, warn: !ok && warn, detail });
  const f = lastFrame;
  // 1. the material keeps the margin around every card
  if (f) {
    let worst = Infinity;
    for (let u = f.prof.deckLo - P.shoulder; u <= f.prof.deckHi + P.shoulder; u += 2) {
      const v = f.prof.H(u);
      for (const c of f.prof.solid) worst = Math.min(worst, cardDistance(c, u, v));
    }
    add('margin', !(worst < P.margin - .05), isFinite(worst) ? `${worst.toFixed(2)} ≥ ${P.margin}` : '—');
  }
  // 2. Hyprland's invariants: tiles, groups, floating, focus
  const errs = checkInvariants(S.wm, winArea());
  add('wm', !errs.length, errs.length ? errs.slice(0, 2).join(' · ') : t('chk.wmOk', { n: Object.keys(S.wm.windows).length }));
  // 3. the focused window is visible on an output (the cursor may rest on another)
  const fw = S.wm.focus ? S.wm.windows[S.wm.focus] : null;
  const shownOn = o => (o === OUT ? currentWs(S.wm) : o.ws.special ? SPECIAL : o.ws.active);
  const visible = fw ? (OUTS.some(o => shownOn(o) === fw.ws) || fw.pinned) && (!fw.group || S.wm.groups[fw.group].members[S.wm.groups[fw.group].active] === fw.id) : true;
  add('focusVisible', visible, fw ? `${fw.id} · ${fw.app}` : t('chk.noFocus'));
  // 4. the keyboard sits on something that exists
  add('keyboardNode', keyboardNodeExists(S.focus.keyboard), `${S.focus.keyboard || '—'} · ${t('chk.by.' + (S.focus.by || 'ptr'))}`);
  // 5. every window of this workspace can be reached with the arrows
  const nodes = focusNodes(), wins = nodes.filter(n => n.kind === 'window').map(n => n.id);
  if (wins.length) {
    const start = wins.includes(currentNodeId()) ? currentNodeId() : wins[0], seen = new Set([start]), q = [start];
    while (q.length) { const n = q.shift(); for (const d of ['l', 'r', 'u', 'd']) { const m = neighbour(nodes, n, d); if (m && !seen.has(m)) { seen.add(m); q.push(m); } } }
    const lost = wins.filter(w => !seen.has(w));
    // As in Hyprland, movefocus walks windows that sit side by side: a window
    // that overlaps another (a float over a tile) is reached by click or by
    // cyclenext. That is a warning; a lost window clear of every other is a fault.
    const rectOf = id => nodes.find(n => n.id === id).rect;
    const overlaps = (a, b) => Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x) > 1 && Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y) > 1;
    const real = lost.filter(id => !wins.some(o => o !== id && overlaps(rectOf(o), rectOf(id))));
    add('reach', !lost.length, real.length ? real.join(', ') : lost.length ? t('chk.reachStacked', { ids: lost.join(', ') }) : t('chk.reachOk', { n: wins.length }), !real.length);
  }
  // 6. the last drop landed where its preview said
  add('landing', !lastLanding || lastLanding.ok, lastLanding ? `${lastLanding.via} · ${lastLanding.ok ? '=' : '≠'}` : t('chk.noDrop'));
  // 7. the Gnosix block is intact and says what the options say
  const blk = readBlock(S.conf);
  add('block', blk.found && blk.intact, blk.found ? `rev ${blk.rev} · ${blk.intact ? 'sha256 ✓' : t('chk.handEdited')}` : t('chk.noBlock'));
  const inSync = JSON.stringify(S.reg.config || []) === JSON.stringify(wmConfigLines()) && (!blk.found || blk.body.startsWith((S.reg.config || []).join('\n')) || !blk.intact);
  add('config', inSync, inSync ? t('chk.configOk', { n: (S.reg.config || []).length }) : t('chk.configPending'), true);
  // 8. a Bar popover fused with a corner reaches the frame's edge
  if (EXT.bar.kind && EXT.bar.flush && EXT.bar.rect && f) {
    const R = f.g.R, r = EXT.bar.rect, vert = P.barEdge === 'left' || P.barEdge === 'right';
    const edge = EXT.bar.flush < 0 ? (vert ? Math.abs(r.y - R.y0) : Math.abs(r.x - R.x0)) : (vert ? Math.abs(r.y + r.h - R.y1) : Math.abs(r.x + r.w - R.x1));
    add('corner', edge < 1 || EXT.bar.ext.v < .98, `${edge.toFixed(1)} px`);
  }
  // 9. every text on screen has its key in both languages
  add('i18n', !I18N_MISS.size, I18N_MISS.size ? [...I18N_MISS].slice(0, 3).join(', ') : 'fr · en');
  return out;
}

let checksAt = 0;
function checksFrame(t0) {
  if (t0 - checksAt < 500) return;
  checksAt = t0;
  const el = $('#checks');
  if (!el || !el.open) return;
  const rows = runChecks();
  const bad = rows.filter(r => !r.ok && !r.warn).length;
  el.querySelector('summary').textContent = `${t('chk.title')} · ${bad ? t('chk.bad', { n: bad }) : t('chk.allOk')}`;
  el.querySelector('div').innerHTML = rows.map(r => `<div class="chk ${r.ok ? 'ok' : r.warn ? 'warn' : 'bad'}"><b>${r.ok ? '✓' : r.warn ? '…' : '✗'}</b><span>${esc(t('chk.' + r.id))}</span><small>${esc(r.detail)}</small></div>`).join('');
}
