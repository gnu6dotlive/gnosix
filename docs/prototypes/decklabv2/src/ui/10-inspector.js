/* ---------- the inspector: every tunable, presets, JSON ---------- */

const SCHEMA = [
  ['material', [
    ['margin', 'range', 0, 20, 1], ['smooth', 'range', 0, 30, 1], ['pad', 'range', 4, 20, 1], ['shoulder', 'range', 0, 40, 1],
    ['heat', 'toggle'], ['tint', 'select', ['graphite', 'teal', 'ivory']], ['opacity', 'range', .3, 1, .02], ['blur', 'range', 0, 48, 1], ['edgeLight', 'range', 0, 1, .05],
  ]],
  ['deck', [
    ['deckEdge', 'select', ['auto', 'bottom', 'top', 'left', 'right']], ['hides', 'toggle'], ['reserveDeck', 'toggle'],
    ['cardForm', 'select', ['tile', 'playing', 'tarot']], ['cardFace', 'select', ['ivory', 'dark']], ['cardSize', 'range', 36, 72, 1],
    ['composition', 'select', ['row', 'fan']], ['moduleForm', 'select', ['tokens', 'cards', 'menu', 'context']], ['stashForm', 'select', ['pile', 'perApp', 'sleeve', 'spines', 'row']], ['stashCap', 'range', 2, 8, 1], ['arc', 'range', 0, 1.2, .05], ['maxRot', 'range', 0, 24, 1], ['centerLift', 'range', 0, 40, 1],
    ['magnify', 'range', 1, 2.2, .05], ['reach', 'range', 1, 5, .1], ['tempo', 'range', .4, 2, .05], ['tab', 'range', 18, 40, 1],
  ]],
  ['cards', [
    ['holdMs', 'range', 80, 600, 10], ['slop', 'range', 2, 20, 1], ['breakout', 'range', 20, 160, 5], ['discardDwellMs', 'range', 200, 2000, 50],
    ['tilt', 'range', 0, 1.5, .05], ['flightMs', 'range', 150, 1200, 10], ['flip', 'toggle'],
  ]],
  ['windows', [
    ...WM_OPTS.map(([k, , c]) => [k, ...c]),
    ['activeA', 'color'], ['activeB', 'color'], ['gradAngle', 'range', 0, 360, 5], ['inactiveBorder', 'color'],
  ]],
  ['focus', [['cursorScope', 'select', ['all', 'windows']], ['retakePx', 'range', 0, 80, 1], ['fieldHold', 'toggle'], ['shellInGraph', 'toggle'], ['shellRing', 'toggle'], ['graph', 'toggle']]],
  ['surfaces', [
    ['pol_appstack', 'select', ['persist', 'leave', 'idle', 'outside']], ['pol_controls', 'select', ['persist', 'leave', 'idle', 'outside']],
    ['pol_settings', 'select', ['persist', 'leave', 'idle', 'outside']], ['pol_sheet', 'select', ['persist', 'leave', 'idle', 'outside']],
    ['pol_sheetMs', 'range', 500, 8000, 250], ['pol_bar', 'select', ['persist', 'leave', 'idle', 'outside']], ['pol_barMs', 'range', 0, 1500, 50],
    ['pol_tab', 'select', ['leave', 'persist']], ['asCloseOnLaunch', 'toggle'],
  ]],
  ['frame', [['barEdge', 'select', ['left', 'top', 'right', 'bottom']], ['barReveal', 'select', ['hover', 'always']], ['barPanels', 'select', ['envelope', 'perModule']], ['barPanelOpen', 'select', ['hover', 'click']], ['barPanelDwellMs', 'range', 0, 800, 20], ['barRevealReserves', 'toggle'], ['barHideMs', 'range', 0, 2000, 50], ['barThick', 'range', 32, 64, 1], ['frame', 'range', 0, 24, 1], ['rounding', 'range', 0, 48, 1], ['cornerSnap', 'toggle'], ['cornerSnapPx', 'range', 0, 120, 2], ['logoAnim', 'select', ['lid', 'spin', 'none']]]],
  ['lab', [['screen2', 'select', ['off', 'portrait', 'landscape', 'qhd']], ['screen2Side', 'select', ['right', 'left']], ['lang', 'select', ['fr', 'en']], ['labMod', 'select', ['ALT', 'CTRL+ALT', 'LATCH']], ['reduced', 'toggle'], ['guides', 'toggle']]],
];
DEFAULTS.asCloseOnLaunch = true;
if (P.asCloseOnLaunch === undefined) P.asCloseOnLaunch = true;

