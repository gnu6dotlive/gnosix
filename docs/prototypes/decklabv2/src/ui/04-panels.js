/* ---------- panels: AppStack, Controls, Settings ---------- */

const seg = (k, opts, cur = P[k], attr = 'data-p') => `<div class="seg">${opts.map(([v, l]) => `<button ${attr}="${k}" data-v="${v}" class="${String(cur) === String(v) ? 'on' : ''}">${esc(l)}</button>`).join('')}</div>`;
const sw = (k, on, attr = 'data-p') => `<button class="sw ${on ? 'on' : ''}" ${attr}="${k}" data-toggle="1" role="switch" aria-checked="${on}"></button>`;
const rng = (k, min, max, step, unit = '') => `<span class="rng"><input type="range" data-p="${k}" min="${min}" max="${max}" step="${step}" value="${P[k]}"><output>${P[k]}${unit}</output></span>`;
const srow = (label, ctl, hint = '') => `<div class="srow"><span>${esc(label)}${hint ? `<small>${esc(hint)}</small>` : ''}</span>${ctl}</div>`;

/* ---------- AppStack ---------- */
function appstackList() {
  const q = S.query.trim().toLowerCase();
  const match = name => !q || name.toLowerCase().includes(q);
  const apps = APPS.filter(a => !(S.hiddenApps || []).includes(a.id));
  const jokers = Object.entries(S.reg.actions).filter(([, a]) => a.kind === 'macro').map(([id]) => id);
  const count = c => c === 'jokers' ? jokers.filter(id => match(macroName(id))).length
    : apps.filter(a => (c === 'all' || a.cat === c) && match(appName(a))).length;
  let list;
  if (S.cat === 'jokers') list = jokers.filter(id => match(macroName(id))).map(id => ({ key: 'joker:' + id, kind: 'joker', id }));
  else list = apps.filter(a => (S.cat === 'all' || a.cat === S.cat) && match(appName(a))).map(a => ({ key: a.id, kind: 'app', id: a.id, app: a.id }));
  return { list, count, q };
}
function appstackHTML() {
  const { list, count, q } = appstackList();
  const cats = ['all', ...CATEGORIES, 'jokers'];
  const [cw, ch] = cardDims();
  const held = gesture && gesture.source.pile === 'appstack' && gesture.phase !== 'pressed' ? gesture.source.key : null;
  const dropping = gesture && gesture.phase === 'grabbed' && gesture.target?.kind === 'appstack';
  return `<div class="panel ${dropping ? 'dropping' : ''}">
    <div class="ph"><input type="search" id="asq" data-fk="as:search" placeholder="${esc(t('as.search'))}" value="${esc(S.query)}" autocomplete="off"><kbd>${esc(chordText('appstack.toggle'))}</kbd></div>
    <div class="as"><div class="rail">${cats.map(c => `<button data-cat="${c}" data-fk="as:cat:${c}" class="${c === S.cat ? 'on' : ''} ${count(c) ? '' : 'empty'}"><span>${c === 'jokers' ? '★ ' : c === 'all' ? '' : SUITS[c][0] + ' '}${esc(t('cat.' + c))}</span><span>${q ? count(c) : ''}</span></button>`).join('')}</div>
    <div class="cgrid" data-scroll="as" style="grid-template-columns:repeat(auto-fill,minmax(${cw + 34}px,1fr))">${list.map(it => {
      const name = it.kind === 'joker' ? macroName(it.id) : appName(APP[it.app]);
      // what is armed in the hand, nothing about what runs: the Deck is a curated hand, not a task list
      const armed = isArmed(it.key);
      return `<div class="acard ${held === it.key ? 'held' : ''}" data-as="${esc(it.key)}" data-fk="as:${esc(it.key)}" title="${esc(name)}"><div class="slot" style="width:${cw}px;height:${ch}px">${cardHTML(it, [cw, ch])}</div><small>${esc(name)}</small><span class="marks">${armed ? `<span class="armed" title="${esc(t('arm.isArmed'))}">${ico('cards', 11)}</span>` : ''}</span></div>`;
    }).join('') || `<p class="empty-note">${esc(t('as.none'))}</p>`}</div></div>
    <div class="foot">${esc(t('as.hint'))}</div></div>`;
}
function wireAppstack(root) {
  const inp = root.querySelector('#asq');
  inp.oninput = () => { S.query = inp.value; const f = appstackList().list[0]; renderSurface('deck'); };
  inp.onkeydown = ev => {
    if (ev.key === 'Enter') { const f = appstackList().list[0]; if (f) { ev.preventDefault(); activateCardItem(f, 'appstack'); } }
  };
  root.querySelectorAll('[data-cat]').forEach(b => b.onclick = () => { S.cat = b.dataset.cat; renderSurface('deck'); });
  root.querySelectorAll('[data-as]').forEach(el => el.addEventListener('pointerdown', ev => {
    if (ev.button !== 0) return;
    const key = el.dataset.as;
    const it = key.startsWith('joker:') ? { key, kind: 'joker', id: key.slice(6) } : { key, kind: 'app', id: key, app: key };
    startGesture({ pile: 'appstack', key, item: it, el: el.querySelector('.card') }, ev);
  }));
}

/* ---------- Controls (the control manager) ---------- */
const CTL_TABS = ['binds', 'macros', 'commands', 'cards', 'hyprland'];
function actionLabel(id) {
  const a = S.reg.actions[id];
  if (!a) return id;
  if (a.name) return a.name;
  if (a.kind === 'adopted') return `${a.dispatcher} ${a.arg}`.trim();
  const m = id.match(/^wm\.(ws|movetows)\.(\d+)$/);
  if (m) return t('act.wm.' + m[1], { n: m[2] });
  const d = id.match(/^wm\.(focus|move)\.([lrud])$/);
  if (d) return t('act.wm.' + d[1], { d: t('dir.' + d[2]) });
  const gi = id.match(/^wm\.group\.into\.([lrud])$/);
  if (gi) return t('act.wm.group.into', { d: t('dir.' + gi[1]) });
  if (a.kind === 'launch') return t('act.launch', { app: appName(APP[a.app]) });
  return t('act.' + id);
}
function macroName(id) { return S.reg.actions[id]?.name || id; }
function chordText(action) {
  const b = S.reg.binds.find(x => x.action === action);
  return b ? chordLabel(b.mods, b.key).replace('SUPER', 'Super') : '—';
}
function liveBinds() { return parseBinds(S.conf); }

