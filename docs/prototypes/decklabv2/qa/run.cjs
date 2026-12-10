// decklabv2 — asserting QA in a headless browser.
// Every step checks the running state through window.decklab (and the page's own
// live checks), then saves a screenshot for a person to look at. Exit code 1 on any
// failure.
//
//   node qa/run.cjs <out-dir> [playwright-core path] [chromium path]
//
// The defaults are this workstation's paths; pass others elsewhere.
const path = require('path');
const fs = require('fs');
const PW = process.argv[3] || '/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core';
const CHROME = process.argv[4] || process.env.HOME + '/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell';
const OUT = process.argv[2] || 'qa-out';
const PAGE = 'file://' + path.resolve(__dirname, '../../decklabv2.html');
const { chromium } = require(PW);

const results = [];
const check = (name, ok, detail = '') => { results.push({ name, ok: !!ok, detail }); console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? '  — ' + detail : ''}`); };

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const browser = await chromium.launch({ executablePath: CHROME });
  const page = await browser.newPage({ viewport: { width: 1600, height: 900 } });
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
  // clear once per run: a reload inside the run must find the saved layout
  await page.addInitScript(() => { if (!sessionStorage.getItem('__qa')) { localStorage.clear(); sessionStorage.setItem('__qa', '1'); localStorage.setItem('decklabv2', JSON.stringify({ barReveal: 'always', barPanelOpen: 'click' })); } });
  await page.goto(PAGE);
  await page.waitForTimeout(900);
  const box = await page.locator('#screen').first().boundingBox();
  const sc = box.width / 1920;
  const at = (x, y) => [box.x + x * sc, box.y + y * sc];
  const move = async (x, y, steps = 4) => page.mouse.move(...at(x, y), { steps });
  const shot = n => page.screenshot({ path: `${OUT}/${n}.png` });
  const ev = (fn, arg) => page.evaluate(fn, arg);
  const wait = ms => page.waitForTimeout(ms);
  const liveChecks = async label => {
    const rows = await ev(() => decklab.checks());
    const bad = rows.filter(r => !r.ok && !r.warn);
    check(`live checks · ${label}`, !bad.length, bad.map(r => `${r.id}: ${r.detail}`).join(' | '));
  };
  const rects = () => ev(() => Object.fromEntries([...document.querySelectorAll('#wins .win')].filter(e => e.style.display !== 'none' && +e.style.opacity > .5).map(e => {
    const r = e.getBoundingClientRect(), s = document.querySelector('#screen').getBoundingClientRect(), k = s.width / 1920;
    return [e.dataset.win, { x: (r.left - s.left) / k, y: (r.top - s.top) / k, w: r.width / k, h: r.height / k }];
  })));
  const centre = r => [r.x + r.w / 2, r.y + r.h / 2];
  // the Deck and the Bar re-render: ask again until the node holds still
  const boxOf = async sel => { for (let i = 0; i < 20; i++) { const b = await page.locator(sel).first().boundingBox().catch(() => null); if (b) return b; await wait(50); } throw new Error('no box for ' + sel); };

  await shot('01-start');
  await liveChecks('start');

  /* ---------- session: Gnosix cube, popover fused with the top corner ---------- */
  const sess = await boxOf('#bar [data-bar="session"]:not([data-power])');
  await page.mouse.click(sess.x + sess.width / 2, sess.y + sess.height / 2);
  await wait(120);
  await shot('10-session-opening');
  await wait(500);
  const s1 = await ev(() => {
    const R = { y0: decklab.P.frame };
    const lid = document.querySelector('#bar [data-logo] [data-lid]').getAttribute('transform') || '';
    return { kind: decklab.EXT.bar.kind, flush: decklab.EXT.bar.flush, y: decklab.EXT.bar.rect?.y, y0: R.y0, lid, open: document.querySelector('#bar [data-logo] svg').classList.contains('open') };
  });
  check('session opens', s1.kind === 'session');
  check('session popover fused with the top corner', s1.flush === -1 && Math.abs(s1.y - s1.y0) < 1, `flush=${s1.flush} y=${s1.y?.toFixed(1)} frame=${s1.y0}`);
  check('cube lid lifted while open', s1.open && /translate\(-1\.\d+ -3\.\d+\)/.test(s1.lid), s1.lid);
  await liveChecks('session open');
  await shot('11-session-open');
  await page.mouse.click(sess.x + sess.width / 2, sess.y + sess.height / 2);
  await wait(450);
  const lid2 = await ev(() => document.querySelector('#bar [data-logo] [data-lid]').getAttribute('transform'));
  check('cube closes again', /translate\(-?0\.0\d -?0\.0\d\)/.test(lid2), lid2);
  await ev(() => decklab.setP('logoAnim', 'spin'));
  await page.mouse.click(sess.x + sess.width / 2, sess.y + sess.height / 2);
  await wait(500);
  const spin = await ev(() => document.querySelector('#bar [data-logo] [data-cube]').getAttribute('transform'));
  check('cube spins a sixth of a turn', /rotate\(59\.\d+|rotate\(60/.test(spin || ''), spin);
  await shot('12-session-spin');
  await page.keyboard.press('Escape');
  await ev(() => decklab.closeSurface('bar'));
  await ev(() => decklab.setP('logoAnim', 'lid'));
  await wait(400);
  // exactly one session entry point; its menu still reaches poweroff
  const sessButtons = await ev(() => [...document.querySelectorAll('[data-out="main"] #bar [data-bar="session"]')].map(b => !!b.dataset.power));
  check('the Bar has one session button', sessButtons.length === 1, JSON.stringify(sessButtons));
  const cube = await boxOf('#bar [data-bar="session"]');
  await page.mouse.click(cube.x + cube.width / 2, cube.y + cube.height / 2);
  await wait(650);
  const s2 = await ev(() => ({
    flush: decklab.EXT.bar.flush,
    t: decklab.EXT.bar.rect ? decklab.EXT.bar.rect.y : null,
    b: decklab.EXT.bar.rect ? decklab.EXT.bar.rect.y + decklab.EXT.bar.rect.h : null,
    y0: decklab.P.frame,
    y1: 1080 - decklab.P.frame,
    rows: [...document.querySelectorAll('.surf[data-slot="bar"] .sheet .row')].map(r => r.dataset.sess),
  }));
  const fused = s2.flush !== 0 && s2.t != null && (Math.abs(s2.b - s2.y1) < 1 || Math.abs(s2.t - s2.y0) < 1);
  check('the session menu fuses with a corner', fused, JSON.stringify(s2));
  check('and still offers lock, logout, suspend, reboot, poweroff', ['lock', 'logout', 'suspend', 'reboot', 'poweroff'].every(k => s2.rows.includes(k)), JSON.stringify(s2.rows));
  await shot('13-session-bottom');
  await ev(() => decklab.closeSurface('bar'));
  await move(900, 500);
  await wait(400);

  /* ---------- focus: the cursor first, the keyboard when the mouse rests ---------- */
  let R = await rects();
  const ids = Object.keys(R);
  check('three windows on workspace 1', ids.length === 3, ids.join(','));
  const byX = ids.slice().sort((a, b) => R[a].x - R[b].x);
  const left = byX[0], right = byX[byX.length - 1];
  await move(...centre(R[left]));
  await wait(80);
  let F = await ev(() => ({ k: decklab.focus.keyboard, by: decklab.focus.by }));
  check('hovering a window gives it the keyboard', F.k === 'win:' + left && F.by === 'ptr', JSON.stringify(F));
  await page.keyboard.press('Alt+ArrowRight');
  await wait(80);
  F = await ev(() => ({ k: decklab.focus.keyboard, by: decklab.focus.by, at: decklab.focus.kbAt }));
  check('a key moves the focus and pins it under the resting cursor', F.k !== 'win:' + left && F.by === 'kb' && F.at, JSON.stringify(F));
  const kbTarget = F.k;
  const [lx, ly] = centre(R[left]);
  await move(lx + 3, ly + 2, 2);
  await wait(60);
  F = await ev(() => decklab.focus.keyboard);
  check('a nudge under the threshold keeps the keyboard focus', F === kbTarget, F);
  await move(lx + 40, ly + 20, 4);
  await wait(60);
  F = await ev(() => decklab.focus.keyboard);
  check('moving again gives the focus back to the cursor (mouse_refocus on)', F === 'win:' + left, F);
  await shot('20-cursor-first');
  await ev(() => decklab.setP('mouseRefocus', false));
  await page.keyboard.press('Alt+ArrowRight');
  await move(lx - 40, ly - 30, 4);
  await wait(60);
  F = await ev(() => decklab.focus.keyboard);
  check('mouse_refocus off: moving inside the same window keeps the keyboard', F !== 'win:' + left, F);
  const other = byX[1];
  await move(...centre(R[other]));
  await wait(60);
  F = await ev(() => decklab.focus.keyboard);
  check('mouse_refocus off: entering another window takes it', F === 'win:' + other, F);
  await ev(() => decklab.setP('mouseRefocus', true));
  // shell nodes: Deck cards and Bar modules follow the cursor too
  const card = await boxOf('#deck [data-key="files"]');
  await page.mouse.move(card.x + card.width / 2, card.y + card.height / 2, { steps: 4 });
  await wait(120);
  F = await ev(() => decklab.focus.keyboard);
  check('hovering a Deck card gives it the keyboard', F === 'deck:files', F);
  await shot('21-hover-card');
  const clock = await boxOf('#bar [data-bar="clock"]');
  await page.mouse.move(clock.x + clock.width / 2, clock.y + clock.height / 2, { steps: 4 });
  await wait(80);
  F = await ev(() => decklab.focus.keyboard);
  check('hovering a Bar module gives it the keyboard', F === 'bar:clock', F);
  await ev(() => decklab.setP('cursorScope', 'windows'));
  // jump straight there: a path across a window would rightly give it the keyboard
  await page.mouse.move(card.x + card.width / 2, card.y + card.height / 2, { steps: 1 });
  await wait(80);
  F = await ev(() => decklab.focus.keyboard);
  check('scope "windows": a card does not take the keyboard', F === 'bar:clock', F);
  await ev(() => decklab.setP('cursorScope', 'all'));
  await move(900, 500);
  await wait(300);
  await liveChecks('focus');

  /* ---------- groups: tabs, drop on the tab bar ---------- */
  R = await rects();
  await move(...centre(R[left]));
  await page.keyboard.press('Alt+G');
  await wait(400);
  const gid = await ev(id => decklab.S.wm.windows[id].group, left);
  check('Super+G makes a group', !!gid, String(gid));
  R = await rects();
  const gr = R[left];
  const mover = byX[1];
  // Super+drag the middle window onto the group's tab bar
  await move(...centre(R[mover]));
  await page.keyboard.down('Alt');
  await page.mouse.down();
  await move(gr.x + gr.w / 2, gr.y + 12, 10);
  await wait(120);
  await shot('30-drop-on-tabs');
  await page.mouse.up();
  await page.keyboard.up('Alt');
  await wait(500);
  const g = await ev(gid => decklab.S.wm.groups[gid], gid);
  check('a window dropped on the tab bar joins the group', g && g.members.length === 2 && g.members.includes(mover), JSON.stringify(g));
  await shot('31-group-tabs');
  const tabs = await page.locator(`#wins .gtab:visible`).count();
  check('the group shows two tabs', tabs === 2, String(tabs));
  const firstTab = page.locator(`.gtab[data-gtab="${left}"]:visible`).first();
  if (await firstTab.count()) { const tb = await boxOf(`.gtab[data-gtab="${left}"]:visible`); await page.mouse.click(tb.x + tb.width / 2, tb.y + tb.height / 2); }
  await wait(300);
  const act = await ev(gid => { const g = decklab.S.wm.groups[gid]; return g.members[g.active]; }, gid);
  check('clicking a tab shows that member', act === left, act);
  await page.keyboard.press('Alt+Backquote');
  await wait(200);
  const act2 = await ev(gid => { const g = decklab.S.wm.groups[gid]; return g.members[g.active]; }, gid);
  check('Super+` moves to the next tab', act2 !== act, act2);
  await liveChecks('groups');
  await page.keyboard.press('Alt+Shift+G');
  await wait(400);
  await liveChecks('leave group');

  /* ---------- resize on border ---------- */
  R = await rects();
  const w2 = Object.keys(R).sort((a, b) => R[a].x - R[b].x);
  const a0 = R[w2[0]];
  const bx = a0.x + a0.w + 2, by = a0.y + a0.h / 2;
  await move(bx, by);
  await wait(60);
  const cur = await ev(() => document.querySelector('#screen').style.cursor);
  check('the border shows a resize cursor', /resize/.test(cur), cur);
  await page.mouse.down();
  await move(bx + 160, by, 8);
  await page.mouse.up();
  await wait(500);
  const R2 = await rects();
  // the divider follows the pointer: the column on its right starts 160 px later
  const rightOf = w2.filter(id => R[id] && R[id].x > a0.x + a0.w).sort((p, q) => R[p].x - R[q].x).pop();
  check('dragging the border moves that divider with the pointer', rightOf && Math.abs(R2[rightOf].x - R[rightOf].x - 160) < 3, `${rightOf}: ${R[rightOf]?.x.toFixed(0)} → ${R2[rightOf]?.x.toFixed(0)}`);
  await shot('40-border-resized');
  await liveChecks('resize');

  /* ---------- Super+drag: the preview is the landing ---------- */
  const R3 = await rects();
  const k3 = Object.keys(R3);
  await move(...centre(R3[k3[0]]));
  await page.keyboard.down('Alt');
  await page.mouse.down();
  const tgt = R3[k3[k3.length - 1]];
  await move(tgt.x + tgt.w * .5, tgt.y + tgt.h * .85, 10);
  await wait(100);
  await page.mouse.up();
  await page.keyboard.up('Alt');
  await wait(500);
  const land = await ev(() => decklab.checks().find(r => r.id === 'landing'));
  check('Super+drag lands where the preview showed', land.ok && /super-drag/.test(land.detail), land.detail);

  /* ---------- options: master orientations, workspace animations, config block ---------- */
  for (const o of ['left', 'right', 'top', 'bottom', 'center']) {
    await ev(o => { decklab.setP('layout', 'master'); decklab.setP('orientation', o); }, o);
    await ev(() => { for (const a of ['notes', 'mail']) decklab.launchApp(a); });
    await wait(450);
    await shot(`50-master-${o}`);
    await liveChecks(`master ${o}`);
    await ev(() => decklab.dispatch('killactive', ''));
    await ev(() => decklab.dispatch('killactive', ''));
  }
  await ev(() => { decklab.setP('layout', 'dwindle'); decklab.setP('preserveSplit', true); decklab.setP('smartSplit', true); });
  await wait(700);
  const conf = await ev(() => decklab.S.conf);
  check('options are written into the signed block', /dwindle:preserve_split = true/.test(conf) && /dwindle:smart_split = true/.test(conf) && /windowrulev2 = float, class:\^\(calc\)\$/.test(conf));
  await liveChecks('config written');
  for (const a of ['slidevert', 'slidefade', 'fade', 'none', 'slide']) {
    await ev(a => decklab.setP('wsAnim', a), a);
    await page.keyboard.press('Alt+2');
    await wait(a === 'none' ? 100 : 140);
    await shot(`55-ws-${a}`);
    await wait(500);
    await page.keyboard.press('Alt+1');
    await wait(600);
  }
  await liveChecks('workspace animations');

  /* ---------- rules ---------- */
  await ev(() => decklab.launchApp('calc'));
  await wait(400);
  const calc = await ev(() => Object.values(decklab.S.wm.windows).find(w => w.app === 'calc'));
  check('rule: calc floats at its size', calc && calc.floating && calc.float.w === 360 && calc.float.h === 520, JSON.stringify(calc?.float));
  await shot('60-rule-calc');
  await ev(() => decklab.dispatch('pin', ''));
  await page.keyboard.press('Alt+4');
  await wait(500);
  const pinned = await ev(() => Object.values(decklab.S.wm.windows).find(w => w.app === 'calc'));
  check('a pinned floating window follows the workspace', pinned.ws === 4, String(pinned.ws));
  await shot('61-pinned-ws4');
  await page.keyboard.press('Alt+1');
  await wait(300);

  /* ---------- Settings › Fenêtres: every group renders ---------- */
  await ev(() => decklab.openSurface('settings'));
  await wait(400);
  await page.locator('[data-stab="windows"]').click();
  for (const g of ['general', 'focus', 'dwindle', 'master', 'groups', 'workspaces', 'decoration', 'animations', 'rules']) {
    await page.locator(`[data-wtab="${g}"]`).click();
    await wait(250);
    await shot(`70-set-${g}`);
  }
  await page.locator('#newRule').click();
  await wait(200);
  const nr = await ev(() => decklab.P.rules.length);
  check('a rule can be added', nr === 3, String(nr));
  await ev(() => decklab.openSurface('controls'));
  await wait(300);
  for (const tab of ['binds', 'macros', 'commands', 'cards', 'hyprland']) {
    const b = page.locator(`[data-ctab="${tab}"]`);
    if (await b.count()) { await b.click(); await wait(200); }
  }
  await shot('75-controls-hyprland');
  await ev(() => decklab.closeSurface('deck'));
  await wait(300);

  /* ---------- the Deck: the hand, the stash, tokens (round 3) ---------- */
  await ev(() => decklab.dispatch('workspace', '1'));
  await wait(500);
  const noRun = await ev(() => document.querySelectorAll('#deck .run, #deck .dot.on, #deck .running').length);
  check('the Deck shows nothing about what runs', noRun === 0, String(noRun));
  const tok = await ev(() => [...document.querySelectorAll('#deck .card.mtoken')].length);
  check('modules are tokens by default', tok >= 3, String(tok));
  await shot('80-deck-tokens');
  // Super+Tab folds the focused window into the stash
  const before = await ev(() => ({ f: decklab.S.wm.focus, n: decklab.stashList().length }));
  await move(960, 500); await wait(150);
  const focused = await ev(() => decklab.S.wm.focus);
  await page.keyboard.press('Alt+Tab');
  await wait(140);
  await shot('81-folding');
  await wait(700);
  const st1 = await ev(id => ({ ws: decklab.S.wm.windows[id]?.ws, list: decklab.stashList(), card: !!document.querySelector(`#deck [data-key="stash:${id}"]`), vis: document.querySelector(`#deck [data-key="stash:${id}"]`)?.style.visibility, pocket: getComputedStyle(document.querySelector('#pocket')).display }), focused);
  check('Super+Tab stashes the focused window', st1.ws === 'stash' && st1.list.includes(focused), JSON.stringify(st1));
  check('its folded card lies in the pocket', st1.card && st1.vis !== 'hidden' && st1.pocket === 'block', JSON.stringify(st1));
  await shot('82-stashed');
  await liveChecks('stashed');
  // a workspace switch keeps the stash
  await ev(() => decklab.dispatch('workspace', '3'));
  await wait(400);
  const st2 = await ev(id => !!document.querySelector(`#deck [data-key="stash:${id}"]`), focused);
  check('the stash persists across workspaces', st2);
  // Super+Shift+Tab draws it here
  await page.keyboard.press('Alt+Shift+Tab');
  await wait(140);
  await shot('83-unfolding');
  await wait(700);
  const st3 = await ev(id => ({ ws: decklab.S.wm.windows[id]?.ws, active: decklab.S.wm.active, focus: decklab.S.wm.focus }), focused);
  check('Super+Shift+Tab draws it on the current workspace', st3.ws === st3.active && st3.focus === focused, JSON.stringify(st3));
  await liveChecks('drawn');
  // a brief Super+right click stashes the window under the cursor; a drag resizes
  R = await rects();
  let under = Object.keys(R)[0];
  if (under) {
    await move(...centre(R[under]));
    await page.keyboard.down('Alt');
    await page.mouse.down({ button: 'right' });
    const dg = await ev(() => JSON.stringify(decklab.drag));
    await page.mouse.up({ button: 'right' });
    await page.keyboard.up('Alt');
    await wait(700);
    // the window that took the press is the top one under the cursor (a floating calc may sit over the tile)
    const took = JSON.parse(dg || 'null')?.id;
    const st4 = await ev(id => decklab.S.wm.windows[id]?.ws, took);
    check('a brief Super+right click stashes the window under the cursor', took && st4 === 'stash', `${took}: ${st4} · ${dg}`);
    under = took;
    // clicking its folded card draws it back here
    const fb = await boxOf(`#deck [data-key="stash:${under}"]`);
    await page.mouse.click(fb.x + fb.width / 2, fb.y + fb.height / 2);
    await wait(700);
    const st5 = await ev(id => ({ ws: decklab.S.wm.windows[id]?.ws, active: decklab.S.wm.active }), under);
    check('clicking a folded card draws it here', st5.ws === st5.active, JSON.stringify(st5));
  } else check('a window under the cursor', false);
  // armed cards: join by default, launch when the card says so
  const nApp = () => ev(() => Object.values(decklab.S.wm.windows).filter(w => w.app === 'files').length);
  await ev(() => { decklab.dispatch('workspace', '5'); });
  await wait(400);
  const fc = await boxOf('#deck [data-key="files"]');
  const n0 = await nApp();
  await page.mouse.click(fc.x + fc.width / 2, fc.y + fc.height / 2); await wait(500);
  const n1 = await nApp();
  await page.mouse.click(fc.x + fc.width / 2, fc.y + fc.height / 2); await wait(500);
  const n2 = await nApp();
  check('an armed card in "join" launches once, then joins', n1 === Math.max(n0, 1) && n2 === n1, `${n0} → ${n1} → ${n2}`);
  await ev(() => decklab.setArmMode('files', 'launch'));
  await wait(200);
  const fc2 = await boxOf('#deck [data-key="files"]');
  await page.mouse.click(fc2.x + fc2.width / 2, fc2.y + fc2.height / 2); await wait(500);
  const n3 = await nApp();
  check('an armed card in "launch" opens a new instance', n3 === n2 + 1, `${n2} → ${n3}`);
  await ev(() => decklab.setArmMode('files', 'join'));

  /* ---------- context menu click-away: the hybrid sequence (J5) ---------- */
  const cardA = await boxOf('#deck [data-key="files"]'), cardB = await boxOf('#deck [data-key="terminal"]');
  const ctr = b => [b.x + b.width / 2, b.y + b.height / 2];
  await page.mouse.click(...ctr(cardA), { button: 'right' }); await wait(350);
  const sh1 = await ev(() => decklab.EXT.deck.kind === 'sheet' && decklab.EXT.deck.item?.key);
  check('right click on a card opens its sheet', sh1 === 'files', String(sh1));
  await shot('85-sheet');
  await page.mouse.click(...ctr(cardB), { button: 'right' }); await wait(350);
  const sh2 = await ev(() => decklab.EXT.deck.kind === 'sheet' && decklab.EXT.deck.item?.key);
  check('right click on another card opens that card’s sheet at once', sh2 === 'terminal', String(sh2));
  const w0 = await ev(() => Object.keys(decklab.S.wm.windows).length);
  await page.mouse.click(...ctr(cardA)); await wait(400);
  const sh3 = await ev(() => ({ k: decklab.EXT.deck.kind, n: Object.keys(decklab.S.wm.windows).length }));
  check('a click on a card only closes the menu', sh3.k !== 'sheet' && sh3.n === w0, JSON.stringify(sh3));
  await page.mouse.click(...ctr(cardA), { button: 'right' }); await wait(350);
  const sess2 = await boxOf('#bar [data-bar="session"]:not([data-power])');
  await page.mouse.click(sess2.x + sess2.width / 2, sess2.y + sess2.height / 2); await wait(400);
  const sh4 = await ev(() => ({ deck: decklab.EXT.deck.kind, bar: decklab.EXT.bar.kind }));
  check('a click on a Bar module only closes the menu', sh4.deck !== 'sheet' && !sh4.bar, JSON.stringify(sh4));
  await page.mouse.click(...ctr(cardA), { button: 'right' }); await wait(350);
  await page.keyboard.press('Escape'); await wait(300);
  const sh5 = await ev(() => decklab.EXT.deck.kind);
  check('Escape closes the menu from wherever the keyboard is', sh5 !== 'sheet', String(sh5));

  /* ---------- a panel rises from its token, content held still (J6) ---------- */
  const setTok = await boxOf('#deck [data-key="mod:settings"]');
  await page.mouse.click(...ctr(setTok));
  const pos = [];
  for (let i = 0; i < 6; i++) { await wait(70); pos.push(await ev(() => { const e = decklab.EXT.deck, r = e.inner.getBoundingClientRect(), s = e.el.getBoundingClientRect(); return { x: r.left, y: r.top, sw: s.width, sh: s.height }; })); if (i === 1) await shot('86-panel-rising'); }
  await wait(400);
  pos.push(await ev(() => { const e = decklab.EXT.deck, r = e.inner.getBoundingClientRect(), s = e.el.getBoundingClientRect(); return { x: r.left, y: r.top, sw: s.width, sh: s.height }; }));
  const last = pos[pos.length - 1];
  const still = pos.every(p => Math.abs(p.x - last.x) < 1.5 && Math.abs(p.y - last.y) < 1.5);
  const grew = pos[0].sw < last.sw * .6;
  check('a panel rises narrow from its token, then widens', grew, pos.map(p => `${p.sw.toFixed(0)}×${p.sh.toFixed(0)}`).join(' '));
  check('its content stays still while the edges reveal it', still, pos.map(p => `${p.x.toFixed(0)},${p.y.toFixed(0)}`).join(' '));
  await shot('87-panel-open');
  await liveChecks('panel open');
  await ev(() => decklab.closeSurface('deck'));
  await wait(500);

  /* ---------- J10: cards armed on this screen only ---------- */
  const probe = await ev(() => {
    const cand = ['notes', 'mail', 'photos', 'calc'].find(id => id in decklab.APP && !decklab.isArmed(id));
    return cand ? { id: cand, label: decklab.appName(decklab.APP[cand]) } : null;
  });
  check('an unarmed app exists to arm locally', !!probe, JSON.stringify(probe));
  if (probe) {
    await ev(it => decklab.openSurface('sheet', it), { kind: 'app', app: probe.id, label: probe.label });
    await wait(500);
    const clicked = await ev(() => {
      const b = [...document.querySelectorAll('.sheet .row')].find(x => /cet écran|this screen/.test(x.textContent));
      if (b) { b.click(); return true; }
      return false;
    });
    await wait(500);
    const st = await ev(id => ({
      common: decklab.S.hand.includes(id),
      local: (decklab.S.handLocal[decklab.S.screen] || []).includes(id),
      viewIdx: decklab.handView().indexOf(id),
      commonLen: decklab.S.hand.length,
      card: !!document.querySelector(`#deck [data-key="${id}"]`),
    }), probe.id);
    check('the sheet arms the card on this screen only', clicked && !st.common && st.local && st.card, JSON.stringify(st));
    check('the local card renders after the common hand', st.viewIdx >= st.commonLen, JSON.stringify(st));
    await shot('86-hand-local');
    await ev(it => decklab.openSurface('sheet', it), { kind: 'app', app: probe.id, label: probe.label });
    await wait(500);
    await ev(() => {
      const b = [...document.querySelectorAll('.sheet .row')].find(x => /Désarmer|Disarm/.test(x.textContent));
      if (b) b.click();
    });
    await wait(400);
    const gone = await ev(id => !decklab.isArmed(id) && !(decklab.S.handLocal[decklab.S.screen] || []).includes(id), probe.id);
    check('disarm removes the local card', gone, probe.id);
    // J10 scope: disarming here leaves the other screen's local card alone
    const scope = await ev(id => {
      const S = decklab.S, home = S.screen;
      decklab.armLocal(id); S.screen = 'side'; decklab.armLocal(id); S.screen = home;
      decklab.disarm(id);
      const r = { here: decklab.isArmed(id), side: decklab.isArmed(id, 'side') };
      S.screen = 'side'; decklab.disarm(id); S.screen = home;
      return r;
    }, probe.id);
    check('disarming a local card leaves the other screen\'s', !scope.here && scope.side, JSON.stringify(scope));
    // J10 reorder: a local card moves among the local ones, a common one among the common
    const order = await ev(() => {
      const S = decklab.S, apps = decklab.APP, free = Object.keys(apps).filter(k => !decklab.isArmed(k)).slice(0, 2);
      if (free.length < 2) return null;
      free.forEach(k => decklab.armLocal(k));
      decklab.placeHandKey(free[1], S.hand.length);
      const local = [...S.handLocal[S.screen]];
      const first = S.hand[0];
      decklab.placeHandKey(first, 999);
      const r = { local, free, commonEnd: S.hand[S.hand.length - 1] === first, stillCommon: S.hand.includes(first) && !local.includes(first) };
      decklab.placeHandKey(first, 0);
      free.forEach(k => decklab.disarm(k));
      return r;
    });
    check('a local card reorders among the local ones', !!order && order.local[0] === order.free[1] && order.local[1] === order.free[0], JSON.stringify(order));
    check('a common card past the end stays common', !!order && order.commonEnd && order.stillCommon, JSON.stringify(order));
    await liveChecks('hand-local');
  }

  /* ---------- two outputs: each its workspace, Bar, Deck; J10 by output ---------- */
  const outs0 = await ev(() => decklab.outputs());
  const side0 = outs0.find(o => o.id === 'side'), main0 = outs0.find(o => o.id === 'main');
  check('a second output, portrait, on its own workspace', outs0.length === 2 && side0.w === 1080 && side0.h === 1920 && side0.ws !== main0.ws, JSON.stringify(outs0));
  const sideBox = await page.locator('[data-out="side"]').boundingBox();
  await page.mouse.move(sideBox.x + sideBox.width / 2, sideBox.y + sideBox.height / 2, { steps: 6 });
  await wait(300);
  check('the cursor on the second output focuses it', (await ev(() => decklab.outputs().find(o => o.focused).id)) === 'side');
  const loc = await ev(() => {
    const id = Object.keys(decklab.APP).find(k => !decklab.isArmed(k, 'main') && !decklab.isArmed(k, 'side'));
    decklab.onOutput('side', () => decklab.armLocal(id));
    return id;
  });
  await wait(500);
  const seen = await ev(id => ({ side: !!document.querySelector(`[data-out="side"] #deck [data-key="${id}"]`), main: !!document.querySelector(`[data-out="main"] #deck [data-key="${id}"]`) }), loc);
  check('a card armed on the second output shows in its Deck only', seen.side && !seen.main, JSON.stringify({ loc, ...seen }));
  const common = await ev(() => document.querySelectorAll('[data-out="side"] #deck [data-key="files"]').length);
  check('the common hand shows on both outputs', common === 1);
  await shot('87-two-outputs');
  // Super+1 from the second output: workspace 1 is the first output's, the focus goes there
  await page.keyboard.down('Alt'); await page.keyboard.press(String(main0.ws)); await page.keyboard.up('Alt');
  await wait(400);
  const outs1 = await ev(() => decklab.outputs());
  check('a workspace shown elsewhere focuses its output, not a copy', outs1.find(o => o.id === 'main').focused && outs1.find(o => o.id === 'side').ws === side0.ws, JSON.stringify(outs1));
  await liveChecks('two-outputs');
  await ev(id => decklab.onOutput('side', () => decklab.disarm(id)), loc);
  /* ---------- step 2: carried across outputs ---------- */
  const sB = await page.locator('[data-out="side"]').boundingBox();
  const sideAt = [sB.x + sB.width / 2, sB.y + sB.height * .4];
  const grabFrom = async sel => {
    const c = await boxOf(sel);
    await page.mouse.move(c.x + c.width / 2, c.y + c.height / 2, { steps: 3 }); await page.mouse.down(); await wait(300);
    await page.mouse.move(c.x + c.width / 2, c.y - 80, { steps: 6 }); await wait(200);
  };
  const filesBefore = await ev(() => Object.values(decklab.S.wm.windows).filter(w => w.app === 'files').length);
  await grabFrom('[data-out="main"] #deck [data-key="files"]');
  await page.mouse.move(...sideAt, { steps: 20 }); await wait(400);
  const midC = await ev(() => ({ o: decklab.outputs().find(o => o.focused).id, t: decklab.gesture?.target?.kind }));
  await shot('88-card-carried');
  await page.mouse.up(); await wait(900);
  const filesOnSide = await ev(ws => Object.values(decklab.S.wm.windows).filter(w => w.app === 'files' && w.ws === ws).length, side0.ws);
  check('a card carried to the other output targets its desktop and launches there', midC.o === 'side' && midC.t === 'desktop' && filesOnSide >= 1 && (await ev(() => Object.values(decklab.S.wm.windows).filter(w => w.app === 'files').length)) === filesBefore + 1, JSON.stringify({ midC, filesOnSide }));
  const mv = await ev(() => { const id = Object.keys(decklab.APP).find(k => !decklab.isArmed(k, 'main') && !decklab.isArmed(k, 'side')); decklab.onOutput('side', () => decklab.armLocal(id)); return id; });
  await wait(600);
  await grabFrom(`[data-out="side"] #deck [data-key="${mv}"]`);
  const ff = await boxOf('[data-out="main"] #deck [data-key="firefox"]');
  await page.mouse.move(ff.x + ff.width, ff.y + ff.height / 2, { steps: 25 }); await wait(500);
  await page.mouse.up(); await wait(600);
  const moved = await ev(id => ({ main: (decklab.S.handLocal.main || []).includes(id), side: (decklab.S.handLocal.side || []).includes(id) }), mv);
  check('a local card carried into the other Deck becomes local there', moved.main && !moved.side, JSON.stringify({ mv, moved }));
  await ev(id => decklab.onOutput('main', () => decklab.disarm(id)), mv);
  // Super+drag a window across, then Escape: it goes home, every layout as it was
  const superDragTo = async (id, to) => {
    const r = await boxOf(`[data-out="main"] .win[data-win="${id}"]`);
    await page.mouse.move(r.x + r.width / 2, r.y + r.height / 2, { steps: 3 });
    await page.keyboard.down('Alt'); await page.mouse.down();
    await page.mouse.move(r.x + r.width / 2 + 30, r.y + r.height / 2, { steps: 4 });
    await page.mouse.move(...to, { steps: 25 }); await wait(400);
  };
  await page.mouse.move(...at(960, 540), { steps: 4 }); await wait(200);
  const mainWs = (await ev(() => decklab.outputs()))[0].ws;
  const mainOrder = await ev(ws => JSON.stringify({ ...decklab.S.wm.ws[ws], lastFocus: null }), mainWs);
  const victim = await ev(ws => Object.values(decklab.S.wm.windows).find(w => w.ws === ws && !w.floating).id, mainWs);
  await superDragTo(victim, sideAt);
  const carried = await ev(id => decklab.S.wm.windows[id].ws, victim);
  await page.keyboard.press('Escape'); await page.mouse.up(); await page.keyboard.up('Alt'); await wait(400);
  const back = await ev(([id, ws]) => ({ ws: decklab.S.wm.windows[id].ws, order: JSON.stringify({ ...decklab.S.wm.ws[ws], lastFocus: null }) }), [victim, mainWs]);
  check("a window carried across and cancelled goes home exactly", carried === side0.ws && back.ws === mainWs && back.order === mainOrder, JSON.stringify({ carried, back: back.ws }));
  await page.mouse.move(...at(960, 540), { steps: 4 }); await wait(200);
  await superDragTo(victim, sideAt);
  await page.mouse.up(); await page.keyboard.up('Alt'); await wait(500);
  check('a window carried across and dropped joins that output\'s workspace', (await ev(id => decklab.S.wm.windows[id].ws, victim)) === side0.ws);
  await shot('89-window-carried');
  await liveChecks('carried');
  /* ---------- BAR-03A: the Bar shown on hover (the shell's default) ---------- */
  await ev(() => decklab.setP('barReveal', 'hover'));
  await page.mouse.move(...at(960, 540), { steps: 4 }); await wait(1100);
  const barT = () => ev(() => document.querySelector('[data-out="main"] #bar').style.transform);
  const winX = () => ev(() => Math.min(...Object.values(decklab.onOutput('main', () => decklab.rects)).map(r => r.x)));
  const barHid = await barT(), x0w = await winX();
  await page.mouse.move(...at(3, 540), { steps: 4 }); await wait(700);
  const outT = await barT(), x1w = await winX();
  check('the Bar hides and comes out at its edge, over the windows', /translateX\(-/.test(barHid) && outT === '' && Math.abs(x1w - x0w) < 1, JSON.stringify({ barHid, outT, x0w, x1w }));
  await page.mouse.move(...at(960, 540), { steps: 4 }); await wait(1100);
  await ev(() => decklab.setP('barRevealReserves', true));
  await page.mouse.move(...at(3, 540), { steps: 4 }); await wait(900);
  const x2w = await winX();
  check('a Bar set to reserve pushes the windows aside while out', x2w > x0w + 20, JSON.stringify({ x0w, x2w }));
  await shot('90-bar-hover');
  await page.mouse.move(...at(960, 540), { steps: 4 }); await wait(1100);
  check('back in, it reserves nothing', Math.abs((await winX()) - x0w) < 1);
  await ev(() => { decklab.setP('barRevealReserves', false); decklab.setP('barReveal', 'always'); });
  await liveChecks('bar-hover');
  /* ---------- B: the module panels in one envelope, opened on hover ---------- */
  await ev(() => decklab.setP('barPanelOpen', 'hover'));
  await page.mouse.move(...at(960, 540), { steps: 3 }); await wait(300);
  const clk = await boxOf('[data-out="main"] #bar [data-bar="clock"]');
  await page.mouse.move(clk.x + clk.width / 2, clk.y + clk.height / 2, { steps: 4 });
  await wait(700);
  const envA = await ev(() => decklab.onOutput('main', () => ({ kind: decklab.EXT.bar.kind, tabs: document.querySelectorAll('[data-out="main"] .surf[data-slot="bar"] [data-envtab]').length })));
  check('hovering a module opens its panel in the envelope, with its tabs', envA.kind === 'clock' && envA.tabs === 5, JSON.stringify(envA));
  const stB = await boxOf('[data-out="main"] #bar [data-bar="status"]');
  await page.mouse.move(stB.x + stB.width / 2, stB.y + stB.height / 2, { steps: 4 });
  let minExt = Infinity;
  for (let i = 0; i < 10; i++) { await wait(60); minExt = Math.min(minExt, await ev(() => decklab.onOutput('main', () => decklab.EXT.bar.ext.v))); }
  const envB = await ev(() => decklab.onOutput('main', () => decklab.EXT.bar.kind));
  check('hovering another module moves the envelope to it without closing', envB === 'status' && minExt > 100, JSON.stringify({ envB, minExt }));
  await shot('91-envelope');
  await ev(() => decklab.setP('barPanels', 'perModule'));
  const clk2 = await boxOf('[data-out="main"] #bar [data-bar="clock"]');
  await page.mouse.move(clk2.x + clk2.width / 2, clk2.y + clk2.height / 2, { steps: 4 });
  minExt = Infinity;
  for (let i = 0; i < 10; i++) { await wait(60); minExt = Math.min(minExt, await ev(() => decklab.onOutput('main', () => decklab.EXT.bar.ext.v))); }
  check('one panel per module: the next one comes out afresh', minExt < 150, String(minExt));
  await ev(() => { decklab.setP('barPanels', 'envelope'); decklab.setP('barPanelOpen', 'click'); decklab.closeSurface('bar'); });
  await page.mouse.move(...at(960, 540), { steps: 3 }); await wait(400);
  await liveChecks('envelope');
  /* ---------- Settings: the shell's categories and pages ---------- */
  const pages = await ev(() => decklab.onOutput('main', () => {
    decklab.openSurface('settings');
    const nav = [...document.querySelectorAll('[data-out="main"] .setnav [data-stab]')].map(b => b.dataset.stab);
    const cats = document.querySelectorAll('[data-out="main"] .setnav h5').length;
    return { nav, cats };
  }));
  check('Settings has the shell\'s 5 categories and every page', pages.cats === 5 && pages.nav.length === 23, JSON.stringify(pages));
  for (const pg of pages.nav) { await page.locator(`[data-out="main"] [data-stab="${pg}"]`).click(); await wait(60); }
  await page.locator('[data-out="main"] [data-stab="display"]').click(); await wait(500);
  const mons = await ev(() => document.querySelectorAll('[data-out="main"] .monmap .mon').length);
  check('Affichage draws every output', mons === 2, String(mons));
  await shot('93-settings-display');
  await liveChecks('settings-pages');
  await ev(() => decklab.closeSurface('deck'));
  await wait(300);
  // the stash: a folded card drawn out passes in front of the pocket's lip, and stays inside the material
  await ev(() => decklab.onOutput('main', () => { const id = Object.values(decklab.S.wm.windows).find(w => w.ws === decklab.S.wm.active)?.id; if (id) decklab.stashWin(id); }));
  await wait(800);
  const fold = await boxOf('[data-out="main"] #deck .card.folded');
  await page.mouse.move(fold.x + fold.width / 2, fold.y + fold.height / 2, { steps: 4 }); await wait(600);
  const sz = await ev(() => {
    const h = document.querySelector('[data-out="main"] #deck .card:not(.folded):not(.mtoken)');
    const f = document.querySelector('[data-out="main"] #deck .card.folded');
    return { hand: [h.offsetWidth, h.offsetHeight], fold: [f.offsetWidth, f.offsetHeight] };
  });
  check('a cache card is the hand card\'s size, not a half card', sz.hand[0] === sz.fold[0] && sz.hand[1] === sz.fold[1], JSON.stringify(sz));
  await shot('92-stash-drawn-out');
  await liveChecks('stash-drawn-out');
  await page.mouse.move(...at(960, 540), { steps: 3 }); await wait(300);
  await ev(() => decklab.setP('screen2', 'landscape'));
  await wait(300);
  const outs2 = await ev(() => decklab.outputs());
  check('the second output takes the chosen form', outs2.length === 2 && outs2[1].w === 1920 && outs2[1].h === 1080, JSON.stringify(outs2));
  await ev(() => decklab.setP('screen2', 'off'));
  await wait(300);
  check('off leaves one output', (await ev(() => decklab.outputs().length)) === 1);
  await ev(() => decklab.setP('screen2', 'portrait'));
  await wait(400);
  await page.mouse.move(...at(960, 540), { steps: 4 });
  await wait(200);

  /* ---------- close on grab: surfaces around a grabbed appcard ---------- */
  // grabbed from the Deck strip: the open panel closes at the grab
  await ev(() => decklab.openSurface('settings'));
  await wait(600);
  const cgStrip1 = await boxOf('#deck [data-key="files"]');
  await page.mouse.move(...ctr(cgStrip1), { steps: 4 });
  await page.mouse.down();
  await page.mouse.move(cgStrip1.x + cgStrip1.width / 2, cgStrip1.y - 90, { steps: 8 }); // breakout: grabbed & held
  await wait(500);
  const cgK1 = await ev(() => decklab.EXT.deck.kind);
  check('grabbing a Deck card closes the open panel', cgK1 !== 'settings', String(cgK1));
  await page.keyboard.press('Escape'); await wait(300); await page.mouse.up();
  // grabbed inside the AppStack: it stays open inside, closes on exit
  await ev(() => decklab.openSurface('appstack'));
  await wait(800);
  const cgAcard = await boxOf('.acard');
  await page.mouse.move(...ctr(cgAcard), { steps: 4 });
  await page.mouse.down();
  await wait(800); // hold grab: no movement, the pointer stays inside the panel
  const cgK2 = await ev(() => decklab.EXT.deck.kind);
  check('the AppStack stays open while its card is held inside', cgK2 === 'appstack', String(cgK2));
  await move(960, 300, 10);
  await wait(600);
  const cgK3 = await ev(() => decklab.EXT.deck.kind);
  check('leaving the AppStack bounds closes it', cgK3 !== 'appstack', String(cgK3));
  await page.keyboard.press('Escape'); await wait(300); await page.mouse.up();
  // option off: the panel stays open, as before
  await ev(() => decklab.setP('closeOnGrab', false));
  await ev(() => decklab.openSurface('settings'));
  await wait(600);
  const cgStrip2 = await boxOf('#deck [data-key="files"]');
  await page.mouse.move(...ctr(cgStrip2), { steps: 4 });
  await page.mouse.down();
  await page.mouse.move(cgStrip2.x + cgStrip2.width / 2, cgStrip2.y - 90, { steps: 8 });
  await wait(500);
  const cgK4 = await ev(() => decklab.EXT.deck.kind);
  check('with the option off, the panel stays open on grab', cgK4 === 'settings', String(cgK4));
  await page.keyboard.press('Escape'); await wait(300); await page.mouse.up();
  await ev(() => decklab.setP('closeOnGrab', true));
  await ev(() => decklab.closeSurface('deck'));
  await wait(500);
  await liveChecks('close-on-grab');

  /* ---------- super+drag a window: live reflow, right-click cancels ---------- */
  await ev(() => decklab.dispatch('workspace', '3'));
  await wait(400);
  await ev(() => decklab.launchApp('files'));
  await ev(() => decklab.launchApp('terminal'));
  await ev(() => decklab.launchApp('code'));
  await wait(900);
  const dragState = await ev(() => {
    const ids = Object.values(decklab.S.wm.windows).filter(w => w.ws === 3 && !w.floating).map(w => w.id);
    const r = decklab.rects;
    return { ids, order: JSON.stringify(decklab.S.wm.ws[3].order), rects: ids.map(id => r[id]).filter(Boolean) };
  });
  check('tiles on workspace 3 to drag', dragState.ids.length >= 2, JSON.stringify(dragState.ids));
  if (dragState.ids.length >= 2) {
    const a = dragState.rects[0], b = dragState.rects[2];
    await page.keyboard.down('Alt');
    await move(a.x + a.w / 2, a.y + a.h / 2, 4);
    await page.mouse.down();
    await move(b.x + b.w / 2, b.y + b.h / 2, 12);
    await wait(350);
    const during = await ev(([id, px, py]) => {
      const r = decklab.rects[id];
      return {
        order: JSON.stringify(decklab.S.wm.ws[3].order),
        drag: !!decklab.drag,
        follows: r ? Math.abs(r.x + r.w / 2 - px) < 60 && Math.abs(r.y + r.h / 2 - py) < 60 : false,
        hint: !!(decklab.drag && decklab.drag.hint),
      };
    }, [dragState.ids[0], b.x + b.w / 2, b.y + b.h / 2]);
    check('the mosaic reflows live under the cursor', during.order !== dragState.order, `${dragState.order} -> ${during.order}`);
    check('the dragged window follows the pointer', during.follows && during.drag, JSON.stringify(during));
    await page.mouse.down({ button: 'right' });
    await page.mouse.up({ button: 'right' });
    await wait(400);
    const after = await ev(() => ({ order: JSON.stringify(decklab.S.wm.ws[3].order), drag: !!decklab.drag }));
    check('a right click cancels the move and restores the layout', !after.drag && after.order === dragState.order, JSON.stringify({ after, before: dragState.order }));
    await page.mouse.up();
    await page.keyboard.up('Alt');
    await wait(400);
    await liveChecks('drag-cancel');
  }

  /* ---------- audit round: a control lives under the drag, a toast leaves ---------- */
  await ev(() => { decklab.S.settingsTab = 'deck'; decklab.openSurface('settings'); });
  await wait(700);
  const sl = await ev(() => {
    const i = document.querySelector('.surf[data-slot="deck"] input[type=range]');
    if (!i) return null;
    i.dataset.audit = 'one';
    const r = i.getBoundingClientRect();
    return { x: r.x, y: r.y, w: r.width, h: r.height };
  });
  check('the settings panel exposes a slider', !!sl, JSON.stringify(sl));
  if (sl) {
    const y = sl.y + sl.h / 2;
    await page.mouse.move(sl.x + 4, y);
    await page.mouse.down();
    const ids = [];
    for (let k = 1; k <= 4; k++) {
      await page.mouse.move(sl.x + 4 + (sl.w - 8) * k / 4, y, { steps: 3 });
      await wait(60);
      ids.push(await ev(() => { const i = document.querySelector('.surf[data-slot="deck"] input[type=range]'); return i ? (i.dataset.audit === 'one' ? 'same' : 'new') : 'gone'; }));
    }
    await page.mouse.up();
    check('a slider survives the drag that edits it', ids.every(x => x === 'same'), JSON.stringify(ids));
    await ev(() => decklab.closeSurface('deck'));
    await wait(300);
  }
  const toastTrace = await ev(async () => {
    const free = ['notes', 'mail', 'photos'].find(id => !decklab.isArmed(id));
    if (free) decklab.arm(free);
    let sawOut = false;
    const t0 = performance.now();
    while (performance.now() - t0 < 5200) {
      const n = document.querySelector('#toasts .toast');
      if (n && n.classList.contains('out')) sawOut = true;
      await new Promise(r => setTimeout(r, 60));
    }
    return { sawOut, left: document.querySelectorAll('#toasts .toast').length };
  });
  check('a toast leaves with an exit, not a cut', toastTrace.sawOut && toastTrace.left === 0, JSON.stringify(toastTrace));

  /* ---------- the dispatchers, at random, keep every promise ---------- */
  const fuzz = await ev(() => {
    let seed = 99; const r = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 2 ** 32;
    const D = [['killactive', ''], ['togglefloating', ''], ['pseudo', ''], ['pin', ''], ['centerwindow', ''], ['togglesplit', ''], ['swapsplit', ''],
      ['resizeactive', '60 -30'], ['togglegroup', ''], ['changegroupactive', 'f'], ['moveoutofgroup', ''], ['moveintogroup', 'l'], ['moveintogroup', 'r'],
      ['cyclenext', ''], ['focuscurrentorlast', ''], ['workspace', 'e+1'], ['workspace', 'previous'], ['workspace', '2'], ['movetoworkspace', '3'],
      ['movetoworkspacesilent', '1'], ['togglespecialworkspace', ''], ['fullscreen', '1'], ['movefocus', 'l'], ['movefocus', 'd'], ['movewindow', 'r'],
      ['layoutmsg', 'swapwithmaster'], ['layoutmsg', 'orientationnext']];
    const apps = ['notes', 'mail', 'files', 'terminal', 'photos'];
    const fails = [];
    for (let i = 0; i < 400; i++) {
      // at most 10 tiles a workspace: deeper, a dwindle tile is under a pixel (as in Hyprland)
      const here = Object.values(decklab.S.wm.windows).filter(w => w.ws === decklab.S.wm.active && !w.floating).length;
      if (r() < .25 && here < 10) decklab.launchApp(apps[Math.floor(r() * apps.length)]);
      else if (here >= 10) decklab.dispatch('killactive', '');
      else { const [d, a] = D[Math.floor(r() * D.length)]; decklab.dispatch(d, a); }
      if (i % 50 === 25) decklab.setP('layout', decklab.P.layout === 'dwindle' ? 'master' : 'dwindle');
      const bad = decklab.checks().filter(x => ['wm', 'focusVisible', 'keyboardNode'].includes(x.id) && !x.ok);
      if (bad.length) {
        const wm = decklab.S.wm, id = (bad[0].detail.match(/w\d+/) || [])[0], w = id && wm.windows[id];
        const ws = w ? wm.ws[w.ws] : null;
        fails.push(`${i}: ${bad.map(b => b.id + ' ' + b.detail).join(' | ')} · layout ${decklab.P.layout} · n ${Object.keys(wm.windows).length} · ${JSON.stringify({ w, order: ws?.order, nmaster: ws?.nmaster, orientation: ws?.orientation, fs: ws?.fullscreen })}`);
        break;
      }
    }
    decklab.setP('layout', 'dwindle');
    return fails;
  });
  check('400 random dispatches keep the tiles, the focus and the keyboard valid', !fuzz.length, fuzz.join(' / '));
  await wait(600);
  await shot('80-after-fuzz');

  /* ---------- the layout memory survives a reload ---------- */
  await wait(900); // the debounced save
  const beforeReload = await ev(() => ({ order: JSON.stringify(decklab.S.wm.ws[3].order || []), n: Object.keys(decklab.S.wm.windows).length, active: decklab.S.wm.active }));
  await page.reload();
  await page.waitForTimeout(1400);
  const afterReload = await ev(() => ({ order: JSON.stringify(decklab.S.wm.ws[3].order || []), n: Object.keys(decklab.S.wm.windows).length, active: decklab.S.wm.active }));
  check('every workspace keeps its layout across a reload', afterReload.order === beforeReload.order && afterReload.n === beforeReload.n && afterReload.active === beforeReload.active, JSON.stringify({ beforeReload, afterReload }));

  /* ---------- Super+hold: a window becomes a card in the hand ---------- */
  await ev(() => decklab.resetLayout());
  await wait(700);
  let HR = await rects();
  const hk = Object.keys(HR).sort((a, b) => HR[a].x - HR[b].x || HR[a].y - HR[b].y);
  const hid = hk[0], hr0 = HR[hid];
  await move(...centre(hr0));
  await page.keyboard.down('Alt');
  await page.mouse.down();
  await wait(260);
  const ring = await ev(() => getComputedStyle(document.querySelector('#holdRing')).display);
  await shot('95-winhold-ring');
  await wait(450);
  const grabbed = await ev(id => ({ g: decklab.gesture?.phase, from: decklab.gesture?.source?.pile, ws: decklab.S.wm.windows[id]?.ws }), hid);
  await shot('96-winhold-card');
  check('Super+hold fills a timer ring, then the window is a card in the hand', ring === 'block' && grabbed.g === 'grabbed' && grabbed.from === 'desktop' && grabbed.ws === 'stash', JSON.stringify({ ring, ...grabbed }));
  // released on nothing (Escape): it unfolds back exactly where it was
  await page.keyboard.up('Alt');
  await page.keyboard.press('Escape');
  await wait(800);
  HR = await rects();
  const backOk = HR[hid] && Math.abs(HR[hid].x - hr0.x) < 2 && Math.abs(HR[hid].y - hr0.y) < 2 && Math.abs(HR[hid].w - hr0.w) < 2;
  await page.mouse.up();
  check('Escape gives the window back its exact place', backOk, JSON.stringify({ before: hr0, after: HR[hid] }));
  // held again, dropped in the pocket: it stays stashed
  await move(...centre(HR[hid]));
  await page.keyboard.down('Alt'); await page.mouse.down(); await wait(750); await page.keyboard.up('Alt');
  const pk = await boxOf('#deck .card');
  await page.mouse.move(pk.x + pk.width / 2, pk.y + pk.height / 2, { steps: 8 });
  await wait(200);
  await page.mouse.up();
  await wait(800);
  const st = await ev(id => ({ ws: decklab.S.wm.windows[id]?.ws, card: !!document.querySelector(`#deck [data-key="stash:${id}"]`) }), hid);
  check('dropped in the Deck, the held window stays in the stash', st.ws === 'stash' && st.card, JSON.stringify(st));
  // no modifier: the ring alone turns a window into a card; a right click
  // sends the held card to the cache without aiming at the Deck
  HR = await rects();
  const plainId = Object.keys(HR).find(id => id !== hid);
  if (plainId) {
    await move(...centre(HR[plainId]));
    await page.mouse.down();
    await wait(650);
    const plain = await ev(() => ({ phase: decklab.gesture?.phase, from: decklab.gesture?.source?.pile, ring: getComputedStyle(document.querySelector('#holdRing')).display }));
    check('click and hold alone turns a window into a card in the hand', plain.phase === 'grabbed' && plain.from === 'desktop', JSON.stringify(plain));
    await page.mouse.down({ button: 'right' }); await page.mouse.up({ button: 'right' });
    await wait(900);
    const rc = await ev(id => ({ phase: decklab.gesture?.phase ?? null, list: decklab.stashList(), card: !!document.querySelector(`#deck [data-key="stash:${id}"]`), ws: decklab.S.wm.windows[id].ws }), plainId);
    check('a right click puts the held card in the cache', rc.phase === null && rc.list.includes(plainId) && rc.card && rc.ws === 'stash', JSON.stringify(rc));
    await page.mouse.up();
    await wait(400);
  } else check('a window is free for the plain hold', false, JSON.stringify(Object.keys(HR)));
  await liveChecks('window held as a card');

  /* ---------- motion contracts and stash forms ---------- */
  await ev(() => decklab.resetLayout());
  await wait(600);
  const rs = await ev(() => ({ n: Object.keys(decklab.S.wm.windows).length, active: decklab.S.wm.active }));
  check('« Revenir au départ » brings the starting windows back', rs.n === 6 && rs.active === 1, JSON.stringify(rs));
  await ev(() => { for (const a of ['files', 'code', 'firefox', 'discord']) decklab.launchApp(a); });
  await wait(600);
  // one object, one flight: drawing a window while it still folds takes over from where it is
  const wid = await ev(() => decklab.S.wm.focus);
  await ev(id => decklab.stashWin(id), wid);
  await wait(120);
  const mid = await ev(() => decklab.flights[0]);
  await ev(id => decklab.drawFolded(id, decklab.S.wm.active, null), wid);
  await wait(16);
  const took = await ev(() => decklab.flights);
  const jump = mid && took[0] ? Math.hypot(took[0].rect.x - mid.rect.x, took[0].rect.y - mid.rect.y) : -1;
  check('an interrupted fold turns back from where it is, one flight', took.length === 1 && took[0].c === 'deck.stash.card->desktop.window' && jump >= 0 && jump < 60, `${mid?.c} → ${took[0]?.c}, ${jump.toFixed(1)} px`);
  check('a flight never animates opacity', [mid, ...took].every(f => !f || !f.op), JSON.stringify([mid?.op, took[0]?.op]));
  await wait(700);
  await ev(() => { for (const id of Object.keys(decklab.S.wm.windows).filter(i => decklab.S.wm.windows[i].ws !== 'stash').slice(0, 6)) decklab.stashWin(id); });
  await wait(1000);
  await move(100, 300);
  const widths = {};
  for (const f of ['pile', 'perApp', 'sleeve', 'spines', 'row']) {
    await ev(f => decklab.setP('stashForm', f), f);
    await wait(600);
    widths[f] = await ev(() => Math.round(document.querySelector('#pocket').getBoundingClientRect().width / (document.querySelector('#screen').getBoundingClientRect().width / 1920)));
    await shot('90-stash-' + f);
  }
  check('the pack and the spines keep the stash about one card wide', widths.pile < 110 && widths.spines < 110 && widths.row > 2.5 * widths.pile, JSON.stringify(widths));
  await ev(() => decklab.setP('stashForm', 'pile'));
  await liveChecks('stash forms');

  const misses = await ev(() => decklab.misses());
  check('no text without a translation (fr)', !misses.length, misses.join(', '));
  await ev(() => decklab.setP('lang', 'en'));
  await ev(() => decklab.openSurface('settings'));
  await wait(400);
  await shot('85-settings-en');
  const misses2 = await ev(() => decklab.misses());
  check('no text without a translation (en)', !misses2.length, misses2.join(', '));

  check('no page errors', !errors.length, errors.slice(0, 5).join(' | '));
  const failed = results.filter(r => !r.ok).length;
  console.log(`\n${results.length - failed} / ${results.length} passed`);
  await browser.close();
  process.exit(failed ? 1 : 0);
})();