function optLabel(k, v) {
  if (k.startsWith('pol_')) return t('pol.' + v);
  const key = 'o.' + k + '.' + v;
  return hasT(key) ? t(key) : hasT('v.' + v) ? t('v.' + v) : String(v);
}
function setP(k, v, quiet = false) {
  P[k] = v;
  saveP();
  syncConfigSoon();
  if (['barEdge', 'deckEdge', 'cardForm', 'composition', 'cardSize'].includes(k)) { closeSurface('deck'); closeSurface('bar'); }
  renderBarSoon();
  // the language switch re-renders everything, even from a quiet control
  if (k === 'lang') {
    document.documentElement.lang = v; renderStatic(); renderInspector();
    for (const s of Object.keys(EXT)) renderSurface(s);
    syncControls();
    return;
  }
  // A control inside a panel edits in place: re-rendering the panel on every
  // input destroys the very element the operator is dragging (the slider
  // loses its grab, the select closes). The control updates its own display.
  if (quiet) { syncControls(); return; }
  if (EXT.deck.kind === 'settings' || EXT.deck.kind === 'controls') renderSurface('deck');
  syncControls();
}
function renderInspector() {
  $('#presets').innerHTML = PRESETS.map((p, i) => `<button data-preset="${i}">${esc(t('preset.' + p.id))}<small>${esc(t('preset.' + p.id + '.hint'))}</small></button>`).join('');
  $('#presets').querySelectorAll('[data-preset]').forEach(b => b.onclick = () => {
    const lang = P.lang;
    P = { ...DEFAULTS, ...PRESETS[+b.dataset.preset].p, lang, rules: JSON.parse(JSON.stringify(P.rules)) };
    syncConfigSoon();
    closeSurface('deck'); closeSurface('bar'); saveP(); syncControls(); renderBarSoon();
  });
  $('#controls').innerHTML = SCHEMA.map(([sec, ctls], si) => `<details class="sec" ${si < 2 ? 'open' : ''}><summary>${esc(t('sec.' + sec))}</summary>${ctls.map(([k, type, a, b, c]) => {
    const id = 'c-' + k, label = esc(t('p.' + k));
    if (type === 'select') return `<label class="ctl" for="${id}"><span>${label}</span><select id="${id}" data-k="${k}">${a.map(v => `<option value="${v}">${esc(optLabel(k, v))}</option>`).join('')}</select></label>`;
    if (type === 'toggle') return `<label class="ctl" for="${id}"><span style="grid-column:1/3">${label}</span><input type="checkbox" id="${id}" data-k="${k}"></label>`;
    if (type === 'color') return `<label class="ctl" for="${id}"><span>${label}</span><input type="color" id="${id}" data-k="${k}"><output id="o-${k}"></output></label>`;
    return `<label class="ctl" for="${id}"><span>${label}</span><input type="range" id="${id}" data-k="${k}" min="${a}" max="${b}" step="${c}"><output id="o-${k}"></output></label>`;
  }).join('')}</details>`).join('');
  $('#controls').querySelectorAll('[data-k]').forEach(el => el.oninput = () => {
    const k = el.dataset.k;
    let v = el.type === 'checkbox' ? el.checked : el.type === 'range' ? +el.value : el.value;
    if (typeof DEFAULTS[k] === 'number' && el.tagName === 'SELECT') v = +v;
    setP(k, v);
  });
  $('#reset').onclick = () => { const lang = P.lang; P = { ...DEFAULTS, lang, rules: JSON.parse(JSON.stringify(DEFAULTS.rules)) }; syncConfigSoon(); closeSurface('deck'); closeSurface('bar'); saveP(); syncControls(); renderBarSoon(); };
  $('#copy').onclick = () => { navigator.clipboard?.writeText(JSON.stringify(P, null, 2)); $('#copy').textContent = t('ui.copied'); setTimeout(() => $('#copy').textContent = t('ui.copy'), 1200); };
  syncControls();
}
function syncControls() {
  $('#controls').querySelectorAll('[data-k]').forEach(el => {
    const k = el.dataset.k;
    if (el.type === 'checkbox') el.checked = !!P[k]; else el.value = P[k];
    const o = $('#o-' + k);
    if (o) o.textContent = k === 'magnify' ? Math.round(P[k] * 100) + ' %' : typeof P[k] === 'number' ? (+P[k]).toFixed(P[k] % 1 ? 2 : 0) : P[k];
  });
  const dim = (keys, off) => keys.forEach(k => { const el = $('#c-' + k); if (el) { el.disabled = off; el.closest('.ctl').style.opacity = off ? .45 : 1; } });
  dim(['arc', 'maxRot', 'centerLift'], P.composition !== 'fan');
  dim(['cardFace'], P.cardForm === 'tile');
  dim(['mfact', 'newIsMaster'], P.layout !== 'master');
  dim(['dimStrength'], !P.dimInactive);
  dim(['pol_sheetMs'], P.pol_sheet === 'persist' || P.pol_sheet === 'outside');
  dim(['pol_barMs'], P.pol_bar === 'persist' || P.pol_bar === 'outside');
  $('#json').textContent = JSON.stringify(P, null, 2);
  $('#superBtn').textContent = 'Super' + (P.labMod === 'LATCH' ? '' : ` = ${P.labMod === 'ALT' ? 'Alt' : 'Ctrl+Alt'}`);
  const TINTS = { graphite: [19, 19, 23], teal: [13, 18, 24], ivory: [236, 229, 214] };
  const [r, g, b] = TINTS[P.tint];
  $('#shell .wp').style.filter = `blur(${P.blur}px) saturate(1.35)`;
  $('#shell .tint').style.background = `rgba(${r},${g},${b},${P.opacity})`;
  $('#screen').style.setProperty('--mat', `rgba(${r},${g},${b},${Math.min(1, P.opacity + .08)})`);
  $('#screen').style.setProperty('--matBlur', P.blur + 'px');
  $('#edgePath').setAttribute('stroke', `rgba(255,255,255,${(P.edgeLight * .22).toFixed(3)})`);
  for (const o of OUTS) o.root.classList.toggle('light', P.tint === 'ivory');
  $('#screen').classList.toggle('reduced', !!P.reduced);
}
function renderStatic() {
  document.querySelectorAll('[data-t]').forEach(el => el.textContent = t(el.dataset.t));
  $('#help').innerHTML = t('ui.help');
}

// Every output at one scale, placed as the monitors are placed.
function fit() {
  if (!OUTS.length) return;
  const st = $('#stage'), r = st.getBoundingClientRect(), box = outputsBox();
  scale = Math.min((r.width - 32) / box.w, (r.height - 32) / box.h);
  $('#holder').style.width = box.w * scale + 'px'; $('#holder').style.height = box.h * scale + 'px';
  for (const o of OUTS) {
    o.root.style.transform = `scale(${scale})`;
    o.root.style.left = (o.x - box.x) * scale + 'px'; o.root.style.top = (o.y - box.y) * scale + 'px';
  }
}