function controlsHTML() {
  const tab = S.controlsTab;
  const blk = readBlock(S.conf);
  const drift = blk.found && !blk.intact;
  const rows = classify(S.reg, liveBinds());
  const issues = rows.filter(r => r.state === 'conflict' || r.state === 'missing').length + (drift ? 1 : 0);
  const tabs = CTL_TABS.map(k => `<button data-ctab="${k}" data-fk="ctl:tab:${k}" class="${k === tab ? 'on' : ''}">${esc(t('ctl.' + k))}${k === 'hyprland' && issues ? `<b class="badge">${issues}</b>` : ''}</button>`).join('');
  let body = '';
  if (tab === 'binds') body = bindsHTML(rows);
  if (tab === 'macros') body = macrosHTML();
  if (tab === 'commands') body = commandsHTML();
  if (tab === 'cards') body = cardsMgrHTML();
  if (tab === 'hyprland') body = hyprHTML(rows, blk);
  return `<div class="panel ctlp"><div class="ph"><h3>${ico('adjustments-horizontal', 18)} ${esc(t('ctl.title'))}</h3><div class="tabs">${tabs}</div></div><div class="cbody" data-scroll="ctl-${tab}">${body}</div></div>`;
}

function bindsHTML(rows) {
  const filter = (S.bindFilter || '').toLowerCase();
  const live = liveBinds();
  const groups = {};
  S.reg.binds.forEach((b, i) => {
    const label = actionLabel(b.action);
    if (filter && !label.toLowerCase().includes(filter) && !b.action.includes(filter) && !chordLabel(b.mods, b.key).toLowerCase().includes(filter)) return;
    const g = S.reg.actions[b.action]?.group || 'adopted';
    (groups[g] ||= []).push([b, i, label]);
  });
  const stateOf = b => rows.find(r => r.bind === b)?.state || 'missing';
  const rec = S.recording;
  const out = Object.entries(groups).map(([g, list]) => `<section><h4>${esc(t('grp.' + g))}</h4>${list.map(([b, i, label]) => {
    const st = stateOf(b);
    const conf = conflictsFor(S.reg, live, b.mods, b.key, b);
    const recording = rec && rec.index === i;
    return `<div class="brow ${recording ? 'rec' : ''}"><span class="bl">${esc(label)}<small>${esc(b.action)}</small></span>
      <button class="chord" data-rec="${i}" data-fk="ctl:bind:${i}">${recording ? esc(t('ctl.press')) : kbdHTML(b.mods, b.key)}</button>
      <span class="st st-${st}" title="${esc(t('st.' + st + '.hint'))}">${esc(t('st.' + st))}</span>
      ${conf.length ? `<span class="warn" title="${esc(conf.map(c => c.by + ': ' + c.action).join('\n'))}">${ico('alert-triangle', 14)}</span>` : '<span></span>'}
      <button class="ib" data-unbind="${i}" title="${esc(t('ctl.unbind'))}">${ico('x', 14)}</button></div>`;
  }).join('')}</section>`).join('');
  const acts = Object.keys(S.reg.actions).filter(id => S.reg.actions[id].kind !== 'adopted');
  return `<div class="bar2"><input type="search" id="bindq" data-fk="ctl:filter" placeholder="${esc(t('ctl.filter'))}" value="${esc(S.bindFilter || '')}">
    <select id="newBindAct">${acts.map(id => `<option value="${id}">${esc(actionLabel(id))}</option>`).join('')}</select>
    <button class="btn" id="newBind">${ico('plus', 14)} ${esc(t('ctl.addBind'))}</button></div>
    ${rec ? `<p class="recnote">${esc(t('ctl.recording', { mod: P.labMod }))}${rec.conflicts?.length ? ` — <b>${esc(t('ctl.conflict'))}</b> ${esc(rec.conflicts.map(c => c.by + ': ' + c.action).join(', '))}` : ''}</p>` : ''}
    ${out}<p class="note">${esc(t('ctl.bindsNote', { mod: P.labMod }))}</p>`;
}
const kbdHTML = (mods, key) => [...['SUPER', 'CTRL', 'ALT', 'SHIFT'].filter(m => mods.includes(m)).map(m => m === 'SUPER' ? 'Super' : m[0] + m.slice(1).toLowerCase()), key].map(k => `<kbd>${esc(k)}</kbd>`).join('');

function macrosHTML() {
  const macros = Object.entries(S.reg.actions).filter(([, a]) => a.kind === 'macro');
  const acts = Object.keys(S.reg.actions).filter(id => S.reg.actions[id].kind !== 'macro');
  return `${macros.map(([id, m]) => {
    const pinned = isArmed('joker:' + id);
    return `<div class="macro ${S.editMacro === id ? 'hl' : ''}"><div class="mh"><span class="jicon">${ico(m.icon || 'joker', 18, '#f5b2e0')}</span>
      <input class="mname" data-mname="${id}" value="${esc(m.name)}" aria-label="${esc(t('mac.name'))}">
      <button class="btn" data-mrun="${id}" data-fk="ctl:mrun:${id}">${ico('player-play', 14)} ${esc(t('mac.run'))}</button>
      <span class="lbl">${esc(t('mac.joker'))}</span>${sw(id, pinned, 'data-mjoker')}
      <button class="ib" data-mdel="${id}" title="${esc(t('mac.delete'))}">${ico('trash', 14)}</button></div>
      <div class="steps">${m.steps.map((s, i) => `<span class="chip">${i + 1}. ${esc(actionLabel(s))}<button data-mstepdel="${id}:${i}" aria-label="×">×</button></span>`).join('<span class="arrow">→</span>')}
      <select data-mstepadd="${id}"><option value="">${esc(t('mac.addStep'))}</option>${acts.map(a => `<option value="${a}">${esc(actionLabel(a))}</option>`).join('')}</select></div>
      <small class="note">${esc(t('mac.bind'))} ${kbdOr(id)} · ${esc(t('mac.dropNote'))}</small></div>`;
  }).join('')}<button class="btn" id="newMacro">${ico('plus', 14)} ${esc(t('mac.new'))}</button>`;
}
const kbdOr = id => { const b = S.reg.binds.find(x => x.action === id); return b ? kbdHTML(b.mods, b.key) : `<em>${esc(t('ctl.none'))}</em>`; };

function commandsHTML() {
  const cmds = Object.entries(S.reg.actions).filter(([, a]) => a.kind === 'command');
  return `<p class="note">${esc(t('cmd.note'))}</p>${cmds.map(([id, c]) => `<div class="cmd"><input class="mname" data-cname="${id}" value="${esc(c.name || id)}">
    <input class="mono" data-ccmd="${id}" value="${esc(c.cmd)}" spellcheck="false"><span>${kbdOr(id)}</span>
    <button class="btn" data-crun="${id}">${ico('terminal', 14)} ${esc(t('cmd.run'))}</button><button class="ib" data-cdel="${id}">${ico('trash', 14)}</button></div>`).join('')}
    <button class="btn" id="newCmd">${ico('plus', 14)} ${esc(t('cmd.new'))}</button>
    <h4>${esc(t('cmd.launchers'))}</h4>${Object.entries(S.reg.actions).filter(([, a]) => a.kind === 'launch').map(([id, a]) => `<div class="cmd"><span class="bl">${esc(actionLabel(id))}</span><input class="mono" data-ccmd="${id}" value="${esc(a.cmd)}"><span>${kbdOr(id)}</span><span></span><span></span></div>`).join('')}`;
}

function cardsMgrHTML() {
  // the hand: order, the click mode of each armed card (J1), disarm
  const deck = handView().map((k, i) => {
    const joker = k.startsWith('joker:'), name = joker ? '★ ' + macroName(k.slice(6)) : appName(APP[k]);
    const mode = joker ? '' : seg(k, [['join', t('arm.mode.join.short')], ['launch', t('arm.mode.launch.short')]], S.armMode[k] || 'join', 'data-amode');
    const ci = S.hand.indexOf(k), li = handLocalList().indexOf(k);
    const up = ci > 0 || li > 0, down = (ci >= 0 && ci < S.hand.length - 1) || (li >= 0 && li < handLocalList().length - 1);
    const scope = li >= 0 ? ` <span class="note">${esc(t('arm.onThisScreen'))}</span>` : '';
    return `<div class="drow hand"><span>${i + 1}</span><span class="bl">${esc(name)}${scope}</span>${mode || '<span></span>'}<button class="ib" data-dup="${i}" ${up ? '' : 'disabled'}>↑</button><button class="ib" data-ddown="${i}" ${down ? '' : 'disabled'}>↓</button><button class="ib" data-dunpin="${i}" title="${esc(t('arm.disarm'))}">${ico('arrow-down-to-arc', 14)}</button></div>`;
  }).join('');
  const hidden = S.hiddenApps || [];
  return `<div class="cols"><div><h4>${esc(t('cards.deck'))}</h4>${deck}<p class="note">${esc(t('cards.deckNote'))}</p>
    <h4>${esc(t('cards.modules'))}</h4>${S.modules.map((k, i) => `<div class="drow"><span>${i + 1}</span><span class="bl">${esc(t('mod.' + k.slice(4)))}</span><button class="ib" data-mup="${i}" ${i ? '' : 'disabled'}>↑</button><button class="ib" data-mdown="${i}" ${i < S.modules.length - 1 ? '' : 'disabled'}>↓</button><span></span></div>`).join('')}</div>
    <div><h4>${esc(t('cards.gesture'))}</h4>
    ${srow(t('p.holdMs'), rng('holdMs', 80, 600, 10, ' ms'))}
    ${srow(t('p.breakout'), rng('breakout', 20, 160, 5, ' px'))}
    ${srow(t('p.discardDwellMs'), rng('discardDwellMs', 200, 2000, 50, ' ms'))}
    ${srow(t('p.asCloseOnLaunch'), sw('asCloseOnLaunch', P.asCloseOnLaunch !== false))}
    ${srow(t('p.closeOnGrab'), sw('closeOnGrab', P.closeOnGrab !== false), t('p.closeOnGrab.hint'))}
    <h4>${esc(t('cards.appstack'))}</h4><div class="hidden-apps">${APPS.map(a => `<label><input type="checkbox" data-hide="${a.id}" ${hidden.includes(a.id) ? '' : 'checked'}> ${esc(appName(a))}</label>`).join('')}</div></div></div>`;
}

function hyprHTML(rows, blk) {
  const drift = blk.found && !blk.intact;
  const edits = drift ? handEdits(S.reg, S.conf) : [];
  const counts = {};
  rows.forEach(r => counts[r.state] = (counts[r.state] || 0) + 1);
  const shown = rows.filter(r => r.state !== 'owned');
  const fmt = l => `${modsOf(l.modmask).join(' ')}${l.modmask ? ', ' : ', '}${l.key} → ${l.dispatcher} ${l.arg}`;
  return `<div class="hy">
    <div class="hstat ${drift ? 'bad' : blk.found ? 'good' : 'bad'}">${ico(drift ? 'alert-triangle' : 'signature', 18)}
      <span>${esc(blk.found ? (drift ? t('hy.edited') : t('hy.intact', { rev: blk.rev })) : t('hy.absent'))}<small class="mono">sha256 ${esc((blk.sig || '').slice(0, 16))}…</small></span>
      ${drift ? `<button class="btn" id="hyImport">${ico('file-import', 14)} ${esc(t('hy.import'))}</button><button class="btn warnb" id="hyOverwrite">${esc(t('hy.overwrite'))}</button>` : `<button class="btn" id="hyHand">${ico('edit', 14)} ${esc(t('hy.simulate'))}</button>`}
      <button class="btn" id="hyApply" ${drift ? 'disabled' : ''}>${ico('upload', 14)} ${esc(t('hy.apply'))}</button></div>
    ${drift ? `<div class="edits">${edits.map(e => `<div class="${e.change}"><b>${e.change === 'added' ? '+' : '−'}</b> <code>${esc(e.line)}</code></div>`).join('')}</div>` : ''}
    <div class="counts">${['owned', 'adopted', 'external', 'conflict', 'missing'].map(s => `<span class="st st-${s}">${esc(t('st.' + s))} ${counts[s] || 0}</span>`).join('')}</div>
    <table><tbody>${shown.map((r, i) => `<tr><td><span class="st st-${r.state}">${esc(t('st.' + r.state))}</span></td><td class="mono">${esc(r.live ? fmt(r.live) : bindLine(S.reg, r.bind))}</td><td>${r.bind ? esc(actionLabel(r.bind.action)) : ''}</td><td class="acts">${
      r.state === 'external' ? `<button class="btn" data-adopt="${i}">${esc(t('hy.adopt'))}</button><button class="btn" data-leave="${i}">${esc(t('hy.leave'))}</button>`
      : r.state === 'conflict' ? `<button class="btn" data-adopt="${i}">${esc(t('hy.keepTheirs'))}</button><button class="btn" data-replace="${i}">${esc(t('hy.replace'))}</button><button class="btn" data-release="${i}">${esc(t('hy.release'))}</button>`
      : r.state === 'missing' ? `<button class="btn" data-hyapply="1">${esc(t('hy.reapply'))}</button>` : ''}</td></tr>`).join('')}</tbody></table>
    <details><summary>${esc(t('hy.files'))}</summary><pre class="conf">${confHTML()}</pre></details>
    <h4>${esc(t('hy.receipts'))}</h4><div class="receipts">${S.receipts.slice(0, 6).map(r => `<div><span class="mono">${esc(r.at)}</span> ${esc(r.text)}</div>`).join('') || `<em>${esc(t('ctl.none'))}</em>`}</div>
    <p class="note">${esc(t('hy.note'))}</p></div>`;
}
function confHTML() {
  return esc(S.conf).replace(/(# gnosix:begin[\s\S]*?# gnosix:end)/, '<span class="blk">$1</span>');
}

// Apply: hot (hyprctl keyword) + persistent (file) + read-back + receipt (drift step 5).
function applyControls(reason) {
  const blk = readBlock(S.conf);
  if (blk.found && !blk.intact) { notify(null, t('hy.blocked'), t('hy.blockedBody'), 'alert-triangle'); return false; }
  S.reg.rev++;
  S.conf = writeBlock(S.reg, S.conf);
  const rows = classify(S.reg, liveBinds());
  const bad = rows.filter(r => r.state === 'conflict' || r.state === 'missing').length;
  const stamp = new Date().toTimeString().slice(0, 8);
  S.receipts.unshift({ at: stamp, text: t('hy.receipt', { rev: S.reg.rev, n: S.reg.binds.length, bad, why: reason || '' }) });
  return true;
}

function wireControls(root) {
  root.querySelectorAll('[data-ctab]').forEach(b => b.onclick = () => { S.controlsTab = b.dataset.ctab; S.recording = null; renderSurface('deck'); });
  const q = root.querySelector('#bindq');
  if (q) q.oninput = () => { S.bindFilter = q.value; renderSurface('deck'); };
  root.querySelectorAll('[data-rec]').forEach(b => b.onclick = () => { S.recording = { index: +b.dataset.rec, conflicts: [] }; renderSurface('deck'); });
  root.querySelectorAll('[data-unbind]').forEach(b => b.onclick = () => { S.reg.binds.splice(+b.dataset.unbind, 1); applyControls(t('why.unbind')); renderSurface('deck'); });
  const nb = root.querySelector('#newBind');
  if (nb) nb.onclick = () => { S.reg.binds.push({ mods: ['SUPER'], key: '?', action: root.querySelector('#newBindAct').value, origin: 'owned' }); S.recording = { index: S.reg.binds.length - 1, conflicts: [], fresh: true }; renderSurface('deck'); };
  // macros
  root.querySelectorAll('[data-mname]').forEach(i => i.onchange = () => { S.reg.actions[i.dataset.mname].name = i.value; applyControls(t('why.macro')); });
  root.querySelectorAll('[data-mrun]').forEach(b => b.onclick = () => runAction(b.dataset.mrun));
  root.querySelectorAll('[data-mjoker]').forEach(b => b.onclick = () => {
    const key = 'joker:' + b.dataset.mjoker;
    if (isArmed(key)) disarm(key); else arm(key);
    renderSurface('deck');
  });
  root.querySelectorAll('[data-mdel]').forEach(b => b.onclick = () => {
    const id = b.dataset.mdel;
    delete S.reg.actions[id];
    S.reg.binds = S.reg.binds.filter(x => x.action !== id);
    S.hand = S.hand.filter(x => x !== 'joker:' + id);
    for (const s of Object.keys(S.handLocal)) S.handLocal[s] = S.handLocal[s].filter(x => x !== 'joker:' + id);
    applyControls(t('why.macro')); renderSurface('deck');
  });
  root.querySelectorAll('[data-mstepdel]').forEach(b => b.onclick = () => { const [id, i] = b.dataset.mstepdel.split(':'); S.reg.actions[id].steps.splice(+i, 1); renderSurface('deck'); });
  root.querySelectorAll('[data-mstepadd]').forEach(s => s.onchange = () => { if (s.value) { S.reg.actions[s.dataset.mstepadd].steps.push(s.value); renderSurface('deck'); } });
  const nm = root.querySelector('#newMacro');
  if (nm) nm.onclick = () => { let n = 1; while (S.reg.actions['macro.m' + n]) n++; S.reg.actions['macro.m' + n] = { kind: 'macro', group: 'macros', name: t('mac.newName', { n }), icon: 'sparkles', steps: [] }; S.editMacro = 'macro.m' + n; renderSurface('deck'); };
  // commands
  root.querySelectorAll('[data-cname]').forEach(i => i.onchange = () => { S.reg.actions[i.dataset.cname].name = i.value; });
  root.querySelectorAll('[data-ccmd]').forEach(i => i.onchange = () => { S.reg.actions[i.dataset.ccmd].cmd = i.value; applyControls(t('why.cmd')); renderSurface('deck'); });
  root.querySelectorAll('[data-crun]').forEach(b => b.onclick = () => runAction(b.dataset.crun));
  root.querySelectorAll('[data-cdel]').forEach(b => b.onclick = () => { const id = b.dataset.cdel; delete S.reg.actions[id]; S.reg.binds = S.reg.binds.filter(x => x.action !== id); applyControls(t('why.cmd')); renderSurface('deck'); });
  const nc = root.querySelector('#newCmd');
  if (nc) nc.onclick = () => { let n = 1; while (S.reg.actions['cmd.c' + n]) n++; S.reg.actions['cmd.c' + n] = { kind: 'command', group: 'commands', name: t('cmd.newName', { n }), cmd: 'notify-send "Gnosix" "bonjour"' }; renderSurface('deck'); };
  // cards
  const move = (arr, i, d) => { const [x] = arr.splice(i, 1); arr.splice(i + d, 0, x); };
  root.querySelectorAll('[data-dup]').forEach(b => b.onclick = () => { moveHandKey(handView()[+b.dataset.dup], -1); renderSurface('deck'); });
  root.querySelectorAll('[data-ddown]').forEach(b => b.onclick = () => { moveHandKey(handView()[+b.dataset.ddown], 1); renderSurface('deck'); });
  root.querySelectorAll('[data-dunpin]').forEach(b => b.onclick = () => { disarm(handView()[+b.dataset.dunpin]); renderSurface('deck'); });
  root.querySelectorAll('[data-amode]').forEach(b => b.onclick = () => { setArmMode(b.dataset.amode, b.dataset.v); renderSurface('deck'); });
  root.querySelectorAll('[data-mup]').forEach(b => b.onclick = () => { move(S.modules, +b.dataset.mup, -1); renderSurface('deck'); });
  root.querySelectorAll('[data-mdown]').forEach(b => b.onclick = () => { move(S.modules, +b.dataset.mdown, 1); renderSurface('deck'); });
  root.querySelectorAll('[data-hide]').forEach(c => c.onchange = () => { const id = c.dataset.hide; S.hiddenApps = c.checked ? (S.hiddenApps || []).filter(x => x !== id) : [...(S.hiddenApps || []), id]; });
  wireParams(root, () => renderSurface('deck'));
  // hyprland
  const rows = classify(S.reg, liveBinds()).filter(r => r.state !== 'owned');
  root.querySelectorAll('[data-adopt]').forEach(b => b.onclick = () => { adopt(S.reg, rows[+b.dataset.adopt]); applyControls(t('why.adopt')); renderSurface('deck'); });
  root.querySelectorAll('[data-leave]').forEach(b => b.onclick = () => { S.leftAlone = [...(S.leftAlone || []), rows[+b.dataset.leave].chord]; notify(null, t('hy.left'), rows[+b.dataset.leave].live.dispatcher + ' ' + rows[+b.dataset.leave].live.arg, 'check'); renderSurface('deck'); });
  root.querySelectorAll('[data-replace]').forEach(b => b.onclick = () => {
    // remove the user's line on that chord (with their consent, through this button), keep Gnosix's
    const r = rows[+b.dataset.replace];
    const lines = S.conf.split('\n');
    const i = lines.findIndex(l => { const p = parseBinds(l)[0]; return p && p.modmask === r.live.modmask && p.key.toLowerCase() === r.live.key.toLowerCase() && p.arg === r.live.arg && !/gnosix-ctl/.test(l); });
    if (i >= 0) lines[i] = '# ' + lines[i] + '   # gnosix: remplacé / replaced';
    S.conf = lines.join('\n'); applyControls(t('why.replace')); renderSurface('deck');
  });
  root.querySelectorAll('[data-release]').forEach(b => b.onclick = () => { release(S.reg, rows[+b.dataset.release]); applyControls(t('why.release')); renderSurface('deck'); });
  root.querySelectorAll('[data-hyapply]').forEach(b => b.onclick = () => { applyControls(t('why.manual')); renderSurface('deck'); });
  const ap = root.querySelector('#hyApply');
  if (ap) ap.onclick = () => { applyControls(t('why.manual')); renderSurface('deck'); };
  const hh = root.querySelector('#hyHand');
  if (hh) hh.onclick = () => { S.conf = S.conf.replace('bind = SUPER, Q, killactive,', 'bind = SUPER, Q, exec, hyprctl kill'); if (!/hyprctl kill/.test(S.conf)) S.conf = S.conf.replace('# gnosix:end', 'bind = SUPER, H, exec, htop\n# gnosix:end'); renderSurface('deck'); };
  const im = root.querySelector('#hyImport');
  if (im) im.onclick = () => {
    // every line added by hand becomes an adopted bind; every line removed by hand is dropped
    for (const e of handEdits(S.reg, S.conf)) {
      const p = parseBinds(e.line)[0];
      if (!p) continue;
      const row = { chord: p.modmask + ':' + p.key.toLowerCase(), live: p };
      if (e.change === 'added') adopt(S.reg, row);
    }
    const blk = readBlock(S.conf);
    S.conf = S.conf.replace(/^# gnosix:begin rev=\d+ sha256=[0-9a-f]+$/m, `# gnosix:begin rev=${blk.rev} sha256=${sha256(blk.body)}`);
    applyControls(t('why.import')); renderSurface('deck');
  };
  const ow = root.querySelector('#hyOverwrite');
  if (ow) ow.onclick = () => { S.conf = S.conf.replace(/^# gnosix:begin rev=(\d+) sha256=[0-9a-f]+$/m, (m, r) => `# gnosix:begin rev=${r} sha256=${sha256(readBlock(S.conf).body)}`); applyControls(t('why.overwrite')); renderSurface('deck'); };
}

// Recording a chord for the bind being edited.
function recordKey(ev) {
  const rec = S.recording;
  if (!rec) return false;
  ev.preventDefault();
  if (ev.key === 'Escape') { if (rec.fresh) S.reg.binds.splice(rec.index, 1); S.recording = null; renderSurface('deck'); return true; }
  const key = keyName(ev);
  if (!key || ['Shift', 'Control', 'Alt', 'Meta', 'OS'].includes(ev.key)) return true;
  const mods = modsFromEvent(ev);
  const b = S.reg.binds[rec.index];
  const conflicts = conflictsFor(S.reg, liveBinds(), mods, key, b);
  b.mods = mods; b.key = key;
  S.recording = null;
  applyControls(t('why.bind'));
  if (conflicts.length) notify(null, t('ctl.conflict'), `${chordLabel(mods, key)} — ${conflicts.map(c => c.by + ': ' + c.action).join(', ')}`, 'alert-triangle');
  renderSurface('deck');
  return true;
}

/* ---------- Settings ---------- */
// The shell's Settings: its categories and pages, in its order (gnos-ux-gpui
// settings_pages.rs: PageId, Category). The lab's own pages are proposals,
// marked as such. A page the lab does not simulate yet says so and names what
// it waits for, as the shell does (D02).
const SET_CATS = [
  ['appearance', ['appearance', 'wallpaper']],
  ['connectivity', ['network', 'bluetooth']],
  ['system', ['display', 'audio', 'power', 'updates', 'lang', 'lock', 'apps', 'notifications']],
  ['shell', ['bar', 'deck', 'surfaces', 'behaviour', 'dictation', 'plugins', 'advanced', 'windows', 'motion', 'controls']],
  ['about', ['about']],
];
const SET_TABS = SET_CATS.flatMap(([, pages]) => pages);
const LAB_PAGES = ['windows', 'motion', 'controls'];
const building = waits => `<div class="building">${ico('tools', 16)}<span><b>${esc(t('set.building'))}</b><small>${esc(waits)}</small></span></div>`;
const ssw = (k, on) => `<button class="sw ${on ? 'on' : ''}" data-ss="${k}" role="switch" aria-checked="${on}"></button>`;
const SET_ICON = { appearance: 'palette', wallpaper: 'photo', network: 'wifi', bluetooth: 'bluetooth', display: 'device-desktop', audio: 'volume', power: 'battery-3', updates: 'refresh', lang: 'language', lock: 'lock', apps: 'apps', notifications: 'bell', bar: 'layout-sidebar', deck: 'cards', surfaces: 'layers-subtract', behaviour: 'pointer', dictation: 'microphone', plugins: 'puzzle', advanced: 'adjustments-horizontal', windows: 'app-window', motion: 'route', controls: 'keyboard', about: 'info-circle' };

// Settings › Affichage: the outputs as Hyprland places them, drawn to scale.
function displayHTML() {
  const box = outputsBox(), k = Math.min(360 / box.w, 150 / box.h);
  const mons = OUTS.map(o => `<div class="mon ${o === FOCUSED ? 'on' : ''}" style="left:${(o.x - box.x) * k}px;top:${(o.y - box.y) * k}px;width:${o.w * k}px;height:${o.h * k}px"><b>${esc(t('out.' + o.id))}</b><small>${o.w}×${o.h} · ${esc(t('bar.ws', { n: shownWs(o) }))}</small></div>`).join('');
  return `<div class="monmap" style="width:${box.w * k}px;height:${box.h * k}px">${mons}</div>`
    + srow(t('p.screen2'), seg('screen2', ['off', 'portrait', 'landscape', 'qhd'].map(v => [v, t('o.screen2.' + v)])))
    + (P.screen2 !== 'off' ? srow(t('p.screen2Side'), seg('screen2Side', ['right', 'left'].map(v => [v, t('o.screen2Side.' + v)]))) : '')
    + srow(t('set.display.identity'), `<span class="mono">${esc(t('set.display.identityV'))}</span>`, t('set.display.identityHint'))
    + building(t('set.display.waits'));
}
function settingsPageHTML(tab) {
  const de = deckEdge();
  let body = '';
  if (tab === 'appearance') body = srow(t('p.tint'), seg('tint', ['graphite', 'teal', 'ivory'].map(v => [v, optLabel('tint', v)])))
    + srow(t('p.opacity'), rng('opacity', .3, 1, .02)) + srow(t('p.blur'), rng('blur', 0, 48, 1, ' px')) + srow(t('p.edgeLight'), rng('edgeLight', 0, 1, .05))
    + srow(t('p.cardFace'), seg('cardFace', [['ivory', t('v.ivory')], ['dark', t('v.dark')]]));
  if (tab === 'wallpaper') body = building(t('set.wallpaper.waits'));
  if (tab === 'network') body = srow(t('set.network.wifi'), ssw('wifi', S.wifi)) + building(t('set.network.waits'));
  if (tab === 'bluetooth') body = srow(t('set.bluetooth.on'), ssw('bt', S.bt)) + building(t('set.bluetooth.waits'));
  if (tab === 'display') body = displayHTML();
  if (tab === 'audio') body = srow(t('set.audio.volume'), `<span class="rng"><input type="range" data-svol min="0" max="100" step="1" value="${S.volume}"><output>${S.volume}</output></span>`) + srow(t('set.audio.mute'), ssw('muted', S.muted)) + building(t('set.audio.waits'));
  if (tab === 'power') body = building(t('set.power.waits'));
  if (tab === 'updates') body = building(t('set.updates.waits'));
  if (tab === 'lang') body = srow(t('p.lang'), seg('lang', [['fr', 'Français'], ['en', 'English']])) + building(t('set.lang.waits'));
  if (tab === 'lock') body = srow(t('set.lock.now'), `<button class="btn" id="lockNow" data-fk="set:lockNow">${ico('lock', 14)} ${esc(t('sess.lock'))}</button>`) + building(t('set.lock.waits'));
  if (tab === 'apps') body = `<h4>${esc(t('cards.appstack'))}</h4><div class="hidden-apps">${APPS.map(a => `<label><input type="checkbox" data-hide="${a.id}" ${(S.hiddenApps || []).includes(a.id) ? '' : 'checked'}> ${esc(appName(a))}</label>`).join('')}</div>` + building(t('set.apps.waits'));
  if (tab === 'notifications') body = srow(t('set.notif.dnd'), ssw('dnd', S.dnd)) + building(t('set.notif.waits'));
  if (tab === 'bar') {
    body = srow(t('p.barEdge'), seg('barEdge', ['left', 'top', 'right', 'bottom'].map(v => [v, optLabel('barEdge', v)])))
      + srow(t('p.barThick'), rng('barThick', 32, 64, 1, ' px'))
      + srow(t('p.barReveal'), seg('barReveal', ['hover', 'always'].map(v => [v, t('o.barReveal.' + v)])))
      + (P.barReveal === 'hover' ? srow(t('p.barRevealReserves'), sw('barRevealReserves', P.barRevealReserves)) + srow(t('p.barHideMs'), rng('barHideMs', 0, 2000, 50, ' ms')) : '')
      + srow(t('p.barPanels'), seg('barPanels', ['envelope', 'perModule'].map(v => [v, t('o.barPanels.' + v)])))
      + srow(t('p.barPanelOpen'), seg('barPanelOpen', ['hover', 'click'].map(v => [v, t('o.barPanelOpen.' + v)])))
      + (P.barPanelOpen === 'hover' ? srow(t('p.barPanelDwellMs'), rng('barPanelDwellMs', 0, 800, 20, ' ms')) : '')
      + srow(t('p.cornerSnap'), sw('cornerSnap', P.cornerSnap)) + srow(t('p.logoAnim'), seg('logoAnim', ['lid', 'spin', 'none'].map(v => [v, optLabel('logoAnim', v)])));
  }
  if (tab === 'deck') {
    const box = { top: 'left:8px;right:8px;top:4px;height:7px', bottom: 'left:8px;right:8px;bottom:4px;height:7px', left: 'top:8px;bottom:8px;left:4px;width:7px', right: 'top:8px;bottom:8px;right:4px;width:7px' };
    body = srow(t('p.deckEdge'), `<div class="picker">${['top', 'bottom', 'left', 'right'].map(s => `<b data-edge="${s}" class="${s === P.barEdge ? 'bar' : s === de ? 'on' : ''}" style="${box[s]}" title="${s}"></b>`).join('')}</div>`, t('p.deckEdge.hint'))
      + srow(t('p.hides'), sw('hides', P.hides))
      + srow(t('p.cardForm'), seg('cardForm', [['tile', t('v.tile')], ['playing', t('v.playing')], ['tarot', t('v.tarot')]]))
      + srow(t('p.composition'), seg('composition', [['row', t('v.row')], ['fan', t('v.fan')]]))
      + srow(t('p.moduleForm'), seg('moduleForm', ['tokens', 'cards', 'menu', 'context'].map(v => [v, t('o.moduleForm.' + v)])), t('p.moduleForm.hint'))
      + srow(t('p.stashForm'), seg('stashForm', STASH_FORMS.map(v => [v, t('o.stashForm.' + v)])), t('p.stashForm.hint.' + P.stashForm))
      + (P.stashForm === 'perApp' ? srow(t('p.stashCap'), rng('stashCap', 2, 8, 1)) : '')
      + srow(t('p.stashBadge'), sw('stashBadge', P.stashBadge))
      + srow(t('p.stashSpreadHover'), sw('stashSpreadHover', P.stashSpreadHover !== false), t('p.stashSpreadHover.hint'))
      + srow(t('p.cardFace'), seg('cardFace', [['ivory', t('v.ivory')], ['dark', t('v.dark')]]))
      + srow(t('p.margin'), rng('margin', 0, 20, 1, ' px'), t('p.margin.hint'))
      + srow(t('p.magnify'), rng('magnify', 1, 2.2, .05));
  }
  if (tab === 'windows') body = windowsSettingsHTML();
  if (tab === 'surfaces') {
    const pol = (k, opts) => seg('pol_' + k, opts.map(o => [o, t('pol.' + o)]));
    body = `<p class="note">${esc(t('set.surfacesNote'))}</p>`
      + srow(t('surf.appstack'), pol('appstack', ['persist', 'leave', 'idle', 'outside']))
      + srow(t('surf.controls'), pol('controls', ['persist', 'leave', 'idle', 'outside']))
      + srow(t('surf.settings'), pol('settings', ['persist', 'leave', 'idle', 'outside']))
      + srow(t('surf.sheet'), pol('sheet', ['persist', 'leave', 'idle', 'outside'])) + srow(t('p.pol_sheetMs'), rng('pol_sheetMs', 500, 8000, 250, ' ms'))
      + srow(t('surf.bar'), pol('bar', ['persist', 'leave', 'idle', 'outside']), t('surf.bar.hint')) + srow(t('p.pol_barMs'), rng('pol_barMs', 0, 1500, 50, ' ms'))
      + srow(t('surf.tab'), pol('tab', ['leave', 'persist']));
  }
  if (tab === 'controls') {
    const rows = classify(S.reg, liveBinds());
    const n = s => rows.filter(r => r.state === s).length;
    body = `<p>${esc(t('set.controlsSummary', { binds: S.reg.binds.length, macros: Object.values(S.reg.actions).filter(a => a.kind === 'macro').length, conflicts: n('conflict'), external: n('external') }))}</p>
      ${['appstack.toggle', 'controls.open', 'wm.killactive', 'wm.special'].map(id => srow(actionLabel(id), `<span>${kbdOr(id)}</span>`)).join('')}
      <button class="btn" id="openCtl">${ico('adjustments-horizontal', 14)} ${esc(t('set.openControls'))}</button>`;
  }
  if (tab === 'motion') body = motionSettingsHTML();
  if (tab === 'behaviour') body = srow(t('p.closeOnGrab'), sw('closeOnGrab', P.closeOnGrab !== false), t('p.closeOnGrab.hint'))
    + srow(t('p.holdMs'), rng('holdMs', 80, 600, 10, ' ms')) + srow(t('p.breakout'), rng('breakout', 20, 160, 5, ' px'))
    + srow(t('p.discardDwellMs'), rng('discardDwellMs', 200, 2000, 50, ' ms')) + srow(t('p.asCloseOnLaunch'), sw('asCloseOnLaunch', P.asCloseOnLaunch !== false))
    + srow(t('p.cursorScope'), seg('cursorScope', [['all', t('o.cursorScope.all')], ['windows', t('o.cursorScope.windows')]]), t('p.cursorScope.hint'));
  if (tab === 'dictation') body = srow(t('p.dictationBubble'), seg('dictationBubble', ['pointer', 'card', 'corner'].map(v => [v, t('o.dictationBubble.' + v)]))) + building(t('set.dictation.waits'));
  if (tab === 'plugins') body = building(t('set.plugins.waits'));
  if (tab === 'advanced') body = srow(t('p.frame'), rng('frame', 0, 24, 1, ' px')) + srow(t('p.rounding'), rng('rounding', 0, 48, 1, ' px'))
    + srow(t('p.margin'), rng('margin', 0, 20, 1, ' px')) + srow(t('p.smooth'), rng('smooth', 0, 30, 1)) + srow(t('p.shoulder'), rng('shoulder', 0, 40, 1)) + srow(t('p.cornerSnapPx'), rng('cornerSnapPx', 0, 120, 2, ' px'));
  if (tab === 'about') body = `<div class="about"><span class="cube">${LOGO}</span><span><b>Gnosix 26.11 « Ardoise »</b><small>decklabv2 · ${esc(t('set.about.lab'))}</small></span></div>`
    + srow(t('set.about.outputs'), `<span class="mono">${OUTS.map(o => `${o.id} ${o.w}×${o.h}`).join(' · ')}</span>`)
    + srow(t('set.about.windows'), `<span class="mono">${Object.keys(S.wm.windows).length}</span>`);
  return body;
}
function settingsHTML() {
  const tab = SET_TABS.includes(S.settingsTab) ? S.settingsTab : 'deck';
  const nav = SET_CATS.map(([cat, pages]) => `<h5>${esc(t('set.cat.' + cat))}</h5>${pages.map(k => `<button data-stab="${k}" data-fk="set:tab:${k}" class="${k === tab ? 'on' : ''}">${ico(SET_ICON[k], 14)}<span>${esc(t('set.' + k))}</span>${LAB_PAGES.includes(k) ? `<i class="lab">${esc(t('set.labTag'))}</i>` : ''}</button>`).join('')}`).join('');
  const note = LAB_PAGES.includes(tab) ? `<p class="note">${esc(t('set.labNote'))}</p>` : '';
  return `<div class="panel set"><div class="ph"><h3>${ico('settings', 18)} ${esc(t('set.title'))}</h3></div><div class="setgrid"><nav class="setnav" data-scroll="setnav">${nav}</nav><div class="cbody" data-scroll="set"><h4 class="pt">${ico(SET_ICON[tab], 16)} ${esc(t('set.' + tab))}</h4>${note}${settingsPageHTML(tab)}</div></div></div>`;
}
// Settings › Fenêtres: every Hyprland option of the table, by group, plus the rules.
function optCtl(k) {
  const [, , c] = WM_OPT[k];
  if (c[0] === 'toggle') return sw(k, P[k]);
  if (c[0] === 'range') return rng(k, c[1], c[2], c[3]);
  return seg(k, c[1].map(v => [v, optLabel(k, v)]));
}
const hintOf = k => hasT('p.' + k + '.hint') ? t('p.' + k + '.hint') : '';
function windowsSettingsHTML() {
  const g = S.winTab || 'general';
  const sub = `<div class="subtabs">${WM_GROUPS.map(x => `<button data-wtab="${x}" data-fk="set:wtab:${x}" class="${x === g ? 'on' : ''}">${esc(t('wg.' + x))}</button>`).join('')}</div>`;
  if (g === 'rules') return sub + rulesHTML();
  let rows = WM_OPTS.filter(o => o[5] === g).map(([k, , , , path]) => srow(t('p.' + k), optCtl(k), [k === 'followMouse' ? t('p.followMouse.hint' + P.followMouse) : hintOf(k), path || ''].filter(Boolean).join(' · '))).join('');
  if (g === 'decoration') rows += srow(t('p.activeBorder'), `<span class="colors"><input type="color" data-p="activeA" value="${P.activeA}"><input type="color" data-p="activeB" value="${P.activeB}"><input type="color" data-p="inactiveBorder" value="${P.inactiveBorder}"></span>`, t('p.activeBorder.hint'));
  if (g === 'focus') rows += srow(t('p.cursorScope'), seg('cursorScope', [['all', t('o.cursorScope.all')], ['windows', t('o.cursorScope.windows')]]), t('p.cursorScope.hint'))
    + srow(t('p.retakePx'), rng('retakePx', 0, 80, 1, ' px'), t('p.retakePx.hint')) + srow(t('p.fieldHold'), sw('fieldHold', P.fieldHold), t('p.fieldHold.hint'));
  if (g === 'general') rows += srow(t('p.winHoldMs'), rng('winHoldMs', 250, 1200, 10, ' ms'), t('p.winHoldMs.hint')) + srow(t('layout.reset'), `<button class="btn" id="resetLayout" data-fk="set:resetLayout">${ico('layout-board', 14)} ${esc(t('layout.resetBtn'))}</button>`, t('layout.resetHint'));
  if (g === 'master' && P.layout !== 'master') rows = `<p class="note">${esc(t('wg.masterInactive'))}</p>` + rows;
  if (g === 'dwindle' && P.layout !== 'dwindle') rows = `<p class="note">${esc(t('wg.dwindleInactive'))}</p>` + rows;
  return sub + rows;
}
function rulesHTML() {
  const wsOpts = ['', ...Array.from({ length: 10 }, (_, i) => String(i + 1)), 'special'];
  const rows = P.rules.map((r, i) => `<div class="rule" data-rule="${i}">
    <select data-rf="app">${APPS.map(a => `<option value="${a.id}" ${a.id === r.app ? 'selected' : ''}>${esc(appName(a))}</option>`).join('')}</select>
    <label><input type="checkbox" data-rf="float" ${r.float ? 'checked' : ''}>${esc(t('rule.float'))}</label>
    <input type="number" data-rf="w" min="200" max="1800" step="10" value="${r.w || ''}" placeholder="${esc(t('rule.w'))}">
    <input type="number" data-rf="h" min="140" max="1000" step="10" value="${r.h || ''}" placeholder="${esc(t('rule.h'))}">
    <select data-rf="ws">${wsOpts.map(v => `<option value="${v}" ${String(r.ws ?? '') === v ? 'selected' : ''}>${v === '' ? esc(t('rule.anyWs')) : v === 'special' ? esc(t('bar.special')) : esc(t('bar.ws', { n: v }))}</option>`).join('')}</select>
    <label><input type="checkbox" data-rf="silent" ${r.silent ? 'checked' : ''}>${esc(t('rule.silent'))}</label>
    <label><input type="checkbox" data-rf="pin" ${r.pin ? 'checked' : ''}>${esc(t('rule.pin'))}</label>
    <label><input type="checkbox" data-rf="pseudo" ${r.pseudo ? 'checked' : ''}>${esc(t('rule.pseudo'))}</label>
    <button class="ib" data-rdel="${i}" title="${esc(t('rule.delete'))}">${ico('trash', 14)}</button></div>`).join('');
  return `<p class="note">${esc(t('rule.note'))}</p>${rows}<button class="btn" id="newRule">${ico('plus', 14)} ${esc(t('rule.new'))}</button>
    <pre class="conf small">${esc(ruleLines(P.rules).join('\n') || '—')}</pre>`;
}
function wireRules(root) {
  const save = () => { saveP(); syncConfigSoon(); renderSurface('deck'); };
  root.querySelectorAll('[data-rule]').forEach(row => {
    const r = P.rules[+row.dataset.rule];
    row.querySelectorAll('[data-rf]').forEach(el => el.onchange = () => {
      const f = el.dataset.rf;
      if (el.type === 'checkbox') r[f] = el.checked;
      else if (el.type === 'number') r[f] = el.value ? +el.value : undefined;
      else if (f === 'ws') r.ws = el.value === '' ? undefined : el.value === 'special' ? 'special' : +el.value;
      else r[f] = el.value;
      save();
    });
  });
  root.querySelectorAll('[data-rdel]').forEach(b => b.onclick = () => { P.rules.splice(+b.dataset.rdel, 1); save(); });
  const nr = root.querySelector('#newRule');
  if (nr) nr.onclick = () => { P.rules.push({ app: 'notes', float: true, w: 520, h: 420 }); save(); };
}
// Every motion contract, by its two ends, with what the operator may tune.
function motionSettingsHTML() {
  const ends = p => p === '*' ? t('mot.any') : p.split('.').map(x => x === '*' ? t('mot.any') : x).join('.');
  return `<p class="note">${esc(t('mot.note'))}</p>` + MOTION.contracts.map(c => {
    const key = contractKey(c.from, c.to), cur = { ...c, ...(P.motion[key] || {}) }, changed = !!P.motion[key];
    const opt = (field, list) => `<div class="seg">${list.map(v => `<button data-mot="${esc(key)}" data-mf="${field}" data-v="${v}" class="${String(cur[field]) === String(v) ? 'on' : ''}">${esc(t('o.' + field + '.' + v))}</button>`).join('')}</div>`;
    return `<div class="motrow"><div class="mh"><b>${esc(ends(c.from))}</b> → <b>${esc(ends(c.to))}</b>${changed ? `<button class="ib" data-motreset="${esc(key)}" title="${esc(t('mot.reset'))}">${ico('restore', 14)}</button>` : ''}</div>
      ${srow(t('mot.dur'), `<span class="rng"><input type="range" data-motdur="${esc(key)}" min="60" max="1200" step="10" value="${cur.dur}"><output>${cur.dur} ms</output></span>`)}
      ${srow(t('mot.path'), opt('path', PATHS))}
      ${srow(t('mot.turn'), opt('turn', TURNS))}</div>`;
  }).join('');
}
function setMotion(key, field, v) {
  P.motion = { ...P.motion, [key]: { ...(P.motion[key] || {}), [field]: v } };
  if (field === 'path' && v === 'arc' && !P.motion[key].arc) P.motion[key] = { ...P.motion[key], arc: 36 };
  saveP();
}
function wireSettings(root) {
  root.querySelectorAll('[data-motdur]').forEach(i => i.oninput = () => { setMotion(i.dataset.motdur, 'dur', +i.value); i.parentElement.querySelector('output').textContent = i.value + ' ms'; });
  root.querySelectorAll('[data-mot]').forEach(b => b.onclick = () => { setMotion(b.dataset.mot, b.dataset.mf, b.dataset.v); renderSurface('deck'); });
  root.querySelectorAll('[data-motreset]').forEach(b => b.onclick = () => { const m = { ...P.motion }; delete m[b.dataset.motreset]; P.motion = m; saveP(); renderSurface('deck'); });
  root.querySelectorAll('[data-wtab]').forEach(b => b.onclick = () => { S.winTab = b.dataset.wtab; renderSurface('deck'); });
  const rl = root.querySelector('#resetLayout');
  if (rl) rl.onclick = () => resetLayout();
  wireRules(root);
  root.querySelectorAll('[data-stab]').forEach(b => b.onclick = () => { S.settingsTab = b.dataset.stab; renderSurface('deck'); });
  // the session's own state (Wi-Fi, Bluetooth, do not disturb, mute): the Bar follows
  root.querySelectorAll('[data-ss]').forEach(b => b.onclick = () => { S[b.dataset.ss] = !S[b.dataset.ss]; renderBarSoon(); renderSurface('deck'); });
  const vol = root.querySelector('[data-svol]');
  if (vol) vol.oninput = () => { S.volume = +vol.value; S.muted = false; vol.parentElement.querySelector('output').textContent = vol.value; renderBarSoon(); };
  const ln = root.querySelector('#lockNow');
  if (ln) ln.onclick = () => { closeSurface('deck'); S.locked = true; renderLock(); };
  root.querySelectorAll('[data-hide]').forEach(c => c.onchange = () => { const h = new Set(S.hiddenApps || []); if (c.checked) h.delete(c.dataset.hide); else h.add(c.dataset.hide); S.hiddenApps = [...h]; });
  root.querySelectorAll('[data-edge]').forEach(b => b.onclick = () => { if (b.dataset.edge !== P.barEdge) setP('deckEdge', b.dataset.edge); });
  const oc = root.querySelector('#openCtl');
  if (oc) oc.onclick = () => openSurface('controls');
  wireParams(root, () => renderSurface('deck'));
}
// data-p controls inside the shell's own panels
function wireParams(root, after) {
  root.querySelectorAll('[data-p]').forEach(el => {
    const k = el.dataset.p;
    if (el.tagName === 'BUTTON') el.onclick = () => {
      if (el.dataset.toggle) setP(k, !(P[k] !== false && P[k] !== undefined && P[k]));
      else { const v = el.dataset.v; setP(k, typeof DEFAULTS[k] === 'number' ? +v : v); }
      after();
    };
    else el.oninput = () => { setP(k, el.type === 'range' ? +el.value : el.value, true); const o = el.parentElement.querySelector('output'); if (o) o.textContent = el.value; };
  });
}
