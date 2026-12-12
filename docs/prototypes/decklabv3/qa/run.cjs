// decklabv3 — asserting QA in a headless browser. Exit code 1 on any failure.
//   node qa/run.cjs <out-dir> [playwright-core path] [chromium path]
//   (or DECKLAB_PLAYWRIGHT, DECKLAB_CHROME; QA_FUZZ_SEED picks the fuzz;
//   QA_ARIA_UPDATE=1 rewrites the ARIA baseline in qa/aria/, to be read
//   before it is committed)
const path = require('path');
const fs = require('fs');
const PW = process.argv[3] || process.env.DECKLAB_PLAYWRIGHT || '/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core';
const CHROME = process.argv[4] || process.env.DECKLAB_CHROME || process.env.HOME + '/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell';
const OUT = process.argv[2] || 'qa-out';
const PAGE = 'file://' + path.resolve(__dirname, '../../decklabv3.html');
const { chromium } = require(PW);

const results = [];
const check = (name, ok, detail = '') => { results.push({ name, ok: !!ok }); console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? '  — ' + detail : ''}`); };

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const browser = await chromium.launch({ executablePath: CHROME });
  const page = await browser.newPage({ viewport: { width: 1600, height: 900 } });
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
  await page.goto(PAGE);
  await page.waitForTimeout(600);
  const ev = (fn, arg) => page.evaluate(fn, arg);
  // the earlier sections assume a Bar always shown, panels on click (as v2's QA),
  // and no pointer focus: the cursor model has its own section at the end
  await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); decklab.setPref('cursorScope', 'none'); });
  await page.waitForTimeout(300);
  const shot = n => page.screenshot({ path: `${OUT}/${n}.png` });
  const live = async label => {
    for (const row of await ev(() => decklab.checks())) check(`${label}: ${row.name}`, !row.errors.length, row.errors.slice(0, 2).join('; '));
  };

  // ---- 8t T5 (Q-18): the ARIA baseline. A fresh lab, in its own context
  // (no seed, no stored state), and the tree of roles and names of its key
  // surfaces, compared exactly with qa/aria/*.yml; the time is normalised ----
  {
    const ARIA = path.resolve(__dirname, 'aria'), update = process.env.QA_ARIA_UPDATE === '1';
    const ctxA = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    const pa = await ctxA.newPage();
    await pa.goto(PAGE); await pa.waitForTimeout(800);
    const norm = t => t.replace(/\b\d{1,2}:\d{2}\b/g, 'HH:MM');
    const base = async (name, sel) => {
      const seen = norm(await pa.locator(sel).first().ariaSnapshot()) + '\n', file = path.join(ARIA, `${name}.yml`);
      if (update) { fs.mkdirSync(ARIA, { recursive: true }); fs.writeFileSync(file, seen); }
      const want = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : null;
      if (want !== seen) fs.writeFileSync(path.join(OUT, `aria-${name}.yml`), seen);
      const a = (want || '').split('\n'), b = seen.split('\n'), i = a.findIndex((l, k) => l !== b[k]);
      check(`8t T5: the ARIA tree of ${name} is the baseline's`, want === seen, want === null ? `no baseline ${name}.yml` : `line ${i + 1}: « ${a[i] ?? ''} » became « ${b[i] ?? ''} »`);
    };
    await base('output', '[data-out=main]');
    await pa.evaluate(() => decklab.openSheet('card.main.1')); await pa.waitForTimeout(300);
    await base('sheet', '[data-entity="sheet.card.main.1"]');
    await pa.keyboard.press('Escape'); await pa.waitForTimeout(200);
    await pa.evaluate(() => decklab.toggleAppStack('main')); await pa.waitForTimeout(400);
    await base('appstack', '[data-out=main] .appstack');
    await pa.keyboard.press('Escape'); await pa.waitForTimeout(200);
    await pa.evaluate(() => decklab.openSettings('card.main.module.settings')); await pa.waitForTimeout(400);
    await base('settings', '[data-entity="panel.main.settings"]');
    await pa.waitForTimeout(600);
    await base('sidebar', '#side');
    await ctxA.close();
  }

  // Q-05 A: one output at start; the QA switches the portrait one on (the rest
  // of the run is about two outputs, the section 8k switches it off and on)
  check('one output at start (Q-05 A)', (await page.locator('.out').count()) === 1 && await ev(() => Object.keys(decklab.scene().outputs).join() === 'main'));
  await ev(() => decklab.setOutput('side', true));
  await page.waitForTimeout(400);
  check('two outputs are drawn', (await page.locator('.out').count()) === 2);
  // the matter covers the frame and the Deck only: inside the hole, the pixels
  // are the same with the matter shown or hidden (its painter, whichever: the
  // SVG layer, or the WebGL canvas that since M5 composes the wallpaper too)
  {
    const r = await page.locator('[data-out=main] .win').first().boundingBox();
    const clip = { x: r.x + 20, y: r.y + 4, width: 120, height: 40 };
    const a = await page.screenshot({ clip });
    await ev(() => document.querySelectorAll('.matter, .mattergl').forEach(n => { n.style.visibility = 'hidden'; }));
    const b2 = await page.screenshot({ clip });
    await ev(() => document.querySelectorAll('.matter, .mattergl').forEach(n => { n.style.visibility = ''; }));
    check('the matter leaves the hole untouched', a.equals(b2));
    const fr = await page.locator('[data-out=main]').boundingBox();
    const edge = { x: fr.x + 1, y: fr.y + fr.height / 2, width: 3, height: 20 };
    const c1 = await page.screenshot({ clip: edge });
    await ev(() => document.querySelectorAll('.matter, .mattergl').forEach(n => { n.style.visibility = 'hidden'; }));
    const c2 = await page.screenshot({ clip: edge });
    await ev(() => document.querySelectorAll('.matter, .mattergl').forEach(n => { n.style.visibility = ''; }));
    check('the matter is drawn on the frame', !c1.equals(c2));
  }
  check('every Bar module and card carries the role of its kind', await ev(() =>
    [...document.querySelectorAll('[data-kind=module],[data-kind=card]')].every(n => n.getAttribute('role') === 'button' && n.getAttribute('aria-label'))));
  check('the Bar and the Deck are toolbars', await ev(() =>
    [...document.querySelectorAll('[data-kind=bar],[data-kind=deck]')].every(n => n.getAttribute('role') === 'toolbar')));
  check('the Bar modules keep their order', await ev(() => [...document.querySelectorAll('[data-out=main] [data-kind=module]')].map(n => n.dataset.module).join() === 'session,workspaces,clock,status,notifs'));
  const nameCut = () => ev(() => [...document.querySelectorAll('.card .nm')].filter(n => n.style.display !== 'none' && n.getBoundingClientRect().width > n.parentElement.getBoundingClientRect().width + 0.5).length);
  check('no card name pokes out of its card', (await nameCut()) === 0);
  await live('at rest');
  await shot('01-rest');

  // the hover wave: the shape follows the animated cards, with no topology revision
  const before = await ev(() => decklab.store.topologyRevision), logAt = await ev(() => decklab.store.log.length);
  const card = page.locator('[data-entity="card.main.2"]');
  const b = await card.boundingBox();
  await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 6 });
  await page.waitForTimeout(500);
  await live('hover on the second card');
  check('no card name pokes out of its card while hovering', (await nameCut()) === 0);
  check('the hovered card shows its name whole', await ev(() => document.querySelector('[data-entity="card.main.2"] .nm').style.display !== 'none'));
  check('the hover wave is a motion: no topology revision', (await ev(() => decklab.store.topologyRevision)) === before,
    JSON.stringify(await ev(n => decklab.store.log.slice(n).filter(e => e.cls === 'topology' || e.topology).map(e => `${e.type} ${e.id || ''}`), logAt)));
  await shot('02-hover-second-card');
  for (const i of [1, 4, 6]) {
    const c = await page.locator(`[data-entity="card.main.${i}"]`).boundingBox();
    await page.mouse.move(c.x + c.width / 2, c.y + c.height / 2, { steps: 4 });
    await page.waitForTimeout(400);
    await live(`hover on card ${i}`);
  }
  await shot('03-hover-last-card');
  await page.mouse.move(5, 5);

  // the shell's open defect, measured: titles and focus never touch the topology
  const bench = await ev(() => decklab.titleBench(1000));
  check('1000 titles and 1000 focus moves: zero topology revisions', bench.revisions === 0, `${bench.ms.toFixed(1)} ms`);

  // a topological change is one revision and the frame follows it
  const r0 = await ev(() => decklab.store.topologyRevision);
  await ev(() => decklab.store.dispatch({ type: 'output.set', id: 'main', patch: { rail: 'top' } }));
  await page.waitForTimeout(300);
  check('moving the rail is one topology revision', (await ev(() => decklab.store.topologyRevision)) === r0 + 1);
  check('the Bar follows the rail to the top', await ev(() => { const r = document.querySelector('[data-out=main] .bar').getBoundingClientRect(), o = document.querySelector('[data-out=main]').getBoundingClientRect(); return Math.abs(r.top - o.top) < 1 && r.width > r.height; }));
  await live('rail on top');
  await shot('04-rail-top');
  await ev(() => decklab.store.dispatch({ type: 'output.set', id: 'main', patch: { rail: 'left' } }));

  // the cost of the one shape, in the browser, two outputs
  await page.waitForTimeout(800);
  const cost = await ev(() => decklab.profileMs());
  check('the one shape costs under 4 ms a frame per output', Object.values(cost).every(c => c.avg < 4), JSON.stringify(Object.fromEntries(Object.entries(cost).map(([k, v]) => [k, +v.avg.toFixed(2)]))));

  // ---- tranche 6: the keyboard, the sheet, Escape, names, tokens ----
  await page.mouse.move(400, 300);
  const focused = () => ev(() => document.activeElement?.dataset?.entity || null);
  await page.keyboard.press('Tab');
  check('Tab enters the Bar on its first module', (await focused()) === 'mod.main.session', String(await focused()));
  await page.keyboard.press('ArrowDown');
  check('an arrow moves along the vertical Bar', (await focused()) === 'mod.main.workspaces', String(await focused()));
  await page.keyboard.press('Tab');
  check('Tab moves on to the Deck', (await focused()) === 'card.main.1', String(await focused()));
  await page.keyboard.press('ArrowRight'); await page.keyboard.press('ArrowRight');
  check('arrows move along the Deck', (await focused()) === 'card.main.3', String(await focused()));
  await page.keyboard.press('Shift+Tab');
  check('Shift+Tab goes back to where the Bar was left', (await focused()) === 'mod.main.workspaces', String(await focused()));
  check('the status module has a composed name', await ev(() => document.querySelector('[data-entity="mod.main.status"]').getAttribute('aria-label') === 'Wi-Fi gnu6-lab, Bluetooth activé, volume 62 %, secteur'));

  // U3: a sheet opened with the mouse while the keyboard is elsewhere closes on Escape
  const t5 = await ev(() => decklab.store.topologyRevision);
  // (a press outside an open surface closes it first: one revision each, 8i)
  const open5 = await ev(() => Object.values(decklab.scene().entities).filter(e => ['sheet', 'envelope', 'panel', 'appstack'].includes(e.kind)).length);
  await page.locator('[data-entity="card.main.5"]').click({ button: 'right' });
  await page.waitForTimeout(450);
  check('a right click opens the card sheet as a menu', await ev(() => document.querySelector('[data-entity="sheet.card.main.5"]')?.getAttribute('role') === 'menu'));
  check('its items are menu items, named', await ev(() => [...document.querySelectorAll('.sheet .mi')].every(n => ['menuitem', 'menuitemradio'].includes(n.getAttribute('role')) && n.textContent.trim())));
  check('the sheet was measured once: opening and sizing are topology', (await ev(() => decklab.store.topologyRevision)) === t5 + 2 + open5, `open before: ${open5}`);
  await live('sheet open');
  await shot('05-sheet');
  await ev(() => document.querySelector('[data-entity="card.main.2"]').focus());
  await page.keyboard.press('Escape');
  await page.waitForTimeout(200);
  check('Escape closes the sheet even with the keyboard on another card', await ev(() => !document.querySelector('.sheet:not(.ghost)')));
  check('the focus goes back to the sheet card', (await focused()) === 'card.main.5', String(await focused()));
  // the keyboard opens it too (Shift+F10), and Tab reaches it first
  await page.keyboard.press('Shift+F10');
  await page.waitForTimeout(300);
  check('a sheet opened from the keyboard takes the focus on its first item', (await focused()) === 'sheet.card.main.5.open', String(await focused()));
  await page.keyboard.press('ArrowDown');
  check('arrows move in the menu', (await focused()) === 'sheet.card.main.5.new', String(await focused()));
  await page.keyboard.press('Enter');
  await page.waitForTimeout(200);
  check('an item acts, closes the sheet and returns the focus', await ev(() => !document.querySelector('.sheet:not(.ghost)')) && (await focused()) === 'card.main.5');

  // tokens drawn are the tokens checked, and nothing moves by CSS transition
  check('the CSS variables are the tokens', await ev(() => getComputedStyle(document.documentElement).getPropertyValue('--surface').trim() === decklab.tokens.surface));
  check('Space Grotesk and IBM Plex Mono resolve in the browser', await ev(() => document.fonts.check('14px "Space Grotesk"') && document.fonts.check('12px "IBM Plex Mono"')));
  check('no CSS transition anywhere', await ev(() => [...document.querySelectorAll('*')].every(n => getComputedStyle(n).transitionDuration.split(',').every(d => parseFloat(d) === 0))));

  // reduced motion: the wave lands at once
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const c3 = await page.locator('[data-entity="card.main.3"]').boundingBox();
  await page.mouse.move(c3.x + c3.width / 2, c3.y + c3.height / 2);
  await page.waitForTimeout(60);
  check('reduced motion: every card is on its target in one frame', await ev(() => { const v = decklab.views[0]; return [...v.states].every(([id, s]) => { const t = v.targets.get(id); return t && s.s === t.s && s.lift === t.lift && s.rot === t.rot; }) && [...v.states.values()].some(s => s.s > 1.2); }));
  await page.emulateMedia({ reducedMotion: 'no-preference' });

  // ---- tranche 7a: actions fly by contract; the stash is a paint ----
  await page.mouse.move(400, 300);
  const winsOn1 = () => ev(() => Object.values(decklab.wm.windows).filter(w => w.ws === 1).map(w => w.app).sort().join());
  const topo = () => ev(() => decklab.store.topologyRevision);
  const ws1Before = await winsOn1();
  await ev(() => decklab.act('card.main.2', 'stash'));
  await page.waitForTimeout(120);
  check('stash: a window folds towards the stash, mid-air', await ev(() => decklab.flights().some(f => f.output === 'main' && !f.done)));
  await shot('06-stash-flight');
  await page.waitForTimeout(500);
  check('stash: the terminal left workspace 1', (await winsOn1()) === ws1Before.split(',').filter(a => a !== 'terminal').join(), await winsOn1());
  check('stash: the pile shows one window', await ev(() => decklab.scene().entities['stash.main'].state.count === 1 && document.querySelector('[data-entity="stash.main"]').getAttribute('aria-label') === 'Cache'));
  const tBefore = await topo();
  await ev(() => decklab.act('card.main.3', 'stash'));
  await page.waitForTimeout(500);
  check('stashing is a paint: no topology revision', (await topo()) === tBefore);
  check('the stash pile keeps its count inside the card', await ev(() => { const n = document.querySelector('[data-entity="stash.main"]'), c = n.querySelector('.count'); const a = n.getBoundingClientRect(), b = c.getBoundingClientRect(); return c.textContent === '2' && b.left >= a.left && b.right <= a.right && b.top >= a.top && b.bottom <= a.bottom; }));
  await live('two windows stashed');
  await page.locator('[data-entity="stash.main"]').click();
  await page.waitForTimeout(400);
  check('the stash sheet lists the folded windows', await ev(() => [...document.querySelectorAll('.sheet .mi')].map(n => n.textContent.trim()).join('|') === 'Ressortir Terminal|Ressortir Code'));
  await live('stash sheet open');
  await shot('07-stash-sheet');
  await page.locator('.sheet .mi').first().click();
  await page.waitForTimeout(120);
  check('drawing back flies a window out of the stash', await ev(() => decklab.flights().some(f => f.key === 'w2')));
  await page.waitForTimeout(500);
  check('the terminal is back on workspace 1, the code window still folded', (await winsOn1()) === ws1Before.split(',').filter(a => a !== 'code').join(), await winsOn1());
  check('the stash holds one window again', await ev(() => decklab.scene().entities['stash.main'].state.count === 1));
  // a card opens its app: a flight from the card to the new window, which shows on landing
  await ev(() => decklab.act('card.main.4', 'open'));
  await page.waitForTimeout(150);
  check('open: the new window is hidden while the card flies', await ev(() => { const id = Object.values(decklab.wm.windows).find(w => w.app === 'browser').id; return document.querySelector(`[data-win="${id}"]`)?.style.visibility === 'hidden'; }));
  await shot('08-open-flight');
  await page.waitForTimeout(500);
  check('open: the window shows once the card has landed', await ev(() => { const id = Object.values(decklab.wm.windows).find(w => w.app === 'browser').id; return document.querySelector(`[data-win="${id}"]`)?.style.visibility === '' && !decklab.flights().length; }));
  await live('after the flights');

  // ---- tranche 7b: the Bar on hover, its envelope ----
  await page.mouse.move(700, 450);
  const tHover = await topo();
  await ev(() => { decklab.setPref('barReveal', 'hover'); decklab.setPref('barPanelOpen', 'hover'); });
  check('a hover Bar stops reserving: one topology revision per output with a Bar', (await topo()) === tHover + 2);
  await page.waitForTimeout(700);
  check('away from the edge the Bar is hidden', (await ev(() => decklab.barShow('main'))) === 0);
  await live('Bar hidden');
  await shot('09-bar-hidden');
  const ob = await page.locator('[data-out=main]').boundingBox(), kk = ob.width / 1920;
  await page.mouse.move(ob.x + 1, ob.y + ob.height * 0.45, { steps: 3 });
  await page.waitForTimeout(450);
  check('the edge reveals the Bar', (await ev(() => decklab.barShow('main'))) === 1);
  check('revealing is a motion: no topology revision', (await topo()) === tHover + 2);
  await live('Bar revealed');
  const clockBox = await page.locator('[data-entity="mod.main.clock"]').boundingBox();
  await page.mouse.move(clockBox.x + clockBox.width / 2, clockBox.y + clockBox.height / 2, { steps: 3 });
  await page.waitForTimeout(450);
  check('a dwell on the clock opens the envelope on its tab', await ev(() => { const e = decklab.scene().entities['env.main']; return e && e.tab === 'clock' && document.querySelector('[data-entity="env.main"]').getAttribute('role') === 'dialog'; }));
  check('the envelope has no tabs (Q-04 B): it is named after its module, which says it is expanded', await ev(() => { const n = document.querySelector('[data-entity="env.main"]'), m = document.querySelector('[data-entity="mod.main.clock"]'); return !n.querySelector('[role=tab], [role=tablist]') && n.getAttribute('aria-label') === 'Agenda' && !!n.querySelector('[role=grid]') && m.getAttribute('aria-expanded') === 'true' && m.getAttribute('aria-controls') === 'env.main.panel'; }));
  await live('envelope on the clock');
  await shot('10-envelope-clock');
  const statusBox = await page.locator('[data-entity="mod.main.status"]').boundingBox();
  await page.mouse.move(statusBox.x + statusBox.width / 2, statusBox.y + statusBox.height / 2, { steps: 3 });
  await page.waitForTimeout(450);
  check('a dwell on another module switches the envelope', await ev(() => decklab.scene().entities['env.main']?.tab === 'status' && document.querySelectorAll('[data-entity="env.main"] [role=switch]').length === 4));
  await live('envelope on the status');
  await shot('11-envelope-status');
  const tSw = await topo();
  await page.locator('[data-entity="env.main.wifi"]').click();
  await page.waitForTimeout(100);
  check('the Wi-Fi switch turns off', await ev(() => document.querySelector('[data-entity="env.main.wifi"]').getAttribute('aria-checked') === 'false'));
  check('the status module is renamed from its state', await ev(() => document.querySelector('[data-entity="mod.main.status"]').getAttribute('aria-label').startsWith('Wi-Fi coupé')));
  check('a switch is a paint: no topology revision', (await topo()) === tSw);
  await page.locator('[data-entity="env.main.wifi"]').click();
  // leaving closes the hover-opened envelope, then the Bar hides
  await page.mouse.move(ob.x + ob.width * 0.5, ob.y + ob.height * 0.4, { steps: 3 });
  await page.waitForTimeout(1200);
  check('leaving closes the envelope and hides the Bar', await ev(() => !decklab.scene().entities['env.main'] && decklab.barShow('main') === 0));
  // the keyboard reveals it
  await ev(() => document.activeElement?.blur());
  await ev(() => { document.querySelector('[data-out=main]').dispatchEvent(new PointerEvent('pointerenter')); });
  await page.keyboard.press('Tab');
  await page.waitForTimeout(400);
  const barFocus = await focused();
  check('Tab into the hidden Bar reveals it, where the Bar was left', /^mod\.main\./.test(barFocus) && (await ev(() => decklab.barShow('main'))) === 1, String(barFocus));
  await page.keyboard.press('Home');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(300);
  check('an envelope opened from the keyboard takes the focus on its first item', (await focused()) === 'env.main.lock', String(await focused()));
  await page.keyboard.press('ArrowDown');
  check('arrows move along the panel\'s items', (await focused()) === 'env.main.sleep', String(await focused()));
  check('no tab to switch: the other modules stay collapsed', await ev(() => ['workspaces', 'clock', 'status', 'notifs'].every(k => document.querySelector(`[data-entity="mod.main.${k}"]`).getAttribute('aria-expanded') === 'false')));
  await live('envelope from the keyboard');
  await page.keyboard.press('Escape');
  await page.waitForTimeout(100);
  check('Escape closes the envelope and returns to the module', await ev(() => !decklab.scene().entities['env.main']) && (await focused()) === 'mod.main.session', String(await focused()));
  // click mode, and the workspaces panel acts
  await ev(() => decklab.setPref('barPanelOpen', 'click'));
  await ev(() => document.querySelector('[data-entity="mod.main.workspaces"]').click());
  await page.waitForTimeout(300);
  await ev(() => document.querySelector('[data-entity="env.main.ws2"]').click());
  await page.waitForTimeout(200);
  check('the workspaces panel switches the output to workspace 2', await ev(() => decklab.scene().outputs.main.ws.active === 2 && document.querySelector('[data-entity="env.main.ws2"]').getAttribute('aria-pressed') === 'true'));
  await ev(() => document.querySelector('[data-entity="env.main.ws1"]').click());
  await page.keyboard.press('Escape');

  // ---- tranche 7c: the Réglages, a panel out of the Deck ----
  await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); });
  const w0 = await ev(() => Object.keys(decklab.wm.windows).length);
  await ev(() => document.querySelector('[data-entity="card.main.module.settings"]').click());
  await page.waitForTimeout(450);
  const P = 'panel.main.settings';
  const panel = () => ev(id => decklab.scene().entities[id], P);
  {
    const p = await panel();
    check('the Réglages module card opens a panel out of the Deck, not a window', !!p && p.attachedTo === 'deck.main' && p.anchor === 'card.main.module.settings' && (await ev(() => Object.keys(decklab.wm.windows).length)) === w0);
    check('the panel was measured and negotiated at open', !!p?.size && !!p.layout && ['fit', 'columns', 'scroll'].includes(p.fit), JSON.stringify(p?.layout));
    check('it is a dialog named by its heading', await ev(id => { const n = document.querySelector(`[data-entity="${id}"]`); return n.getAttribute('role') === 'dialog' && document.getElementById(n.getAttribute('aria-labelledby'))?.textContent === 'Réglages'; }, P));
    check('5 categories, 24 pages in the nav (the shell\'s 20, the lab\'s 4)', await ev(id => document.querySelectorAll(`[data-entity="${id}"] .setnav h3`).length === 5 && document.querySelectorAll(`[data-entity="${id}"] .setnav [data-page]`).length === 24, P));
  }
  await shot('70-settings-bar');
  await live('Réglages ouverts');
  // every page: same size (paint, no topology), nothing cut
  {
    const t0 = await ev(() => decklab.store.topologyRevision), size0 = JSON.stringify((await panel()).size), log0 = await ev(() => decklab.store.log.length);
    const bad = [];
    for (const pg of await ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .setnav [data-page]`)].map(n => n.dataset.page), P)) {
      await ev(([id, pg]) => document.querySelector(`[data-entity="${id}.nav.${pg}"]`).click(), [P, pg]);
      await page.waitForTimeout(40);
      const rows = (await ev(() => decklab.checks())).filter(r => r.errors.length);
      if (rows.length) bad.push(`${pg}: ${rows.map(r => r.errors[0]).join('; ')}`);
      if (!(await ev(([id, pg]) => document.querySelector(`[data-entity="${id}.nav.${pg}"]`).getAttribute('aria-current') === 'page' && document.querySelector(`[data-entity="${id}"] .ptitle`)?.textContent.length > 0, [P, pg]))) bad.push(`${pg}: not current or no title`);
      const design = await ev(([id, pg]) => {
        const root = document.querySelector(`[data-entity="${id}"] .setpage`);
        const targets = [...root.querySelectorAll('[role=radio], [role=switch], input[type=range], .btn, .chord, select')];
        return { voice: root.dataset.voice, short: targets.filter(n => n.offsetHeight < 32).map(n => `${n.dataset.entity || n.tagName}:${n.offsetHeight}`) };
      }, [P, pg]);
      const voice = ['windows', 'motion', 'controls', 'lab'].includes(pg) ? 'instrument' : 'matter';
      if (design.voice !== voice || design.short.length) bad.push(`${pg}: component language or 32 px target ${JSON.stringify(design)}`);
    }
    check('all 24 pages: contained, regular, titled, correct component language, 32 px controls', !bad.length, bad.slice(0, 2).join(' | '));
    // the clock's own size may change on the minute (a topology input by design): not the page's doing
    const topo = await ev(n => decklab.store.log.slice(n).filter(x => x.topology && !/^mod\.\w+\.clock$/.test(x.id || '')), log0);
    check('changing page is paint: no topology revision, same size', !topo.length && JSON.stringify((await panel()).size) === size0, JSON.stringify(topo.slice(0, 3)));
  }
  // the Bar page acts: a reveal choice enables its rows; the rail moves
  await ev(id => document.querySelector(`[data-entity="${id}.nav.bar"]`).click(), P);
  await page.waitForTimeout(60);
  await ev(id => document.querySelector(`[data-entity="${id}.barReveal.hover"]`).click(), P);
  await page.waitForTimeout(100);
  check('Bar › Affichage « Au survol » sets the pref and enables its rows', await ev(id => decklab.prefs.barReveal === 'hover' && document.querySelector(`[data-entity="${id}.barRevealReserves"]`).getAttribute('aria-disabled') === null, P));
  await ev(id => document.querySelector(`[data-entity="${id}.barReveal.always"]`).click(), P);
  await ev(id => document.querySelector(`[data-entity="${id}.rail.top"]`).click(), P);
  await page.waitForTimeout(300);
  check('Bar › Côté « Haut » moves the rail (a topology transaction)', await ev(() => decklab.scene().outputs.main.rail === 'top'));
  await shot('71-settings-rail-top');
  await live('Bar en haut, Réglages ouverts');
  await ev(id => document.querySelector(`[data-entity="${id}.rail.left"]`).click(), P);
  await page.waitForTimeout(200);
  // a range on the Audio page: a paint of the status module, named by its row
  await ev(id => document.querySelector(`[data-entity="${id}.nav.audio"]`).click(), P);
  await page.waitForTimeout(60);
  {
    const t0 = await ev(() => decklab.store.topologyRevision);
    await ev(id => { const n = document.querySelector(`[data-entity="${id}.status.volume"]`); n.value = 30; n.dispatchEvent(new Event('input', { bubbles: true })); }, P);
    await page.waitForTimeout(60);
    check('Audio › Volume changes the status module (paint) and its name', await ev(() => decklab.scene().entities['mod.main.status'].state.volume === 30 && document.querySelector('[data-entity="mod.main.status"]').getAttribute('aria-label').includes('volume 30 %')) && (await ev(() => decklab.store.topologyRevision)) === t0);
  }
  // the keyboard: Escape closes and gives the focus back to the card
  await ev(id => document.querySelector(`[data-entity="${id}.nav.audio"]`).focus(), P);
  await page.keyboard.press('Escape');
  await page.waitForTimeout(150);
  check('Escape closes the Réglages and returns to their card', !(await panel()) && (await focused()) === 'card.main.module.settings', String(await focused()));
  // opened from the keyboard: the focus enters the panel; arrows walk it; a radio group moves its choice
  await ev(() => document.querySelector('[data-entity="card.main.module.settings"]').focus());
  await page.keyboard.press('Enter');
  await page.waitForTimeout(400);
  check('from the keyboard, the panel takes the focus on its first item', (await focused()) === `${P}.close`, String(await focused()));
  await page.keyboard.press('ArrowDown');
  check('ArrowDown walks the panel’s items', (await focused()) === `${P}.nav.appearance`, String(await focused()));
  await ev(id => document.querySelector(`[data-entity="${id}.nav.bar"]`).click(), P);
  await page.waitForTimeout(60);
  await ev(id => document.querySelector(`[data-entity="${id}.barPanelOpen.click"]`).focus(), P);
  await page.keyboard.press('ArrowLeft');
  await page.waitForTimeout(80);
  check('ArrowLeft in a radio group selects its neighbour', await ev(() => decklab.prefs.barPanelOpen === 'hover') && (await focused()) === `${P}.barPanelOpen.hover`, String(await focused()));
  await ev(() => decklab.setPref('barPanelOpen', 'click'));
  await ev(id => document.querySelector(`[data-entity="${id}.close"]`).click(), P);
  await page.waitForTimeout(150);
  check('the close button closes the Réglages', !(await panel()));
  // the portrait output: the same panel, negotiated for its own frame
  await ev(() => decklab.openSettings('card.side.module.settings'));
  await page.waitForTimeout(400);
  await shot('72-settings-side');
  await live('Réglages sur la sortie portrait');
  await ev(() => document.querySelector('[data-entity="panel.side.settings.close"]').click());
  await page.waitForTimeout(100);
  check('no panel is left open', await ev(() => !Object.values(decklab.scene().entities).some(e => e.kind === 'panel') && !document.querySelector('.panel:not(.ghost)')));

  // ---- tranche 7d: the hand's gesture, the local card, the traversal ----
  const hands = await ev(() => {
    const cards = Object.values(decklab.scene().entities).filter(e => e.kind === 'card');
    return { main: cards.filter(e => e.output === 'main').map(e => e.app), side: cards.filter(e => e.output === 'side').map(e => e.app) };
  });
  check('the common hand is on every output; a local card only on its own',
    hands.main.includes('files') && hands.side.includes('files') && !hands.main.includes('photos') && hands.side.includes('photos'), JSON.stringify(hands));
  const orderOf = out => ev(o => Object.values(decklab.scene().entities)
    .filter(e => e.kind === 'card' && e.output === o).sort((a, b) => a.order - b.order).map(e => e.app), out);
  const boxOf = async sel => { const b = await page.locator(sel).boundingBox(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; };
  const grab = async sel => { const p = await boxOf(sel); await page.mouse.move(p.x, p.y, { steps: 3 }); await page.mouse.down(); await page.waitForTimeout(260); return p; };
  {
    const main0 = await orderOf('main'), side0 = await orderOf('side');
    const a = await boxOf('[data-entity="card.main.1"]'), b = await boxOf('[data-entity="card.main.5"]');
    await page.mouse.move(a.x, a.y, { steps: 3 }); await page.mouse.down(); await page.waitForTimeout(260);
    check('holding a card lifts it (its face follows the pointer)', await ev(() => !!document.querySelector('.held')));
    await page.mouse.move(b.x, b.y, { steps: 8 }); await page.waitForTimeout(80);
    await page.mouse.up(); await page.waitForTimeout(250);
    const main1 = await orderOf('main'), side1 = await orderOf('side');
    check('a card reorders inside its Deck', main1[0] === main0[1] && main1.indexOf(main0[0]) >= 1, JSON.stringify({ main0, main1 }));
    check('the common hand keeps one order on every output', JSON.stringify(side1.slice(0, main1.length)) === JSON.stringify(main1), JSON.stringify({ main1, side1 }));
    check('no card is left in the hand', await ev(() => !document.querySelector('.held')));
  }
  // a local card carried into the other Deck becomes local there
  {
    const p = await grab('[data-entity="card.side.7"]');
    const t = await boxOf('[data-entity="card.main.4"]');
    await page.mouse.move(t.x, t.y, { steps: 20 }); await page.waitForTimeout(120);
    await page.mouse.up(); await page.waitForTimeout(300);
    const e = await ev(() => decklab.scene().entities['card.side.7']);
    check('a local card dropped on the other Deck crosses there, in one transaction',
      e && e.output === 'main' && e.within === 'deck.main' && e.scope === 'local', JSON.stringify(e));
    check('it is drawn in the new Deck and gone from the old one',
      await ev(() => !!document.querySelector('[data-out="main"] [data-entity="card.side.7"]') && !document.querySelector('[data-out="side"] [data-entity="card.side.7"]')));
  }
  // a card dropped on the desktop launches there, on that output's workspace
  {
    const out = await ev(() => { const r = document.querySelector('[data-out="main"]').getBoundingClientRect(); const o = decklab.scene().outputs.main; return { x: r.left + r.width / 2, y: r.top + r.height * 0.42, ws: o.ws.active }; });
    const before = await ev(() => Object.keys(decklab.wm.windows).length);
    const app = await ev(() => decklab.scene().entities['card.main.2'].app);
    await grab('[data-entity="card.main.2"]');
    await page.mouse.move(out.x, out.y, { steps: 15 }); await page.waitForTimeout(100);
    await page.mouse.up(); await page.waitForTimeout(450);
    const wins = await ev(() => Object.values(decklab.wm.windows).map(w => ({ app: w.app, ws: w.ws })));
    check('a card dropped on the desktop opens its window on that output\'s workspace',
      wins.length === before + 1 && wins.at(-1).ws === out.ws && wins.at(-1).app === app, JSON.stringify({ before, app, wins: wins.slice(-2) }));
  }
  // Escape returns the carried card exactly where it was
  {
    const id = 'card.main.5', before = await ev(i => JSON.stringify(decklab.scene().entities[i]), id);
    const p = await grab(`[data-entity="${id}"]`);
    await page.mouse.move(p.x + 120, p.y - 220, { steps: 10 });
    await page.keyboard.press('Escape');
    await page.waitForTimeout(120);
    const after = await ev(i => JSON.stringify(decklab.scene().entities[i]), id);
    check('Escape cancels the carry and the card stays home', after === before && (await ev(() => !document.querySelector('.held'))), after);
    await page.mouse.up();
    await page.waitForTimeout(120);
  }
  await shot('73-carried');
  await live('the hand after a traversal');

  // ---- tranche 7e: a window carried between outputs ----
  {
    const side = await ev(() => { const r = document.querySelector('[data-out="side"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height * 0.4 }; });
    const box = await page.locator('[data-out="main"] .win').first().boundingBox();
    const id = await ev(() => document.querySelector('[data-out="main"] .win')?.dataset.win);
    const sideWs = await ev(() => decklab.scene().outputs.side.ws.active);
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
    await page.keyboard.down('Alt'); await page.mouse.down();
    await page.mouse.move(side.x, side.y, { steps: 20 }); await page.waitForTimeout(220);
    const carried = await ev(i => ({ ws: decklab.wm.windows[i].ws, side: !!document.querySelector(`[data-out="side"] .win[data-win="${i}"]`), main: !!document.querySelector(`[data-out="main"] .win[data-win="${i}"]`) }), id);
    check('a window carried crosses to the other output and is drawn there',
      carried.ws === sideWs && carried.side && !carried.main, JSON.stringify({ id, sideWs, ...carried }));
    await page.mouse.up(); await page.keyboard.up('Alt'); await page.waitForTimeout(220);
    check('dropped there, it joins that output\'s workspace', (await ev(i => decklab.wm.windows[i].ws, id)) === sideWs);
  }
  {
    // carried and cancelled: every layout it passed through comes back exactly
    const state = () => ev(() => JSON.stringify({
      ws: Object.fromEntries(Object.keys(decklab.wm.ws).map(k => [k, decklab.wm.ws[k]])),
      wins: Object.fromEntries(Object.entries(decklab.wm.windows).map(([id, w]) => [id, { ws: w.ws, float: w.float, floating: w.floating, group: w.group }])),
    }));
    const side = await ev(() => { const r = document.querySelector('[data-out="side"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height * 0.4 }; });
    const id = await ev(() => Object.keys(decklab.wm.windows).find(i => decklab.wm.windows[i].ws === decklab.scene().outputs.main.ws.active));
    const box = await page.locator(`[data-out="main"] .win[data-win="${id}"]`).boundingBox();
    const before = await state();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
    await page.keyboard.down('Alt'); await page.mouse.down();
    await page.mouse.move(side.x, side.y, { steps: 20 }); await page.waitForTimeout(200);
    const crossing = await ev(i => decklab.wm.windows[i].ws, id);
    await page.keyboard.press('Escape');
    await page.mouse.up(); await page.keyboard.up('Alt'); await page.waitForTimeout(250);
    check('Escape puts a carried window and every layout back exactly',
      crossing !== (await ev(() => decklab.scene().outputs.main.ws.active)) && (await state()) === before, JSON.stringify({ id, crossing }));
  }
  await shot('74-window-carried');
  await live('the window after a traversal');

  // ---- tranche 7f: a window held still becomes a card, right click caches it ----
  {
    const pick = () => ev(() => Object.keys(decklab.wm.windows).find(i => decklab.wm.windows[i].ws === decklab.scene().outputs.main.ws.active));
    const id = await pick();
    const box = await page.locator(`[data-out="main"] .win[data-win="${id}"]`).boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
    await page.mouse.down(); await page.waitForTimeout(220);
    const ring = await ev(() => getComputedStyle(document.querySelector('#holdRing')).display);
    await page.waitForTimeout(420);
    const held = await ev(i => ({ stack: decklab.wm.stash.includes(i), ws: decklab.wm.windows[i].ws, card: !!document.querySelector('.held'), count: decklab.scene().entities['stash.main']?.state?.count }), id);
    check('holding a window fills the ring and turns it into a card in the hand',
      ring === 'block' && held.stack && held.ws === 'stash' && held.card && held.count >= 1, JSON.stringify({ id, ring, ...held }));
    await page.mouse.down({ button: 'right' }); await page.mouse.up({ button: 'right' });
    await page.waitForTimeout(900);
    const cached = await ev(i => ({ held: !!document.querySelector('.held'), stack: decklab.wm.stash.includes(i), count: decklab.scene().entities['stash.main']?.state?.count }), id);
    check('a right click puts the held card in the cache', !cached.held && cached.stack, JSON.stringify({ id, ...cached }));
    await page.mouse.up(); await page.waitForTimeout(150);
  }
  {
    // dropped on the other output's desktop: the card becomes the window there
    const id = await ev(() => Object.keys(decklab.wm.windows).find(i => decklab.wm.windows[i].ws === decklab.scene().outputs.main.ws.active));
    const sideWs = await ev(() => decklab.scene().outputs.side.ws.active);
    const box = await page.locator(`[data-out="main"] .win[data-win="${id}"]`).boundingBox();
    const side = await ev(() => { const r = document.querySelector('[data-out="side"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height * 0.4 }; });
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
    await page.mouse.down(); await page.waitForTimeout(650);
    await page.mouse.move(side.x, side.y, { steps: 20 }); await page.waitForTimeout(120);
    await page.mouse.up(); await page.waitForTimeout(900);
    const drawn = await ev(i => ({ ws: decklab.wm.windows[i].ws, stack: decklab.wm.stash.includes(i), side: !!document.querySelector(`[data-out="side"] .win[data-win="${i}"]`), held: !!document.querySelector('.held') }), id);
    check('a held window dropped on the other desktop is drawn there', drawn.ws === sideWs && !drawn.stack && drawn.side && !drawn.held, JSON.stringify({ id, sideWs, ...drawn }));
  }
  {
    // released on nothing (Escape): the window and its layout come back exactly
    const id = await ev(() => Object.keys(decklab.wm.windows).find(i => decklab.wm.windows[i].ws === decklab.scene().outputs.main.ws.active));
    const mainWs = await ev(() => decklab.scene().outputs.main.ws.active);
    const state = () => ev(ws => JSON.stringify({ ws: decklab.wm.ws[ws], wins: Object.fromEntries(Object.entries(decklab.wm.windows).map(([i, w]) => [i, { ws: w.ws, float: w.float, floating: w.floating, group: w.group }])) }), mainWs);
    const box = await page.locator(`[data-out="main"] .win[data-win="${id}"]`).boundingBox();
    const before = await state();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
    await page.mouse.down(); await page.waitForTimeout(650);
    await page.mouse.move(box.x + 120, box.y - 140, { steps: 10 }); await page.waitForTimeout(80);
    await page.keyboard.press('Escape');
    await page.mouse.up(); await page.waitForTimeout(900);
    const back = await ev(i => ({ ws: decklab.wm.windows[i].ws, held: !!document.querySelector('.held'), stack: decklab.wm.stash.includes(i) }), id);
    check('Escape gives the window card its window and layout back exactly',
      !back.held && !back.stack && back.ws === mainWs && (await state()) === before, JSON.stringify({ id, mainWs, ...back }));
  }
  await shot('75-window-card');
  await live('the window card');

  // ---- tranche 7g (rewritten in 8n): the AppStack arms and disarms (J10) ----
  // Since 8n the AppStack lists the whole catalogue as cards; an armed app
  // carries the « armée » mark, and a card's actions arm it everywhere or here.
  {
    const menu = (out, app) => ev(([o, a]) => document.querySelector(`[data-entity="appstack.${o}.app.${a}"]`).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })), [out, app]);
    const marks = out => ev(o => [...document.querySelectorAll(`[data-entity="appstack.${o}"] .astile`)].filter(n => n.querySelector('.mk.armed')).map(n => n.dataset.app).sort(), out);
    await ev(() => decklab.toggleAppStack('main'));
    await page.waitForTimeout(350);
    const st = await ev(() => {
      const a = decklab.scene().entities['appstack.main'], n = document.querySelector('[data-entity="appstack.main"]');
      return { role: n?.getAttribute('role'), size: a?.size, tiles: [...(n?.querySelectorAll('.astile') || [])].map(b => b.dataset.app),
        armed: [...new Set(Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.output === 'main' && !e.macro).map(e => e.app))].sort() };
    });
    const catalog = await ev(() => decklab.apps().map(a => a.id).filter(id => id !== 'appstack' && id !== 'settings'));
    check('the AppStack is a dialog of every app of the catalogue, as cards',
      st.role === 'dialog' && !!st.size && JSON.stringify([...st.tiles].sort()) === JSON.stringify([...catalog].sort()), JSON.stringify({ tiles: st.tiles, catalog }));
    check('the armed apps carry the « armée » mark, and only they', JSON.stringify(await marks('main')) === JSON.stringify(st.armed), JSON.stringify({ marks: await marks('main'), armed: st.armed }));
    const logAt = await ev(() => decklab.store.log.length);
    await menu('main', 'notes'); await page.waitForTimeout(120);
    await ev(() => document.querySelector('[data-entity="appstack.main.act.arm"]').click());
    await page.waitForTimeout(320);
    const notes = await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.app === 'notes').map(e => [e.output, e.scope]));
    const txs = await ev(n => decklab.store.log.slice(n).filter(x => x.topology).map(x => x.type), logAt);
    check('Arming everywhere puts the card on every Deck, in one transaction',
      notes.length === 2 && notes.every(([, s]) => s === 'common') && txs.filter(t => t === 'hand.arm').length === 1 && txs.filter(t => t === 'entity.add').length <= 1 && txs.every(t => t === 'hand.arm' || t === 'entity.set' || t === 'entity.add'), JSON.stringify({ notes, txs }));
    check('the card’s actions follow: an armed card offers to disarm', await ev(() => !!document.querySelector('[data-entity="appstack.main.act.disarm"]') && !document.querySelector('[data-entity="appstack.main.act.arm"]')));
    await menu('main', 'mail'); await page.waitForTimeout(120);
    await ev(() => document.querySelector('[data-entity="appstack.main.act.armlocal"]').click());
    await page.waitForTimeout(320);
    const mail = await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.app === 'mail').map(e => [e.output, e.scope]));
    check('Arming here puts the card on this Deck only', mail.length === 1 && mail[0][0] === 'main' && mail[0][1] === 'local', JSON.stringify(mail));
    check('the armed apps stay in the AppStack, marked', (await marks('main')).includes('notes') && (await marks('main')).includes('mail') && await ev(() => !!document.querySelector('[data-entity="appstack.main.app.notes"]')));
    await ev(() => decklab.toggleAppStack('side'));
    await page.waitForTimeout(350);
    const sideMarks = await marks('side');
    check('the AppStack is per output: the other Deck marks its own hand', !sideMarks.includes('mail') && sideMarks.includes('notes') && JSON.stringify(sideMarks) !== JSON.stringify(await marks('main')), JSON.stringify(sideMarks));
    await ev(() => decklab.openSheet('card.main.app.notes'));
    await page.waitForTimeout(220);
    const hasDisarm = await ev(() => !!document.querySelector('.sheet [data-action="disarm"]'));
    await ev(() => document.querySelector('.sheet [data-action="disarm"]').click());
    await page.waitForTimeout(320);
    check('a card sheet disarms it, and a common card leaves every Deck',
      hasDisarm && (await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.app === 'notes').length)) === 0);
    await ev(() => decklab.openSheet('card.side.7'));
    await page.waitForTimeout(220);
    await ev(() => document.querySelector('.sheet [data-action="disarm"]').click());
    await page.waitForTimeout(350);
    if (!(await ev(() => !!decklab.scene().entities['appstack.side']))) { await ev(() => decklab.toggleAppStack('side')); await page.waitForTimeout(350); }
    check('a local card disarms here only; the other AppStack no longer marks it',
      (await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.app === 'photos').length)) === 0
      && !(await marks('side')).includes('photos') && await ev(() => !!document.querySelector('[data-entity="appstack.side.app.photos"]')));
    for (const o of ['side', 'main']) if (await ev(o => !!decklab.scene().entities[`appstack.${o}`], o)) await ev(o => decklab.toggleAppStack(o), o);
    await page.waitForTimeout(150);
    check('the AppStacks close', await ev(() => !Object.values(decklab.scene().entities).some(e => e.kind === 'appstack') && !document.querySelector('.appstack:not(.ghost)')));
  }
  await shot('76-appstack');
  await live('the AppStack');

  // ---- tranche 8n: the AppStack, v2's model and the shell's (ROADMAP N1–N12) ----
  {
    const AS = 'appstack.main';
    const winsAt = await ev(() => Object.keys(decklab.wm.windows));
    const open = () => ev(id => !!decklab.scene().entities[id], AS);
    const active = () => ev(() => document.activeElement?.dataset?.entity || null);
    const tiles = () => ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .astile`)].map(n => n.dataset.app), AS);
    const heads = () => ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .assec h3`)].map(n => n.textContent), AS);
    const stateOf = () => ev(id => decklab.scene().entities[id]?.state, AS);
    const clear = async () => { await page.keyboard.press('Control+a'); await page.keyboard.press('Backspace'); await page.waitForTimeout(120); };
    const box = sel => page.locator(sel).first().boundingBox();
    const wins = () => ev(() => Object.keys(decklab.wm.windows).length);
    await page.mouse.move(700, 300);
    // N2: Ctrl+Space opens it with the keyboard in the field
    await page.keyboard.press('Control+Space'); await page.waitForTimeout(350);
    check('8n N2: Ctrl+Space opens the AppStack, the field has the keyboard', (await open()) && (await active()) === `${AS}.q`, String(await active()));
    // N7: browsing: A–Z under grouped letter headings, no frequent row yet
    const h0 = await heads();
    check('8n N7: browsing, the cards sit under letter headings (grouped while a row is not full)', h0.length >= 2 && h0.every(h => /^[A-Z#](–[A-Z])?$/.test(h)), JSON.stringify(h0));
    const order0 = await tiles();
    check('8n N7: the cards are in A–Z order', JSON.stringify(order0) === JSON.stringify(await ev(o => [...o].sort((a, b) => decklab.apps().find(x => x.id === a).name.localeCompare(decklab.apps().find(x => x.id === b).name)), order0)), JSON.stringify(order0));
    // N12 + N2: typing is a paint; the shape is measured only when the grid changes
    let same = 0, bad = [];
    for (const ch of 'fichiers') {
      const before = await ev(id => [decklab.store.log.length, document.querySelector(`[data-entity="${id}"]`).dataset.sig], AS);
      await page.keyboard.type(ch); await page.waitForTimeout(90);
      const after = await ev(([id, n]) => [document.querySelector(`[data-entity="${id}"]`).dataset.sig, decklab.store.log.slice(n).filter(x => x.topology).map(x => x.type)], [AS, before[0]]);
      if (after[0] === before[1]) { same++; if (after[1].length) bad.push(ch + ':' + after[1].join('+')); }
    }
    check('8n N12: a keystroke that leaves the grid’s shape is a paint, never a topology', same > 0 && !bad.length, JSON.stringify({ same, bad }));
    check('8n N2: the field keeps the keyboard and the text while typing', (await active()) === `${AS}.q` && (await ev(id => document.querySelector(`[data-entity="${id}.q"]`).value, AS)) === 'fichiers');
    check('8n N7: while searching, no heading', (await heads()).length === 0 && (await tiles())[0] === 'files', JSON.stringify(await tiles()));
    await shot('8n-search');
    // N5: the rail counts while searching, an empty category is dimmed
    const rail = await ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .asrail [data-cat]`)].map(n => [n.dataset.cat, n.querySelector('.cn')?.textContent, n.classList.contains('empty')]), AS);
    check('8n N5: the rail: All first, the suits, counts while searching, an empty one dimmed (8u: « ★ Jokers » last)',
      rail[0][0] === 'all' && rail.length === 6 && rail[5][0] === 'jokers' && rail.every(([, c]) => c != null) && rail.some(([, c, e]) => c === '0' && e) && rail.find(r => r[0] === 'system')[1] === '1', JSON.stringify(rail));
    // N2: Enter launches the first result, and (N1) the AppStack closes
    const w0 = await wins();
    await page.keyboard.press('Enter'); await page.waitForTimeout(500);
    check('8n N2/N1: Enter launches the first result, the AppStack closes', (await wins()) === w0 + 1 && !(await open()) && await ev(() => decklab.wm.windows[decklab.wm.focus]?.app === 'files'));
    // N10: the text and the category come back at the next opening
    await page.keyboard.press('Control+Space'); await page.waitForTimeout(350);
    check('8n N10: reopened, the text and the category are kept', (await stateOf())?.text === 'fichiers' && (await ev(id => document.querySelector(`[data-entity="${id}.q"]`).value, AS)) === 'fichiers');
    await clear();
    // N7: the frequent row now leads (one launch)
    check('8n N7: a launched app shows in the frequent row', (await heads())[0] === 'Fréquentes' && (await tiles())[0] === 'files', JSON.stringify(await heads()));
    // N6: `@` proposes the modes; a letter and a space choose one; unknown searches nothing
    await page.keyboard.type('@'); await page.waitForTimeout(150);
    const props = await ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .asprop [data-mode]`)].map(n => n.dataset.mode).join(''), AS);
    check('8n N6: « @ » proposes the nine modes, in the shell’s order', props === 'nckdetwgi', props);
    await page.keyboard.type('k'); await page.keyboard.press('Enter'); await page.waitForTimeout(120);
    check('8n N6: Enter on a proposal writes its prefix', (await ev(id => document.querySelector(`[data-entity="${id}.q"]`).value, AS)) === '@k ');
    await page.keyboard.type('web'); await page.waitForTimeout(150);
    check('8n N6: « @k web » searches the keywords', JSON.stringify(await tiles()) === '["browser"]', JSON.stringify(await tiles()));
    // N10: Escape drops the `@` token first
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
    check('8n N10: Escape drops the « @ » token first, the AppStack stays', (await open()) && (await stateOf()).text === 'web');
    await clear();
    await page.keyboard.type('@z x'); await page.waitForTimeout(150);
    check('8n N6: an unknown mode searches nothing (no guess)', (await tiles()).length === 0 && await ev(id => !!document.querySelector(`[data-entity="${id}"] .asgrid .note`), AS));
    await clear();
    await page.keyboard.type('@t '); await page.waitForTimeout(150);
    check('8n N6: « @t » lists the terminal applications', JSON.stringify(await tiles()) === '["terminal"]', JSON.stringify(await tiles()));
    await clear();
    // N5/N2: Tab to the rail, a category selects as it is reached; Right into
    // the grid; arrows in two dimensions; Shift+Tab back to the rail
    await page.keyboard.press('Tab'); await page.waitForTimeout(80);
    check('8n N5: Tab goes from the field to the rail, on the selected category', (await active()) === `${AS}.cat.all`, String(await active()));
    await page.keyboard.press('ArrowDown'); await page.waitForTimeout(120);
    check('8n N5: an arrow in the rail selects the category', (await stateOf()).cat === 'internet' && (await active()) === `${AS}.cat.internet` && JSON.stringify(await tiles()) === '["mail","chat","browser"]', JSON.stringify(await tiles()));
    await page.keyboard.press('ArrowUp'); await page.waitForTimeout(120);
    await page.keyboard.press('ArrowRight'); await page.waitForTimeout(80);
    const g0 = await active();
    await page.keyboard.press('ArrowDown'); await page.waitForTimeout(80);
    const g1 = await active();
    const geo = await ev(([a, b]) => [a, b].map(id => { const r = document.querySelector(`[data-entity="${id}"]`).getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top)]; }), [g0, g1]);
    check('8n N2: in the grid the arrows move in two dimensions (Down: the card below)', g0.startsWith(`${AS}.app.`) && g1.startsWith(`${AS}.app.`) && g1 !== g0 && geo[1][1] > geo[0][1] && Math.abs(geo[1][0] - geo[0][0]) < 40, JSON.stringify({ g0, g1, geo }));
    await page.keyboard.press('Shift+Tab'); await page.waitForTimeout(80);
    check('8n N5: Shift+Tab from the grid goes back to the rail', (await active())?.startsWith(`${AS}.cat.`), String(await active()));
    // a letter typed outside the field goes into it (v2's)
    await page.keyboard.type('n'); await page.waitForTimeout(120);
    check('8n: a letter typed in the rail goes to the field', (await active()) === `${AS}.q` && (await stateOf()).text === 'n', JSON.stringify(await stateOf()));
    await clear();
    // N3: Shift+F10 on a card: its actions; Escape gives the card back
    await page.keyboard.press('Tab'); await page.keyboard.press('Tab'); await page.waitForTimeout(80);
    const tileId = await active();
    await page.keyboard.press('Shift+F10'); await page.waitForTimeout(150);
    const acts = await ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .asact [data-act]`)].map(n => n.dataset.act).join(), AS);
    check('8n N3: Shift+F10 on a card opens its actions, the keyboard on the first', (await active()) === `${AS}.act.new` && /^new,(arm,armlocal|disarm)$/.test(acts), acts + ' ' + tileId);
    await shot('8n-actions');
    await page.keyboard.press('Escape'); await page.waitForTimeout(120);
    check('8n N3: Escape closes the actions and gives the card back', (await active()) === tileId && !(await stateOf()).menu && (await open()));
    // N3: a right click opens the actions too
    const calc = await box(`[data-entity="${AS}.app.calc"]`);
    await page.mouse.click(calc.x + calc.width / 2, calc.y + calc.height / 2, { button: 'right' }); await page.waitForTimeout(150);
    check('8n N3: a right click on a card opens its actions', (await stateOf()).menu === 'calc');
    await page.keyboard.press('Escape'); await page.waitForTimeout(100);
    // N8: « armée » only by default; the setting adds « ouverte »; the Deck never shows what runs
    const marksOf = () => ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .astile`)].map(n => [n.dataset.app, !!n.querySelector('.mk.armed'), !!n.querySelector('.mk.open')]), AS);
    check('8n N8: by default, only the « armée » mark', (await marksOf()).every(([, , o]) => !o) && (await marksOf()).some(([, a]) => a));
    await ev(() => decklab.setPref('asShowOpen', true)); await page.waitForTimeout(150);
    const mo = [...new Map((await marksOf()).map(r => [r[0], r])).values()], running = await ev(() => [...new Set(Object.values(decklab.wm.windows).map(w => w.app))]);
    check('8n N8 (Q-13): the setting adds « ouverte » to the running apps', mo.filter(([, , o]) => o).map(([a]) => a).sort().join() === running.filter(a => mo.some(([x]) => x === a)).sort().join() && mo.some(([, , o]) => o), JSON.stringify({ mo, running }));
    check('8n N8: the Deck never shows what runs', await ev(() => !document.querySelector('.deck .mk, .deck .open, .deck [data-running]')));
    await ev(() => decklab.setPref('asShowOpen', false)); await page.waitForTimeout(100);
    // N11: an app hidden from the AppStack
    await ev(() => decklab.setPref('hiddenApps', ['calc'])); await page.waitForTimeout(200);
    check('8n N11: a hidden app leaves the AppStack', !(await tiles()).includes('calc') && new Set(await tiles()).size === order0.length - 1);
    await ev(() => decklab.setPref('hiddenApps', [])); await page.waitForTimeout(200);
    check('8n N11: shown again', (await tiles()).includes('calc'));
    // N9: a field with text keeps the keyboard from the cursor
    await ev(() => decklab.setPref('cursorScope', 'all'));
    await page.keyboard.press('Control+Space'); await page.keyboard.press('Control+Space'); await page.waitForTimeout(300);
    await page.keyboard.type('no'); await page.waitForTimeout(120);
    const card = await box('[data-entity="card.main.2"]');
    await page.mouse.move(card.x + card.width / 2, card.y + card.height / 2, { steps: 6 }); await page.waitForTimeout(150);
    check('8n N9: with text in it, the field keeps the keyboard when the cursor crosses a card', (await active()) === `${AS}.q`, String(await active()));
    await ev(() => decklab.setPref('fieldHold', false));
    await page.mouse.move(700, 300, { steps: 3 }); await page.mouse.move(card.x + card.width / 2, card.y + card.height / 2 + 2, { steps: 6 }); await page.waitForTimeout(150);
    check('8n N9: fieldHold off, the cursor takes it', (await active()) === 'card.main.2', String(await active()));
    await ev(() => { decklab.setPref('fieldHold', true); decklab.setPref('cursorScope', 'none'); });
    await page.mouse.move(700, 300);
    await ev(id => document.querySelector(`[data-entity="${id}.q"]`).focus(), AS);
    await clear();
    // N1: a click on a card launches it; the setting keeps the AppStack open
    await ev(() => decklab.setPref('asCloseOnLaunch', false));
    const w1 = await wins(), mus = await box(`[data-entity="${AS}.app.music"]`);
    await page.mouse.click(mus.x + mus.width / 2, mus.y + 20); await page.waitForTimeout(450);
    check('8n N1: a click launches; « fermer après un lancement » off, it stays open', (await wins()) === w1 + 1 && (await open()));
    await ev(() => decklab.setPref('asCloseOnLaunch', true));
    // N4: held inside, it stays open; dropped in the hand, it arms there, at that place
    const before = await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.output === 'main' && e.app === 'calc').length);
    const firstTwo = await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.within === 'deck.main').sort((a, b) => a.order - b.order).slice(0, 2).map(e => e.id));
    const c2 = await box(`[data-entity="${AS}.app.calc"]`), h1 = await box(`[data-entity="${firstTwo[0]}"]`), h2 = await box(`[data-entity="${firstTwo[1]}"]`);
    await page.mouse.move(c2.x + c2.width / 2, c2.y + 25); await page.mouse.down();
    await page.mouse.move(c2.x + c2.width / 2 + 30, c2.y + 10, { steps: 4 }); await page.waitForTimeout(80);
    check('8n N4: a card carried inside the AppStack: it stays open', (await open()) && await ev(() => !!document.querySelector('.held')));
    const tx = (h1.x + h1.width + h2.x) / 2, ty = h1.y + h1.height / 2;
    await page.mouse.move(tx, ty - 120, { steps: 6 }); await page.mouse.move(tx, ty, { steps: 6 }); await page.waitForTimeout(80);
    check('8n N4: carried out of it, the AppStack closes', !(await open()));
    await page.mouse.up(); await page.waitForTimeout(400);
    const calcCard = await ev(() => { const hand = Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.within === 'deck.main').sort((a, b) => a.order - b.order); return [hand.findIndex(e => e.app === 'calc'), hand.length]; });
    check('8n N4: dropped in the hand, it arms there, between the cards it was dropped between', before === 0 && calcCard[0] === 1, JSON.stringify(calcCard));
    await live('8n: drop into the hand');
    // N4: dropped on the desktop, it launches
    await page.keyboard.press('Control+Space'); await page.waitForTimeout(350);
    const w2 = await wins(), ph = await box(`[data-entity="${AS}.app.photos"]`);
    await page.mouse.move(ph.x + ph.width / 2, ph.y + 25); await page.mouse.down();
    await page.mouse.move(400, 300, { steps: 10 }); await page.mouse.up(); await page.waitForTimeout(600);
    check('8n N4: dropped on the desktop, it launches', (await wins()) === w2 + 1 && await ev(() => decklab.wm.windows[decklab.wm.focus]?.app === 'photos') && !(await open()));
    // N4: held and let go inside the AppStack: nothing happens
    await page.keyboard.press('Control+Space'); await page.waitForTimeout(350);
    const w3 = await wins(), nt = await box(`[data-entity="${AS}.app.notes"]`);
    await page.mouse.move(nt.x + nt.width / 2, nt.y + 25); await page.mouse.down(); await page.waitForTimeout(260);
    await page.mouse.up(); await page.waitForTimeout(300);
    check('8n N4: held and let go in the AppStack, it stays (no launch, no arm)', (await wins()) === w3 && (await open()) && await ev(() => !Object.values(decklab.scene().entities).some(e => e.kind === 'card' && e.app === 'notes')));
    // N10: Escape closes, the focus goes back to the opener
    await ev(id => document.querySelector(`[data-entity="${id}.q"]`).focus(), AS);
    await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    check('8n N10: Escape closes it, the keyboard goes back to its module', !(await open()) && (await active()) === 'card.main.module.apps', String(await active()));
    // Q-14: a press on the hand keeps the AppStack open; a hand card carried
    // into it disarms (v2's gesture). This also gives back the hand the rest
    // of the run expects.
    await page.keyboard.press('Control+Space'); await page.waitForTimeout(350);
    const calcId = await ev(() => Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.output === 'main' && e.app === 'calc')?.id);
    const cc = await box(`[data-entity="${calcId}"]`), asb = await box(`[data-entity="${AS}"]`);
    await page.mouse.move(cc.x + cc.width / 2, cc.y + cc.height / 2); await page.mouse.down(); await page.waitForTimeout(80);
    check('8n Q-14: a press on a hand card keeps the AppStack open (setting on by default)', await open());
    await page.waitForTimeout(220);
    await page.mouse.move(asb.x + asb.width / 2, asb.y + 60, { steps: 10 }); await page.waitForTimeout(80);
    await page.mouse.up(); await page.waitForTimeout(400);
    check('8n Q-14: a hand card dropped in the AppStack disarms (v2)', await ev(() => !Object.values(decklab.scene().entities).some(e => e.kind === 'card' && e.app === 'calc')));
    await live('8n: disarm into the AppStack');
    if (!(await open())) { await page.keyboard.press('Control+Space'); await page.waitForTimeout(300); }
    await ev(() => decklab.setPref('asKeepOnHand', false));
    const fc = await box('[data-entity="card.main.1"]');
    await page.mouse.move(fc.x + fc.width / 2, fc.y + fc.height / 2); await page.mouse.down(); await page.waitForTimeout(60);
    check('8n Q-14: the setting off, a press on the hand closes the AppStack (Q-02)', !(await open()));
    await page.keyboard.press('Escape'); await page.mouse.up(); await page.waitForTimeout(200);
    await ev(() => decklab.setPref('asKeepOnHand', true));
    for (const id of await ev(() => Object.keys(decklab.scene().entities).filter(k => /^(sheet|appstack)\./.test(k)))) await ev(i => decklab.store.dispatch({ type: 'entity.remove', id: i }), id);
    // and the windows this section launched close, so the layout is the one it found
    await ev(ids => { for (const id of Object.keys(decklab.wm.windows)) if (!ids.includes(id)) decklab.closeWindow(id); }, winsAt);
    await page.waitForTimeout(200);
    await live('8n: the AppStack');
  }

  // ---- right click on a card opens its sheet, as in v2 ----
  {
    const b = await page.locator('[data-entity="card.main.2"]').boundingBox();
    await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2, { button: 'right' });
    await page.waitForTimeout(260);
    check('right click opens the card sheet, as in v2', await ev(() => document.querySelector('.sheet:not(.ghost)')?.dataset.entity === 'sheet.card.main.2'));
    await page.keyboard.press('Escape');
    await page.waitForTimeout(150);
    check('Escape closes it', await ev(() => !document.querySelector('.sheet:not(.ghost)')));
  }

  // ---- the Deck's clicks: an app card opens its app, a module card its surface ----
  {
    const mainWs = await ev(() => decklab.scene().outputs.main.ws.active);
    const id = await ev(ws => Object.keys(decklab.wm.windows).length && Object.values(decklab.scene().entities)
      .find(e => e.kind === 'card' && e.output === 'main' && e.app !== 'settings' && !e.macro && !Object.values(decklab.wm.windows).some(w => w.app === e.app))?.id, mainWs);
    const before = await ev(() => Object.keys(decklab.wm.windows).length);
    const box = await page.locator(`[data-entity="${id}"]`).boundingBox();
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    await page.waitForTimeout(450);
    const opened = await ev(([i, n]) => ({ count: Object.keys(decklab.wm.windows).length, sheet: !!document.querySelector('.sheet:not(.ghost)'), app: decklab.scene().entities[i].app }), [id, before]);
    check('a left click on a card opens its app, not its sheet', opened.count === before + 1 && !opened.sheet, JSON.stringify({ id, ...opened }));
    const mb = await page.locator('[data-entity="card.main.module.apps"]').boundingBox();
    await page.mouse.click(mb.x + mb.width / 2, mb.y + mb.height / 2);
    await page.waitForTimeout(400);
    check('a left click on the Apps module card opens the AppStack', await ev(() => !!decklab.scene().entities['appstack.main'] && !!document.querySelector('[data-entity="appstack.main"]')));
    await page.keyboard.press('Escape');
    await page.waitForTimeout(150);
    await page.mouse.click(mb.x + mb.width / 2, mb.y + mb.height / 2, { button: 'right' });
    await page.waitForTimeout(250);
    check('a module card has no sheet: its right click does nothing', await ev(() => !document.querySelector('.sheet:not(.ghost)')));
  }

  // ---- the session: lock is real, the other actions are simulated ----
  {
    await ev(() => document.querySelector('[data-entity="mod.main.session"]').click());
    await page.waitForTimeout(350);
    check('the session panel offers its five actions', await ev(() => document.querySelectorAll('[data-action^="session."]').length === 5));
    await ev(() => document.querySelector('[data-entity="env.main.lock"]').click());
    await page.waitForTimeout(200);
    check('lock shows a lock surface on every output and makes the desk inert',
      await ev(() => !document.querySelector('.out .lock[hidden]') && [...document.querySelectorAll('.out > :not(.lock)')].every(n => n.inert)));
    await page.keyboard.press('Enter');
    await page.waitForTimeout(200);
    check('Enter unlocks', await ev(() => [...document.querySelectorAll('.out .lock')].every(n => n.hidden) && !document.querySelector('.out .wins[inert]')));
    // the lock's styles (LOCK-01): a paint of the same lock, one surface per output
    const s2 = await ev(() => ({ form: decklab.prefs.screen2, side: decklab.prefs.screen2Side, on: !!decklab.scene().outputs.side }));
    await ev(() => decklab.setScreen2('landscape', 'right'));
    await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="mod.main.session"]').click());
    await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="env.main.lock"]').click());
    await page.waitForTimeout(200);
    check('two outputs: two lock surfaces, the same identity on each', await ev(() => {
      const ns = [...document.querySelectorAll('.out .lock:not([hidden])')];
      return ns.length === 2 && new Set(ns.map(n => n.querySelector('.big')?.textContent)).size === 1;
    }));
    await ev(() => decklab.setPref('lockStyle', 'panel'));
    check('Panneau: the same lock, its identity on a plaque', await ev(() => [...document.querySelectorAll('.out .lock:not([hidden])')].every(n => n.classList.contains('lock--panel'))));
    await ev(() => decklab.setPref('lockStyle', 'filter'));
    check('Filtre: the same lock, the background filtered', await ev(() => [...document.querySelectorAll('.out .lock:not([hidden])')].every(n => n.classList.contains('lock--filter'))));
    await ev(() => decklab.setPref('lockStyle', 'veil'));
    await page.keyboard.press('Enter');
    await page.waitForTimeout(200);
    check('unlocked, every surface goes', await ev(() => [...document.querySelectorAll('.out .lock')].every(n => n.hidden)));
    // put the second screen back exactly as it was (a preset may have left it on)
    await ev(b => { if (b.on) decklab.setScreen2(b.form, b.side); else { decklab.prefs.screen2 = b.form; decklab.prefs.screen2Side = b.side; } }, s2);
    await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="mod.main.session"]').click());
    await page.waitForTimeout(300);
    await ev(() => decklab.setPref('toastMs', 900));
    await ev(() => document.querySelector('[data-entity="env.main.sleep"]').click());
    await page.waitForTimeout(250);
    check('a simulated action says so: a toast out of the Bar, and the live region', await ev(() => {
      const t = decklab.scene().entities['toast.main'], n = t && decklab.notices().list.find(x => x.id === t.notice);
      return !!n && n.title === 'Veille' && /Simulé/.test(n.body) && t.attachedTo === 'bar.main' && /Simulé/.test(document.getElementById('notice').textContent);
    }));
    await page.waitForTimeout(1100);
    check('the toast leaves on its own; the centre keeps the notice', await ev(() => !decklab.scene().entities['toast.main'] && decklab.notices().list[0].title === 'Veille'));
    await ev(() => decklab.setPref('toastMs', 4200));
  }

  // ---- the language: French and English, whole ----
  {
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.lang"]').click());
    await page.waitForTimeout(150);
    check('Language offers French and English', await ev(() => !!document.querySelector('[data-entity="panel.main.settings.lang.fr"]') && !!document.querySelector('[data-entity="panel.main.settings.lang.en"]')));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.lang.en"]').click());
    await page.waitForTimeout(600);
    check('English switches the document, the panel and the Deck names', await ev(() =>
      document.documentElement.lang === 'en' && document.querySelector('.panel h2')?.textContent === 'Settings'
      && [...document.querySelectorAll('.deck .nm')].some(n => n.textContent === 'Files') && document.getElementById('ro').textContent.startsWith('rev. ')));
    const french = await ev(() => {
      const words = ['Ouvrir','Fermer','Nouvelle','Épingler','Ranger','Désarmer','Armer','partout','Toujours','Fenêtres','Réglages','Langue','Affichage','Alimentation','Mises','Dictée','Comportement','Apparence','Connectivité','Système','Avancé','Propos','Gauche','Droite','vide','fenêtre','fenêtres','coupé','activé','armée','rangée','propre','épinglée','secteur','Espace','Aucune','Déverrouiller','Veille','Redémarrer','Éteindre','Verrouiller','Réseau','Muet','Coupé','Connecté','Tout','Non','labo','attend'];
      const hit = s => /[À-ÿ]/.test(s.replace(/[ç×]/g, '')) || words.some(w => new RegExp('(^|[^A-Za-zÀ-ÿ])' + w + '([^A-Za-zÀ-ÿ]|$)').test(s));
      const txt = document.body.innerText;
      const accents = [...new Set((txt.match(/[À-ÿ]/g) || []).filter(c => c !== 'ç' && c !== '×'))];
      const found = words.filter(w => new RegExp('(^|[^A-Za-zÀ-ÿ])' + w + '([^A-Za-zÀ-ÿ]|$)').test(txt));
      const aria = [...new Set([...document.querySelectorAll('[aria-label],[aria-description]')].filter(n => n.offsetParent !== null)
        .map(n => n.getAttribute('aria-label') || n.getAttribute('aria-description')).filter(hit))];
      return { accents, found, aria };
    });
    check('no French text or name is left in English', french.accents.length === 0 && french.found.length === 0 && french.aria.length === 0, JSON.stringify(french));
    // every Réglages page, not just the one on screen
    const bad = [];
    for (const pg of await ev(() => [...document.querySelectorAll('.panel .setnav [data-page]')].map(n => n.dataset.page))) {
      await ev(p => document.querySelector(`[data-entity="panel.main.settings.nav.${p}"]`).click(), pg);
      await page.waitForTimeout(40);
      const r = await ev(() => {
        const words = ['Ouvrir','Fermer','Nouvelle','Épingler','Ranger','Désarmer','Armer','partout','Toujours','Fenêtres','Réglages','Langue','Affichage','Alimentation','Mises','Dictée','Comportement','Apparence','Connectivité','Système','Avancé','Propos','Gauche','Droite','vide','fenêtre','fenêtres','coupé','activé','armée','rangée','propre','épinglée','secteur','Espace','Aucune','Déverrouiller','Veille','Redémarrer','Éteindre','Verrouiller','Réseau','Muet','Coupé','Connecté','Tout','Non','labo','attend'];
        const hit = s => /[À-ÿ]/.test(s.replace(/[ç×]/g, '')) || words.some(w => new RegExp('(^|[^A-Za-zÀ-ÿ])' + w + '([^A-Za-zÀ-ÿ]|$)').test(s));
        const txt = document.body.innerText;
        return { accents: [...new Set((txt.match(/[À-ÿ]/g) || []).filter(c => c !== 'ç' && c !== '×'))], found: words.filter(w => new RegExp('(^|[^A-Za-zÀ-ÿ])' + w + '([^A-Za-zÀ-ÿ]|$)').test(txt)),
          aria: [...new Set([...document.querySelectorAll('[aria-label],[aria-description]')].filter(n => n.offsetParent !== null).map(n => n.getAttribute('aria-label') || n.getAttribute('aria-description')).filter(hit))] };
      });
      if (r.accents.length || r.found.length || r.aria.length) bad.push([pg, r]);
    }
    check('every Réglages page is English', !bad.length, JSON.stringify(bad.slice(0, 3)));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.lang"]').click());
    await page.waitForTimeout(80);
    await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    const b = await page.locator('[data-entity="card.main.2"]').boundingBox();
    await page.mouse.click(b.x + b.width / 2, b.y + b.height / 2, { button: 'right' }); await page.waitForTimeout(300);
    check('the sheet is English', await ev(() => [...document.querySelectorAll('.sheet .mi')].map(n => n.textContent).join() === 'Open,New window,Pin to the Deck,Put in the stash,A click joins the instance,A click launches an instance,Disarm everywhere'));
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
    const ma = await page.locator('[data-entity="card.main.module.apps"]').boundingBox();
    await page.mouse.click(ma.x + ma.width / 2, ma.y + ma.height / 2); await page.waitForTimeout(350);
    check('the AppStack is English', await ev(() => document.querySelector('.appstack h2')?.textContent === 'Applications' && document.querySelector('.appstack input').placeholder === 'Search for an application'
      && [...document.querySelectorAll('.appstack .asrail .cl')].map(n => n.textContent).join() === 'All,Internet,Development,Multimedia,System,Jokers'), await ev(() => [...document.querySelectorAll('.appstack .asrail .cl')].map(n => n.textContent).join()));
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
    await ev(() => document.querySelector('[data-entity="mod.main.session"]').click()); await page.waitForTimeout(300);
    check('the session panel and the calendar are English', await ev(() => [...document.querySelectorAll('.envelope .eb')].slice(0, 5).map(n => n.textContent).join() === 'Lock,Sleep,Log out,Reboot,Power off'
      && document.querySelector('[data-entity="env.main"]').getAttribute('aria-label') === 'Session'));
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
    // back to French
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.lang"]').click()); await page.waitForTimeout(120);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.lang.fr"]').click()); await page.waitForTimeout(500);
    check('French comes back whole', await ev(() => document.documentElement.lang === 'fr' && document.querySelector('.panel h2')?.textContent === 'Réglages' && [...document.querySelectorAll('.deck .nm')].some(n => n.textContent === 'Fichiers')));
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
  }

  // ---- the pointer gives the keyboard (decision: cursor first) ----
  {
    await ev(() => { decklab.setPref('cursorScope', 'all'); decklab.setPref('mouseRefocus', true); });
    const mainWs = await ev(() => decklab.scene().outputs.main.ws.active);
    const b = await page.locator('[data-entity="card.main.2"]').boundingBox();
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 5 }); await page.waitForTimeout(200);
    check('hovering a card gives it the keyboard', (await focused()) === 'card.main.2', String(await focused()));
    const win = await ev(ws => Object.keys(decklab.wm.windows).find(id => decklab.wm.windows[id].ws === ws && id !== decklab.wm.focus), mainWs);
    const wb = await page.locator(`[data-out="main"] .win[data-win="${win}"]`).boundingBox();
    await page.mouse.move(wb.x + wb.width / 2, wb.y + wb.height / 2, { steps: 5 }); await page.waitForTimeout(200);
    check('hovering a window gives it the keyboard', (await ev(() => decklab.wm.focus)) === win, String(win));
    // a key pins the focus; the pointer retakes after retakePx
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 5 }); await page.waitForTimeout(120);
    await page.keyboard.press('ArrowRight'); await page.waitForTimeout(100);
    const keyed = await focused();
    await page.mouse.move(b.x + b.width / 2 + 3, b.y + b.height / 2 + 2, { steps: 2 }); await page.waitForTimeout(120);
    const pinned = await focused();
    const b4 = await page.locator('[data-entity="card.main.4"]').boundingBox();
    await page.mouse.move(b4.x + b4.width / 2, b4.y + b4.height / 2, { steps: 4 }); await page.waitForTimeout(150);
    const now = await focused();
    check('a key pins the focus; the pointer retakes after retakePx', keyed === 'card.main.3' && pinned === 'card.main.3' && now === 'card.main.4', JSON.stringify({ keyed, pinned, now }));
    // the scope can leave the cards alone and still focus windows
    await ev(() => decklab.setPref('cursorScope', 'windows'));
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 5 }); await page.waitForTimeout(160);
    check('the cursor scope can leave the cards alone', (await focused()) === 'card.main.4', String(await focused()));
    await page.mouse.move(wb.x + 10, wb.y + 10, { steps: 5 }); await page.waitForTimeout(160);
    check('in the windows scope the cursor still focuses windows', (await ev(() => decklab.wm.focus)) === win);
    await ev(() => decklab.setPref('cursorScope', 'all'));
    // the controls live in Comportement
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.behaviour"]').click()); await page.waitForTimeout(120);
    check('Comportement exposes the pointer focus controls',
      await ev(() => !!document.querySelector('[data-entity="panel.main.settings.cursorScope.all"]') && !!document.querySelector('[data-entity="panel.main.settings.mouseRefocus"]')));
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
  }
  await live('the pointer focus');

  // ---- tranche 7h: the layout survives a reload ----
  {
    await page.waitForTimeout(900);
    const norm = s => { const o = JSON.parse(JSON.stringify(s)); o.focus = null; o.previous = o.active; return JSON.stringify(o); };
    const before = norm(await ev(() => decklab.layout()));
    const stashBefore = await ev(() => decklab.scene().entities['stash.main']?.state);
    await page.reload();
    await page.waitForTimeout(1000);
    const after = norm(await ev(() => decklab.layout()));
    const stashAfter = await ev(() => decklab.scene().entities['stash.main']?.state);
    { let i = 0; while (i < before.length && before[i] === after[i]) i++;
      check('every workspace keeps its layout across a reload', before === after, JSON.stringify({ at: i, before: before.slice(Math.max(0, i - 80), i + 60), after: after.slice(Math.max(0, i - 80), i + 60) })); }
    check('the cache keeps its count and top card across a reload', JSON.stringify(stashBefore) === JSON.stringify(stashAfter), JSON.stringify({ stashBefore, stashAfter }));
  }

  // ---- tranche 8c: groups — Alt+G, a tab bar, a drop on the tabs, the next tab ----
  {
    const winsMain = () => ev(() => [...document.querySelectorAll('[data-out=main] .win')].filter(n => n.style.visibility !== 'hidden').map(n => n.dataset.win));
    if ((await winsMain()).length < 2) { await ev(() => document.querySelector('[data-entity="card.main.2"]').click()); await page.waitForTimeout(500); }
    const ids = await winsMain();
    const [A, B] = ids;
    const centre = async id => { const b = await page.locator(`[data-out=main] .win[data-win="${id}"]`).boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
    await page.mouse.move(...(await centre(A)), { steps: 4 });
    await page.waitForTimeout(120);
    await page.keyboard.press('Alt+g');
    await page.waitForTimeout(150);
    const gid = await ev(id => decklab.wm.windows[id].group, A);
    check('Alt+G makes the focused window a group', !!gid && (await ev(id => decklab.wm.focus === id, A)), `${A} ${gid}`);
    check('a group’s title bar is a tablist', await ev(id => document.querySelectorAll(`.win[data-win="${id}"] [role=tablist] [role=tab]`).length === 1, A));
    // Alt+drag B onto A's tab bar
    const tb = await page.locator(`[data-out=main] .win[data-win="${A}"] .tb`).boundingBox();
    await page.mouse.move(...(await centre(B)), { steps: 3 });
    await page.keyboard.down('Alt'); await page.mouse.down();
    await page.mouse.move(tb.x + tb.width / 2, tb.y + tb.height / 2, { steps: 14 });
    await page.waitForTimeout(120);
    check('over the tab bar, the window joins the group live (its own bar shows the tabs)', await ev(([gid, b]) => decklab.wm.windows[b].group === gid && document.querySelectorAll(`.win[data-win="${b}"] [role=tab]`).length === 2, [gid, B]));
    await shot('80-drop-on-tabs');
    await page.mouse.up(); await page.keyboard.up('Alt');
    await page.waitForTimeout(250);
    const g = await ev(gid => decklab.wm.groups[gid], gid);
    check('a window dropped on the tab bar joins the group', g && g.members.length === 2 && g.members.includes(B), JSON.stringify(g));
    const host = await ev(gid => { const g = decklab.wm.groups[gid]; return g.members[g.active]; }, gid);
    check('the group shows two tabs, one window', await ev(([gid]) => { const ws = [...document.querySelectorAll('[data-out=main] .win.grouped')]; return ws.length === 1 && ws[0].querySelectorAll('[role=tab]').length === 2; }, [gid]));
    await shot('81-group-tabs');
    // a click on a tab shows that member
    const other = (await ev(gid => decklab.wm.groups[gid].members, gid)).find(m => m !== host);
    await page.locator(`.gtab[data-gtab="${other}"]`).click();
    await page.waitForTimeout(150);
    check('clicking a tab shows that member', await ev(([gid, m]) => { const g = decklab.wm.groups[gid]; return g.members[g.active] === m && decklab.wm.focus === m && document.querySelector(`.gtab[data-gtab="${m}"]`).getAttribute('aria-selected') === 'true'; }, [gid, other]));
    await page.keyboard.press('Alt+Backquote');
    await page.waitForTimeout(120);
    check('Alt+` moves to the next tab', await ev(([gid, m]) => { const g = decklab.wm.groups[gid]; return g.members[g.active] !== m; }, [gid, other]));
    await live('groupe de deux');
    check('the layout memory keeps the group', await ev(gid => JSON.stringify(decklab.layout()).includes(gid), gid));
    // Alt+Shift+G: the focused member leaves; Alt+G again dissolves the rest
    const cur = await ev(() => decklab.wm.focus);
    await page.keyboard.press('Alt+Shift+G');
    await page.waitForTimeout(150);
    check('Alt+Shift+G takes the member out of its group, as its own tile', await ev(([gid, m]) => !decklab.wm.windows[m].group && decklab.wm.groups[gid]?.members.length === 1 && !!document.querySelector(`[data-out=main] .win[data-win="${m}"]:not(.grouped)`), [gid, cur]));
    const left = await ev(gid => decklab.wm.groups[gid].members[0], gid);
    await ev(id => { decklab.wm.focus = id; }, left);
    await page.keyboard.press('Alt+g');
    await page.waitForTimeout(150);
    check('Alt+G on a group dissolves it', await ev(() => !Object.keys(decklab.wm.groups).length));
    await live('groupe défait');
  }

  // ---- tranche 8d: resize on border, from the mouse and the keyboard ----
  {
    const R = () => ev(() => { const v = decklab.views.find(x => x.id === 'main'); return JSON.parse(JSON.stringify(v.rects)); });
    const K = await ev(() => { const v = decklab.views.find(x => x.id === 'main'); return v.root.getBoundingClientRect().width / decklab.scene().outputs.main.rect.w; });
    const O = await page.locator('[data-out=main]').boundingBox();
    const scr = (x, y) => [O.x + x * K, O.y + y * K];
    let r0 = await R();
    // two tiles side by side: the left one's right border, in the gap
    const ids = Object.keys(r0).sort((a, b) => r0[a].x - r0[b].x);
    const L = ids[0], Rt = ids.filter(id => r0[id].x >= r0[L].x + r0[L].w).sort((a, b) => r0[a].x - r0[b].x)[0];
    check('two tiles side by side on the main output', !!Rt, JSON.stringify(r0));
    const gx = r0[L].x + r0[L].w + 3, gy = r0[L].y + r0[L].h / 2;
    await page.mouse.move(...scr(gx, gy), { steps: 3 });
    await page.waitForTimeout(60);
    check('the border shows a resize cursor', await ev(() => document.querySelector('[data-out=main]').style.cursor) === 'ew-resize', await ev(() => document.querySelector('[data-out=main]').style.cursor));
    await page.mouse.down();
    await page.mouse.move(...scr(gx + 160, gy), { steps: 10 });
    await page.waitForTimeout(60);
    let r1 = await R();
    check('dragging the border moves that divider with the pointer (live)', Math.abs(r1[Rt].x - r0[Rt].x - 160) < 3, `${Rt}: ${r0[Rt].x.toFixed(0)} → ${r1[Rt].x.toFixed(0)}`);
    await page.mouse.up();
    await page.waitForTimeout(60);
    await shot('82-border-resized');
    await live('redimensionnement au bord');
    // Escape mid-drag puts the layout back
    r0 = await R();
    const gx2 = r0[L].x + r0[L].w + 3;
    await page.mouse.move(...scr(gx2, gy), { steps: 2 });
    await page.mouse.down();
    await page.mouse.move(...scr(gx2 - 200, gy), { steps: 8 });
    await page.keyboard.press('Escape');
    await page.mouse.up();
    await page.waitForTimeout(60);
    r1 = await R();
    check('Escape during a resize puts the layout back exactly', Math.abs(r1[Rt].x - r0[Rt].x) < 0.5 && Math.abs(r1[L].w - r0[L].w) < 0.5, `${r0[L].w} → ${r1[L].w}`);
    // the middle of a window is not a border: a press there is the hold, not a resize
    await page.mouse.move(...scr(r0[L].x + r0[L].w / 2, gy), { steps: 2 });
    check('the middle of a window shows no resize cursor', await ev(() => document.querySelector('[data-out=main]').style.cursor) === '');
    // the keyboard: Alt+Ctrl+ArrowRight grows the focused tile by 40 px
    await ev(id => decklab.wm.focus = id, L);
    r0 = await R();
    await page.keyboard.press('Alt+Control+ArrowRight');
    await page.waitForTimeout(60);
    r1 = await R();
    // the divider at its right edge moves 40 px (nested tiles in the same
    // column share the growth, as in Hyprland)
    check('Alt+Ctrl+→ moves the focused window’s right edge by 40 px', Math.abs((r1[L].x + r1[L].w) - (r0[L].x + r0[L].w) - 40) < 3, `${(r0[L].x + r0[L].w).toFixed(0)} → ${(r1[L].x + r1[L].w).toFixed(0)}`);
    // the rightmost tile grows too: its left edge moves
    await ev(id => decklab.wm.focus = id, Rt);
    r0 = await R();
    await page.keyboard.press('Alt+Control+ArrowRight');
    await page.waitForTimeout(60);
    r1 = await R();
    check('Alt+Ctrl+→ grows the rightmost window by its left edge', Math.abs(r1[Rt].w - r0[Rt].w - 40) < 3 && r1[Rt].x < r0[Rt].x, `${r0[Rt].w.toFixed(0)} → ${r1[Rt].w.toFixed(0)}`);
    await page.keyboard.press('Alt+Control+ArrowLeft');
    await page.waitForTimeout(60);
    check('Alt+Ctrl+← shrinks it back', Math.abs((await R())[Rt].w - r0[Rt].w) < 3);
    // the setting turns it off
    await ev(() => decklab.setPref('resizeOnBorder', false));
    r0 = await R();
    await page.mouse.move(...scr(r0[L].x + r0[L].w + 3, gy), { steps: 2 });
    check('resize on border off: no resize cursor', await ev(() => document.querySelector('[data-out=main]').style.cursor) === '');
    await ev(() => decklab.setPref('resizeOnBorder', true));
    await page.mouse.move(5, 5);
  }

  // ---- tranche 8f: the wm's options and the rules per app ----
  {
    await ev(() => document.querySelector('[data-entity="card.main.module.settings"]').click());
    await page.waitForTimeout(400);
    const P = 'panel.main.settings', q = s => `[data-entity="${P}.${s}"]`;
    await ev(s => document.querySelector(s).click(), q('nav.windows'));
    await page.waitForTimeout(150);
    const conf = () => ev(() => document.querySelector('.panel .conf')?.textContent || '');
    check('Fenêtres shows the options, the rules and the lines for hyprland.conf', (await conf()).includes('windowrulev2 = float, class:^(calc)$') && (await conf()).includes('general:gaps_in = 6'));
    // an option: a radio group and a range, in the engine's type, written in the lines
    await ev(s => document.querySelector(s).click(), q('layout.master'));
    await page.waitForTimeout(100);
    check('Disposition « Master » sets the engine and the line', await ev(() => decklab.wm.cfg.layout === 'master') && (await conf()).includes('general:layout = master'));
    await ev(s => document.querySelector(s).click(), q('layout.dwindle'));
    await ev(s => { const n = document.querySelector(s); n.value = 10; n.dispatchEvent(new Event('input', { bubbles: true })); n.dispatchEvent(new Event('change', { bubbles: true })); }, q('gapsIn'));
    await page.waitForTimeout(100);
    check('a range sets a number, and the line follows once it rests', await ev(() => decklab.wm.cfg.gapsIn === 10) && (await conf()).includes('general:gaps_in = 10'));
    await live('options du wm');
    // the rule: calc opens floating at its size
    await ev(() => decklab.store.dispatch({ type: 'hand.arm', app: 'calc', scope: 'local', output: 'main' }));
    await ev(() => decklab.act(Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.app === 'calc').id, 'new'));
    await page.waitForTimeout(400);
    const calc = await ev(() => Object.values(decklab.wm.windows).find(w => w.app === 'calc'));
    check('rule: Calculatrice opens floating at 360×520', calc && calc.floating && calc.float.w === 360 && calc.float.h === 520, JSON.stringify(calc?.float));
    await shot('84-rule-calc');
    // a new rule: the page grows, the panel is measured again, the focus goes to it
    const n0 = await ev(() => decklab.wm.rules.length);
    await ev(s => { document.querySelector(s).value = 'notes'; }, q('ruleapp'));
    await ev(s => document.querySelector(s).click(), q('ruleadd'));
    await page.waitForTimeout(300);
    check('a rule can be added, and the keyboard lands on it', await ev(() => decklab.wm.rules.at(-1).app === 'notes') && (await ev(() => decklab.wm.rules.length)) === n0 + 1 && (await focused()) === `${P}.r${n0}.float`, String(await focused()));
    check('its rows that do not apply yet are disabled', await ev(s => document.querySelector(s).getAttribute('aria-disabled') === 'true' && document.querySelector(s.replace('pin', 'w')).disabled, q(`r${n0}.pin`)));
    await ev(s => document.querySelector(s).click(), q(`r${n0}.float`));
    await page.waitForTimeout(100);
    check('Flottante enables its size and pin, and writes the rule', await ev(n => decklab.wm.rules[n].float === true, n0) && (await conf()).includes('windowrulev2 = float, class:^(notes)$') && await ev(s => !document.querySelector(s).getAttribute('aria-disabled'), q(`r${n0}.pin`)));
    await ev(s => document.querySelector(s).click(), q(`r${n0}.ws.special`));
    await page.waitForTimeout(100);
    check('Espace « Spécial » writes workspace special', (await conf()).includes('windowrulev2 = workspace special, class:^(notes)$'));
    await live('règle ajoutée');
    check('the options and the rules are remembered', await ev(() => { const m = JSON.parse(localStorage.getItem('decklabv3.wm')); return m.cfg.gapsIn === 10 && m.rules.some(r => r.app === 'notes' && r.ws === 'special'); }));
    await ev(s => document.querySelector(s).click(), q(`r${n0}.remove`));
    await page.waitForTimeout(300);
    check('a rule can be removed', await ev(() => !decklab.wm.rules.some(r => r.app === 'notes')));
    await live('règle retirée');
    await ev(s => { const n = document.querySelector(s); n.value = 6; n.dispatchEvent(new Event('input', { bubbles: true })); n.dispatchEvent(new Event('change', { bubbles: true })); }, q('gapsIn'));
    await ev(s => document.querySelector(s).click(), q('close'));
    await page.waitForTimeout(200);
  }

  // ---- tranche 8k: one output by default; the portrait one switched from the Réglages ----
  {
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.display"]').click());
    await page.waitForTimeout(150);
    // (8z: the switch became the v2's « Second écran », none or a form)
    const sw = () => ev(() => document.querySelector('[data-pref="screen2"][aria-checked="true"]')?.dataset.value);
    check('Réglages › Affichage says the second screen: portrait', (await sw()) === 'portrait');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.screen2.off"]').click());
    await page.waitForTimeout(500);
    const off = await ev(() => ({ outs: Object.keys(decklab.scene().outputs).join(), views: document.querySelectorAll('.out').length, side: Object.values(decklab.scene().entities).filter(e => e.output === 'side').length, kb: decklab.keyboard().output, mons: document.querySelectorAll('.panel .monmap .mon').length, ws2: Object.values(decklab.wm.windows).filter(w => w.ws === 2).length, saved: JSON.parse(localStorage.getItem('decklabv3.prefs')).prefs.screen2 }));
    check('switched off: the output, its view and its entities go; its windows stay on their workspace', off.outs === 'main' && off.views === 1 && off.side === 0 && off.kb === 'main' && off.mons === 1 && off.ws2 > 0 && off.saved === 'off', JSON.stringify(off));
    await live('une sortie');
    await shot('90-one-output');
    check('the seg says none, the side is not asked; the focus stays in the Réglages', (await sw()) === 'off' && await ev(() => !document.querySelector('[data-pref="screen2Side"]')) && /^panel\.main\.settings\./.test(await focused()), String(await focused()));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.screen2.portrait"]').click());
    await page.waitForTimeout(600);
    const on = await ev(() => { const hand = o => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.output === o && e.scope === 'common').sort((a, b) => a.order - b.order).map(e => e.app).join(); return { outs: Object.keys(decklab.scene().outputs).join(), views: document.querySelectorAll('.out').length, same: hand('main') === hand('side'), saved: JSON.parse(localStorage.getItem('decklabv3.prefs')).prefs.screen2 }; });
    check('switched on again: the portrait output comes back with main\'s common hand', on.outs === 'main,side' && on.views === 2 && on.same && on.saved === 'portrait', JSON.stringify(on));
    await live('deux sorties de nouveau');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(200);
  }

  // ---- tranche 8l: between the Deck's groups, a space or a groove (Q-10 C) ----
  {
    const gapAt = () => ev(() => {
      const v = decklab.views.find(x => x.id === 'main'), T = v.topology(), geo = v.last.geo;
      const i = T.cards.findIndex((c, k) => c.kind === 'card' && T.cards[k + 1]?.kind === 'deckmodule');
      return { group: geo[i + 1].u - geo[i + 1].a - (geo[i].u + geo[i].a), inHand: geo[1].u - geo[1].a - (geo[0].u + geo[0].a), seps: document.querySelectorAll('.deck .sep, .deck hr, .deck [role=separator]').length };
    });
    await page.mouse.move(700, 300);
    await page.waitForTimeout(500);
    const a = await gapAt();
    check('a named space between the hand and the module cards, and no separator drawn', a.group > a.inHand + 4 && a.seps === 0, JSON.stringify(a));
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.deck"]').click());
    await page.waitForTimeout(150);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.deckGroups.groove"]').click());
    await page.waitForTimeout(150);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(600);
    const b = await gapAt();
    check('Réglages › Deck: « Un sillon » widens the break into a groove of the matter', await ev(() => decklab.prefs.deckGroups === 'groove') && b.group > a.group + 15 && b.seps === 0, JSON.stringify(b));
    await live('deck en sillon');
    await shot('89-deck-groove');
    await ev(() => decklab.setPref('deckGroups', 'space'));
    await page.waitForTimeout(400);
  }

  // ---- tranche 8m: the retile is seen before the card lands (Q-09 A) ----
  {
    const launch = ms => ev(async ms => {
      decklab.setPref('retileMs', ms);
      const v = decklab.views.find(x => x.id === 'main');
      await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
      const before = Object.fromEntries(Object.entries(v.drawn).map(([k, x]) => [k, { ...x }]));
      const card = Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.output === 'main' && e.app !== 'settings');
      decklab.act(card.id, 'new');
      const id = decklab.wm.focus, t0 = performance.now(), samples = [];
      const near = (a, b) => a && b && ['x', 'y', 'w', 'h'].every(k => Math.abs(a[k] - b[k]) < 0.5);
      await new Promise(res => { const tick = () => {
        const t = performance.now() - t0, old = Object.keys(before).filter(k => v.rects[k]);
        samples.push({ t, placed: old.every(k => near(v.drawn[k], v.rects[k])), between: old.some(k => !near(v.drawn[k], v.rects[k]) && !near(v.drawn[k], before[k])), landed: !v.hidden.has(id) });
        if (t < 700) requestAnimationFrame(tick); else res();
      }; requestAnimationFrame(tick); });
      const old = Object.keys(before).filter(k => v.rects[k]);
      return { id, moved: old.filter(k => !near(before[k], v.rects[k])).length, placedAt: samples.find(x => x.placed)?.t, landedAt: samples.find(x => x.landed)?.t, between: samples.some(x => x.between), first: samples[0] };
    }, ms);
    const a = await launch(140);
    check('a launch retiles the windows already there: they slide (a layout motion, between their two tiles)', a.moved > 0 && a.between, JSON.stringify(a));
    check('DL-008: the retile is in place before the card lands', a.placedAt != null && a.landedAt != null && a.placedAt < a.landedAt && a.placedAt <= 140 + 60, JSON.stringify(a));
    await ev(id => decklab.closeWindow(id), a.id);
    const b = await launch(0);
    check('retileMs 0: the retile is a jump at the first frame, still before the landing', b.first.placed && b.placedAt < b.landedAt, JSON.stringify(b));
    await ev(id => decklab.closeWindow(id), b.id);
    await ev(() => decklab.setPref('retileMs', 140));
    check('Réglages › Mouvements has the layout motion\'s row and every other contract (the port: tunable)', await ev(() => { decklab.openSettings('card.main.module.settings'); return true; }) && await (async () => { await page.waitForTimeout(300); await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.motion"]').click()); await page.waitForTimeout(150); return ev(() => !!document.querySelector('[data-entity="panel.main.settings.retileMs"]') && document.querySelectorAll('.panel .grp.mot').length > 5); })());
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(200);
  }

  // ---- tranche 8j: the modules between the Deck and the Bar (Q-07 B) ----
  {
    const reveal = await ev(() => { const r = decklab.prefs.barReveal; decklab.setPref('barReveal', 'always'); return r; });
    // (the drops aim at a token's place measured at rest: the tokens lie side
    // by side here; stacked tokens fan out under a carried module, port P8)
    await ev(() => decklab.setPref('tokStack', false));
    await page.mouse.move(700, 300);
    await page.waitForTimeout(300);
    const mods = () => ev(() => { const s = decklab.scene(), of = k => Object.values(s.entities).filter(e => e.kind === k && e.output === 'main').sort((a, b) => a.order - b.order).map(e => e.module).join(); return { bar: of('module'), deck: of('deckmodule') }; });
    const box = async sel => { const b = await page.locator(sel).boundingBox(); return { x: b.x + b.width / 2, y: b.y + b.height / 2, w: b.width, h: b.height }; };
    // a press, a short move past the slop (no wait: no hold), a carry, a drop
    const carry = async (from, to) => {
      await page.mouse.move(from.x, from.y);
      await page.mouse.down();
      await page.mouse.move(from.x + 10, from.y - 10, { steps: 2 });
      const up = await ev(() => ({ clone: document.querySelectorAll('.draglayer .mheld').length, hidden: [...document.querySelectorAll('#holder [data-entity]')].filter(n => n.style.visibility === 'hidden').length }));
      await page.mouse.move(to.x, to.y, { steps: 8 });
      up.at = await ev(([x, y]) => { const n = document.elementFromPoint(x, y); return [x | 0, y | 0, n?.className?.baseVal ?? n?.className, n?.closest('.out')?.dataset.out]; }, [to.x, to.y]);
      await page.mouse.up();
      await page.waitForTimeout(450);
      return up;
    };
    const ok = async () => ev(() => decklab.modelChecks().every(c => !c.errors.length));
    const m0 = await mods();
    check('seed: Dictée, Réglages and Applications in the Deck (the shell\'s order, 8x), the others in the Bar', m0.deck === 'dictation,settings,appstack' && !m0.bar.includes('settings'), JSON.stringify(m0));
    // reorder inside the Deck
    const st = await box('[data-entity="card.main.module.settings"]'), ap = await box('[data-entity="card.main.module.apps"]');
    const horiz = Math.abs(ap.x - st.x) > Math.abs(ap.y - st.y);
    const up = await carry(st, horiz ? { x: ap.x + ap.w * 0.7, y: ap.y } : { x: ap.x, y: ap.y + ap.h * 0.7 });
    check('a module is picked up past the slop at once: a clone, its card hidden, no hold', up.clone === 1 && up.hidden === 1, JSON.stringify(up));
    const m1 = await mods();
    check('dropped in the Deck: the module cards reorder (module.place)', m1.deck === 'dictation,appstack,settings' && await ok(), JSON.stringify(m1));
    check('the drop was not a click: no Réglages opened', await ev(() => !Object.keys(decklab.scene().entities).some(id => id.startsWith('panel.'))));
    // the Deck to the Bar: converted, between the Bar's first two modules
    const b0 = await box('[data-entity="mod.main.session"]'), bar = await ev(() => { const r = document.querySelector('[data-out=main] .bar').getBoundingClientRect(); return { horiz: r.width >= r.height }; });
    const b1 = await box('#holder [data-out=main] .bar .module:nth-of-type(2)');
    const between = bar.horiz ? { x: (b0.x + b1.x) / 2, y: b0.y } : { x: b0.x, y: (b0.y + b1.y) / 2 };
    const c2 = await carry(await box('[data-entity="card.main.module.settings"]'), between);
    const m2 = await mods();
    check('Réglages dropped on the Bar: a Bar module now, second in it (module.convert)', m2.bar.split(',')[1] === 'settings' && m2.deck === 'dictation,appstack' && await ok(), JSON.stringify({ m2, c2, b0, b1 }));
    await live('réglages dans la bar');
    await shot('94-module-in-bar');
    await page.locator('[data-entity="mod.main.settings"]').click();
    await page.waitForTimeout(350);
    check('its click opens the Réglages, anchored on the Bar module', await ev(() => Object.values(decklab.scene().entities).some(e => e.kind === 'panel' && (e.anchor === 'mod.main.settings' || e.returnTo === 'mod.main.settings'))));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(250);
    // and back to the Deck, first among the module cards
    const ap2 = await box('[data-entity="card.main.module.apps"]');
    await carry(await box('[data-entity="mod.main.settings"]'), horiz ? { x: ap2.x - ap2.w * 0.7, y: ap2.y } : { x: ap2.x, y: ap2.y - ap2.h * 0.7 });
    const m3 = await mods();
    check('back to the Deck: a module card again, before Applications', m3.deck === 'dictation,settings,appstack' && !m3.bar.includes('settings') && await ok(), JSON.stringify(m3));
    // a Bar module into the Deck: the clock, and its click opens its envelope
    const ap3 = await box('[data-entity="card.main.module.apps"]');
    await carry(await box('[data-entity="mod.main.clock"]'), horiz ? { x: ap3.x + ap3.w * 0.7, y: ap3.y } : { x: ap3.x, y: ap3.y + ap3.h * 0.7 });
    const m4 = await mods();
    check('the clock dropped in the Deck: a module card after Applications', m4.deck === 'dictation,settings,appstack,clock' && !m4.bar.includes('clock') && await ok(), JSON.stringify(m4));
    await live('horloge dans le deck');
    await shot('95-clock-in-deck');
    await page.locator('[data-entity="card.main.module.clock"]').click();
    await page.waitForTimeout(400);
    check('its card opens the clock\'s envelope, held, returning to the card', await ev(() => Object.values(decklab.scene().entities).some(e => e.kind === 'envelope' && e.output === 'main' && e.tab === 'clock' && e.held && e.returnTo === 'card.main.module.clock')));
    await page.keyboard.press('Escape');
    await page.waitForTimeout(250);
    // Escape during a carry puts it back; a drop on the desktop does nothing
    const ck = await box('[data-entity="card.main.module.clock"]');
    await page.mouse.move(ck.x, ck.y); await page.mouse.down(); await page.mouse.move(ck.x + 40, ck.y - 200, { steps: 6 });
    await page.keyboard.press('Escape'); await page.mouse.up(); await page.waitForTimeout(300);
    check('Escape during a carry: nothing moves, no clone left', JSON.stringify(await mods()) === JSON.stringify(m4) && await ev(() => !document.querySelector('.draglayer .mheld')));
    const ob = await page.locator('[data-out=main]').boundingBox();
    await carry(ck, { x: ob.x + ob.width * 0.5, y: ob.y + ob.height * 0.4 });
    check('dropped on the desktop: the module goes back to its place', JSON.stringify(await mods()) === JSON.stringify(m4));
    // the place is kept (8j+): another page of the lab opens on it
    const kept = await ev(() => decklab.modulesKept().main);
    check('the modules\' place is kept on every move', kept && kept.bar.join() === m4.bar && kept.deck.join() === m4.deck, JSON.stringify(kept));
    const storage = await ev(() => JSON.stringify({ ...localStorage }));
    const ctx2 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx2.addInitScript(s => { const o = JSON.parse(s); for (const k in o) localStorage.setItem(k, o[k]); }, storage);
    const other = await ctx2.newPage();
    await other.goto(page.url());
    await other.waitForTimeout(600);
    const seen = await other.evaluate(() => { const s = decklab.scene(), of = k => Object.values(s.entities).filter(e => e.kind === k && e.output === 'main').sort((a, b) => a.order - b.order).map(e => e.module).join(); return { bar: of('module'), deck: of('deckmodule'), ok: decklab.modelChecks().every(c => !c.errors.length) }; });
    await ctx2.close();
    check('a new page of the lab opens with the modules where they were left', seen.bar === m4.bar && seen.deck === m4.deck && seen.ok, JSON.stringify(seen));
    // Réglages › Deck › Rétablir: every module back where the seed puts it
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.deck"]').click());
    await page.waitForTimeout(150);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.modreset"]').click());
    await page.waitForTimeout(300);
    const m5 = await mods();
    check('Réglages › Deck › « Rétablir la place d’origine »: the Bar and the Deck as seeded, the record cleared', m5.bar === m0.bar && m5.deck === m0.deck && await ok() && await ev(() => !localStorage.getItem('decklabv3.modules')), JSON.stringify(m5));
    check('the focus stays on the button', (await focused()) === 'panel.main.settings.modreset', String(await focused()));
    check('the clock back in the Bar shows the time at once', /\d/.test(await ev(() => document.querySelector('[data-entity="mod.main.clock"]')?.textContent || '')));
    await live('modules rétablis');
    await shot('96-deck-modreset');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(250);
    await ev(r => decklab.setPref('barReveal', r), reveal);
    await ev(() => decklab.setPref('tokStack', true));
    await page.waitForTimeout(300);
  }

  // ---- tranche 8i: focus and dismissal — one authority (Q-02 A, Q-03 A) ----
  {
    const ents = () => ev(() => Object.keys(decklab.scene().entities).filter(id => /^(sheet|env|panel|appstack)\./.test(id)).sort().join());
    // a point of an output outside every entity of the shell (the desktop or a
    // window: the windows tile the workspace, a press there closes and acts)
    const desk = o => ev(o => {
      const r = document.querySelector(`[data-out="${o}"]`).getBoundingClientRect();
      for (let y = 0.2; y < 0.8; y += 0.05) for (let x = 0.1; x < 0.9; x += 0.05) {
        const px = r.left + r.width * x, py = r.top + r.height * y, n = document.elementFromPoint(px, py);
        if (n && n.closest(`[data-out="${o}"]`) && !n.closest('[data-entity]')) return { x: px, y: py };
      }
      return null;
    }, o);
    await page.keyboard.press('Escape');
    await ev(() => { for (const e of Object.values(decklab.scene().entities)) if (/^(sheet|env|panel|appstack)\./.test(e.id)) decklab.store.dispatch({ type: 'entity.remove', id: e.id }); });
    await page.waitForTimeout(200);
    // DL-002: the pointer's focus does not hold a hover-opened envelope
    await ev(() => { decklab.setPref('barReveal', 'hover'); decklab.setPref('barPanelOpen', 'hover'); decklab.setPref('cursorScope', 'all'); });
    const ob = await page.locator('[data-out=main]').boundingBox();
    await page.mouse.move(ob.x + ob.width * 0.5, ob.y + ob.height * 0.45, { steps: 3 });
    await page.waitForTimeout(700);
    await page.mouse.move(ob.x + 1, ob.y + ob.height * 0.45, { steps: 3 });
    await page.waitForTimeout(450);
    const sb = await page.locator('[data-entity="mod.main.session"]').boundingBox();
    await page.mouse.move(sb.x + sb.width / 2, sb.y + sb.height / 2, { steps: 3 });
    await page.waitForTimeout(450);
    const open = await ev(() => ({ env: !!decklab.scene().entities['env.main'], focus: document.activeElement?.dataset?.entity, by: decklab.focusBy() }));
    check('hovering the Session module opens the envelope and gives it the pointer\'s focus', open.env && open.focus === 'mod.main.session' && open.by === 'ptr', JSON.stringify(open));
    const away = await desk('main');
    await page.mouse.move(away.x, away.y, { steps: 3 });
    await page.waitForTimeout(1300);
    check('DL-002: leaving closes it and hides the Bar, though the pointer gave the module the focus', await ev(() => !decklab.scene().entities['env.main'] && decklab.barShow('main') === 0));
    // a key holds it: the keyboard's focus pins the Bar
    await page.mouse.move(ob.x + 1, ob.y + ob.height * 0.45, { steps: 3 });
    await page.waitForTimeout(450);
    await page.mouse.move(sb.x + sb.width / 2, sb.y + sb.height / 2, { steps: 3 });
    await page.waitForTimeout(450);
    // (along the Bar: an arrow inwards would give the keys back to the window, Q-35)
    await page.keyboard.press('ArrowDown');
    // (the pointer would retake the focus on a window it crosses: « curseur d'abord »)
    await ev(() => decklab.setPref('cursorScope', 'none'));
    await page.mouse.move(away.x, away.y);
    await page.waitForTimeout(1300);
    check('a key pins it: after an arrow the Bar and its envelope stay', await ev(() => decklab.focusBy() === 'kb' && !!decklab.scene().entities['env.main'] && decklab.barShow('main') === 1));
    // a click opens on purpose: held, the pointer leaving does not close it
    await page.keyboard.press('Escape');
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('cursorScope', 'none'); });
    await page.waitForTimeout(300);
    const cb = await page.locator('[data-entity="mod.main.clock"]').boundingBox();
    await page.mouse.click(cb.x + cb.width / 2, cb.y + cb.height / 2);
    await page.mouse.move(away.x, away.y, { steps: 3 });
    await page.waitForTimeout(1000);
    check('an envelope opened by a click is held: leaving does not close it', await ev(() => decklab.scene().entities['env.main']?.held === true));
    // DL-003: a press on the desktop closes every surface it is not in
    // (the point is found with the envelope open: it is outside it)
    const out1 = await desk('main');
    await page.mouse.click(out1.x, out1.y);
    await page.waitForTimeout(200);
    check('DL-003: a click outside closes the envelope', !(await ents()), String(await ents()));
    await ev(() => { decklab.setPref('barPanelOpen', 'click'); decklab.toggleAppStack('main'); decklab.openSettings('card.main.module.settings'); });
    await page.waitForTimeout(400);
    const d2 = await desk('main');
    const both = await ents();
    await page.mouse.click(d2.x, d2.y);
    await page.waitForTimeout(250);
    check('DL-003: a click outside closes the AppStack and the Réglages', both === 'appstack.main,panel.main.settings' && !(await ents()), both);
    // a press in a surface keeps it; a press on its opener is the click's (a toggle)
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(400);
    const nav = await page.locator('[data-entity="panel.main.settings.nav.display"]').boundingBox();
    await page.mouse.click(nav.x + nav.width / 2, nav.y + nav.height / 2);
    await page.waitForTimeout(200);
    check('a click inside the Réglages keeps them open', (await ents()) === 'panel.main.settings');
    const asc = await page.locator('[data-entity="card.main.module.apps"]').boundingBox();
    await page.mouse.click(asc.x + asc.width / 2, asc.y + asc.height / 2);
    await page.waitForTimeout(300);
    check('a click on the AppStack card closes the Réglages and opens the AppStack', (await ents()) === 'appstack.main', (await ents()) + ' ' + JSON.stringify(asc) + ' ' + await ev(([x, y]) => document.elementFromPoint(x, y)?.closest('[data-entity]')?.dataset.entity, [asc.x + asc.width / 2, asc.y + asc.height / 2]));
    await page.mouse.click(asc.x + asc.width / 2, asc.y + asc.height / 2);
    await page.waitForTimeout(300);
    check('its card toggles it: a second click closes it, not close-then-reopen', !(await ents()));
    // a card's sheet: a click elsewhere closes it, and the click still acts
    await ev(() => decklab.openSheet('card.main.1'));
    await page.waitForTimeout(250);
    const w0 = await ev(() => decklab.wm.focus);
    const win = await ev(w0 => { const ws = decklab.scene().outputs.main.ws.active; const w = Object.values(decklab.wm.windows).find(w => String(w.ws) === String(ws) && w.id !== w0 && !w.floating); const r = w && document.querySelector(`[data-win="${w.id}"]`)?.getBoundingClientRect(); if (!w || !r) return null; const x = r.left + r.width / 2, y = r.top + r.height / 2, at = document.elementFromPoint(x, y)?.closest('[data-win]')?.dataset.win; return at && at !== w0 ? { id: at, x, y } : null; }, w0);
    if (win) {
      await page.mouse.click(win.x, win.y);
      await page.waitForTimeout(250);
      check('a click on a window closes the sheet and focuses that window', !(await ents()) && await ev(id => decklab.wm.focus === id, win.id), JSON.stringify(win) + ' ' + (await ents()) + ' ' + await ev(() => decklab.wm.focus));
    } else check('a click on a window closes the sheet and focuses that window', false, 'no second window on the workspace');
    // C4: the keyboard stays on the output of the surface that has the focus
    await ev(() => decklab.toggleAppStack('main'));
    await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="appstack.main.close"]').focus());
    const sideBox = await page.locator('[data-out=side]').boundingBox();
    await page.mouse.move(sideBox.x + sideBox.width / 2, sideBox.y + sideBox.height / 2, { steps: 4 });
    await ev(() => document.querySelector('[data-out=side]').dispatchEvent(new PointerEvent('pointerenter')));
    await page.keyboard.press('Escape');
    await page.waitForTimeout(200);
    check('C4: Escape closes the focused surface on its output, the pointer being on the other', !(await ents()) && (await ev(() => decklab.keyboard().output)) === 'main', String(await ents()));
    await page.mouse.move(700, 400);
    await live('focus et fermeture');
  }

  // ---- tranche 8h: notifications — the centre, the toast out of the rail, « Ne pas déranger » ----
  {
    const mod = () => ev(() => { const n = document.querySelector('[data-entity="mod.main.notifs"]'); return { name: n.getAttribute('aria-label'), badge: n.querySelector('.badge')?.textContent || '' }; });
    const count = () => ev(() => decklab.notices().list.length);
    const m0 = await mod(), c0 = await count();
    check('the Bar has a Notifications module: its name and its badge count the centre', new RegExp(`^Notifications, ${c0} notifications?$`).test(m0.name) && m0.badge === String(c0), JSON.stringify(m0));
    await ev(() => decklab.setPref('toastMs', 900));
    await ev(() => decklab.notify({ app: 'mail', title: 'Courrier', body: 'Trois nouveaux messages.' }, { out: 'main' }));
    await page.waitForTimeout(300);
    const t = await ev(() => { const e = decklab.scene().entities['toast.main'], n = document.querySelector('[data-entity="toast.main"]'); return e && n && { size: e.size, att: e.attachedTo, hidden: n.getAttribute('aria-hidden'), text: n.textContent, vis: n.style.visibility, live: document.getElementById('notice').textContent }; });
    check('a new notice comes out of the rail as a toast, measured, said by the live region', t && t.att === 'bar.main' && t.size && t.hidden === 'true' && t.vis === '' && t.text.includes('Trois nouveaux messages.') && t.live === 'Courrier — Trois nouveaux messages.', JSON.stringify(t));
    check('the module counts it', (await mod()).badge === String(c0 + 1));
    await live('toast');
    await shot('87-toast');
    // the pointer over it holds it; off it, it leaves
    const tb = await page.locator('[data-entity="toast.main"]').boundingBox();
    await page.mouse.move(tb.x + tb.width / 2, tb.y + tb.height / 2);
    await page.waitForTimeout(1300);
    const held = await ev(() => !!decklab.scene().entities['toast.main']);
    await page.mouse.move(700, 400);
    await page.waitForTimeout(1900);
    check('the pointer over a toast holds it; off it, the toast leaves', held && await ev(() => !decklab.scene().entities['toast.main']));
    // a click on a toast opens the centre
    await ev(() => decklab.notify({ app: 'chat', title: 'Discussion', body: 'Un message.' }, { out: 'main' }));
    await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="toast.main"]').click());
    await page.waitForTimeout(400);
    const centre = await ev(() => ({ tab: decklab.scene().entities['env.main']?.tab, rows: document.querySelectorAll('[data-entity="env.main"] .nn').length, list: decklab.notices().list.length, toast: !!decklab.scene().entities['toast.main'] }));
    check('a click on a toast opens the centre, which lists every notice', centre.tab === 'notifs' && centre.rows === centre.list && !centre.toast, JSON.stringify(centre));
    check('the envelope\'s panel sits inside it', await ev(() => { const e = document.querySelector('[data-entity="env.main"]').getBoundingClientRect(), p = document.querySelector('[data-entity="env.main"] .epanel').getBoundingClientRect(); return p.top >= e.top - 0.5 && p.bottom <= e.bottom + 0.5 && p.left >= e.left - 0.5 && p.right <= e.right + 0.5; }));
    await live('centre');
    await shot('88-centre');
    // dismiss one: the keyboard goes to the next one
    const first = await ev(() => decklab.notices().list[0].id), second = await ev(() => decklab.notices().list[1].id);
    await ev(id => document.querySelector(`[data-entity="env.main.del${id}"]`).click(), first);
    await page.waitForTimeout(250);
    check('a notice is dismissed, the keyboard lands on the next', !(await ev(id => decklab.notices().list.some(n => n.id === id), first)) && (await focused()) === `env.main.del${second}`, String(await focused()));
    // « Ne pas déranger »: no toast, the centre keeps counting
    await ev(() => document.querySelector('[data-entity="env.main.dnd"]').click());
    await page.waitForTimeout(150);
    const c1 = await count();
    await ev(() => decklab.notify({ app: 'mail', title: 'Courrier', body: 'Silence.' }, { out: 'main' }));
    await page.waitForTimeout(250);
    check('« Ne pas déranger »: no toast, the notice is kept, the module says it', await ev(() => decklab.prefs.dnd && !decklab.scene().entities['toast.main']) && (await count()) === c1 + 1 && /ne pas déranger$/.test((await mod()).name));
    await ev(() => document.querySelector('[data-entity="env.main.dnd"]').click());
    await page.waitForTimeout(150);
    await ev(() => document.querySelector('[data-entity="env.main.clear"]').click());
    await page.waitForTimeout(250);
    check('« Tout effacer » empties the centre; the keyboard stays in it', (await count()) === 0 && (await mod()).name === 'Notifications, aucune' && (await mod()).badge === '' && (await focused()) === 'env.main.dnd', String(await focused()));
    await live('centre vidé');
    await page.keyboard.press('Escape');
    await page.waitForTimeout(200);
    // Réglages › Notifications: « Ne pas déranger », the toasts, their duration, a test
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.notifications"]').click());
    await page.waitForTimeout(150);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.notifytest"]').click());
    await page.waitForTimeout(300);
    check('the Notifications page sends a test notice', await ev(() => !!decklab.scene().entities['toast.main'] && decklab.notices().list.length === 1));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.toasts"]').click());
    await page.waitForTimeout(150);
    check('« Afficher les toasts » off takes the toast away and disables its duration', await ev(() => !decklab.prefs.toasts && !decklab.scene().entities['toast.main'] && document.querySelector('[data-entity="panel.main.settings.toastMs"]').disabled));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.toasts"]').click());
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(200);
    await ev(() => decklab.setPref('toastMs', 4200));
  }

  // ---- tranche 8s: the lab's sidebar (checks, presets) and Réglages › Labo (Q-06 C, Q-17, H1–H9) ----
  {
    const st0 = await ev(() => decklab.labState());
    const kept0 = await ev(() => ({ lang: decklab.prefs.lang, rules: JSON.stringify(decklab.wm.rules), reg: JSON.stringify({ a: decklab.controls().reg.actions, b: decklab.controls().reg.binds }), outs: Object.keys(decklab.scene().outputs).join() }));
    await ev(() => decklab.setPref('dnd', true));
    // H1: beside the stage, never over an output
    const geo = await ev(() => { const s = document.getElementById('side').getBoundingClientRect(), st = document.getElementById('stage').getBoundingClientRect();
      const outs = [...document.querySelectorAll('.out')].map(n => n.getBoundingClientRect());
      return { w: s.width, beside: s.left >= st.right - 1, clear: outs.every(o => o.right <= s.left + 0.5) }; });
    check('8s H1: a thin sidebar beside the stage, clear of every output', geo.w > 150 && geo.w < 280 && geo.beside && geo.clear, JSON.stringify(geo));
    // H2: the rows of decklab.checks(), as the QA reads them
    await page.waitForTimeout(600);
    const rows = await ev(() => { const c = decklab.checks(), r = [...document.querySelectorAll('#checks .chk')];
      return { n: c.length, shown: r.length, same: r.every((x, i) => x.classList.contains(c[i].errors.length ? 'bad' : 'ok')), sum: document.querySelector('#checks .cs').textContent, bad: c.filter(x => x.errors.length).length }; });
    check('8s H2: the sidebar shows every check, each with its state', rows.n > 8 && rows.shown === rows.n && rows.same, JSON.stringify(rows));
    check('8s H2: its summary says all is well, or how many fail', rows.sum === (rows.bad ? `${rows.bad} en défaut` : 'tout va bien'), rows.sum);
    const rev0 = await ev(() => decklab.store.topologyRevision);
    await page.waitForTimeout(1100);
    check('8s H2: the checks are a paint: the scene does not move while they refresh', (await ev(() => decklab.store.topologyRevision)) === rev0);
    // H3/H4: the presets of Q-17, applied at once, the one in force marked
    const click = id => ev(i => document.querySelector(`#side [data-preset="${i}"]`).click(), id);
    const pressed = () => ev(() => [...document.querySelectorAll('#side [data-preset][aria-pressed=true]')].map(b => b.dataset.preset).join());
    check('8s H3: nine presets, the v2\'s first (8v: Tuiles, Éventail, Tarot at the end)', (await ev(() => [...document.querySelectorAll('#side [data-preset]')].map(b => b.dataset.preset).join())) === 'gnosix,master,topbar,barAlways,stashPerApp,clickPanels,tiles,fan,tarot');
    await click('gnosix'); await page.waitForTimeout(300);
    check('8s H4: « Gnosix » puts the defaults back and is marked', (await ev(() => decklab.preset())) === 'gnosix' && (await pressed()) === 'gnosix');
    await click('master'); await page.waitForTimeout(400);
    check('8s H3: « Master »: the master layout, centred', await ev(() => decklab.wm.cfg.layout === 'master' && decklab.wm.cfg.orientation === 'center') && (await pressed()) === 'master');
    await click('topbar'); await page.waitForTimeout(500);
    check('8s H3: « Bar en haut »: the Bar on the top edge of every output, the rest the defaults', await ev(() => Object.values(decklab.scene().outputs).every(o => o.rail === 'top') && decklab.wm.cfg.layout === 'dwindle'));
    await shot('8s-topbar');
    await click('barAlways'); await page.waitForTimeout(500);
    check('8s H3: « Bar toujours là »: shown and reserving, the rail back on the left', await ev(() => decklab.prefs.barReveal === 'always' && decklab.scene().entities['bar.main'].reserves && decklab.scene().outputs.main.rail === 'left'));
    await click('stashPerApp'); await page.waitForTimeout(300);
    check('8s H3: « Cache par app »: one pile per app', await ev(() => decklab.prefs.stashForm === 'perApp' && decklab.prefs.barReveal === 'hover'));
    await click('clickPanels'); await page.waitForTimeout(300);
    check('8s H3: « Panneaux au clic »: a click opens a Bar panel', await ev(() => decklab.prefs.barPanelOpen === 'click' && decklab.prefs.stashForm === 'pile') && (await pressed()) === 'clickPanels');
    const kept1 = await ev(() => ({ lang: decklab.prefs.lang, rules: JSON.stringify(decklab.wm.rules), reg: JSON.stringify({ a: decklab.controls().reg.actions, b: decklab.controls().reg.binds }), outs: Object.keys(decklab.scene().outputs).join() }));
    check('8s H3: a preset keeps the language, the rules, the shortcut table, the outputs and « Ne pas déranger »', JSON.stringify(kept1) === JSON.stringify(kept0) && await ev(() => decklab.prefs.dnd === true));
    await ev(() => decklab.setPref('retileMs', 0)); await page.waitForTimeout(100);
    check('8s H4: a setting changed by hand: no preset is marked', (await ev(() => decklab.preset())) === null && (await pressed()) === '');
    check('8s: presets leave every check green', (await ev(() => decklab.checks().filter(c => c.errors.length).map(c => c.name))).length === 0);
    // H5: remembered, and a stored value that does not check is dropped
    await click('topbar'); await page.waitForTimeout(300);
    await ev(() => decklab.setPref('barHideMs', 900));
    const storage = await ev(() => JSON.stringify({ ...localStorage }));
    const ctx3 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx3.addInitScript(s => { const o = JSON.parse(s); for (const k in o) localStorage.setItem(k, o[k]); }, storage);
    const p3 = await ctx3.newPage(); await p3.goto(page.url()); await p3.waitForTimeout(700);
    const back = await p3.evaluate(() => ({ hide: decklab.prefs.barHideMs, rail: decklab.scene().outputs.main.rail, dnd: decklab.prefs.dnd }));
    await ctx3.close();
    check('8s H5: a new page of the lab finds its settings and the Bar\'s side', back.hide === 900 && back.rail === 'top' && back.dnd === true, JSON.stringify(back));
    const ctx4 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx4.addInitScript(() => localStorage.setItem('decklabv3.prefs', JSON.stringify({ prefs: { barReveal: 5, nope: 1, stashCap: 6, reducedMotion: 'sometimes' }, rails: { main: 'down' } })));
    const p4 = await ctx4.newPage(); await p4.goto(page.url()); await p4.waitForTimeout(700);
    const bad = await p4.evaluate(() => ({ reveal: decklab.prefs.barReveal, cap: decklab.prefs.stashCap, nope: 'nope' in decklab.prefs, rm: decklab.prefs.reducedMotion, rail: decklab.scene().outputs.main.rail, ok: decklab.checks().every(c => !c.errors.length) }));
    await ctx4.close();
    check('8s H5: a stored value that does not check is dropped, the others kept', bad.reveal === 'hover' && bad.cap === 6 && !bad.nope && bad.rm === 'system' && bad.rail === 'left' && bad.ok, JSON.stringify(bad));
    // H6: Réglages › Labo, the lab's alone, repeating no other page
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.lab"]').click()); await page.waitForTimeout(200);
    const lab = await ev(() => { const pg = document.querySelector('[data-entity="panel.main.settings"] .setpage');
      return { voice: pg.dataset.voice, cat: document.querySelector('[data-entity="panel.main.settings.nav.lab"]').closest('.cat').querySelector('h3').textContent,
        prefs: [...new Set([...pg.querySelectorAll('[data-pref]')].map(n => n.dataset.pref))].join(), json: pg.querySelector('pre.json')?.textContent === decklab.labJSON(),
        help: pg.querySelectorAll('.help dt').length, f6: pg.querySelector('.help').textContent.includes('F6'), reset: !!pg.querySelector('[data-labact=reset]'), copy: !!pg.querySelector('[data-labact=copy]') }; });
    check('8s H6: Réglages › Labo, under À propos, in the lab\'s voice', lab.voice === 'instrument' && lab.cat === 'À propos', JSON.stringify(lab));
    check('8s H6: it holds the settings of the lab alone (its Super and drawings, 9a; the simulated dictation publisher, 8x; the reduced motion) and repeats no other page', lab.prefs === 'labMod,guides,heat,graph,dictPublisher,reducedMotion', lab.prefs);
    check('8s H6: its JSON is the settings in force; reset and copy are there', lab.json && lab.reset && lab.copy);
    check('8s H8: its help says the v3\'s gestures, F6 included', lab.help === 6 && lab.f6);
    await shot('8s-lab');
    await ev(() => decklab.setPref('barReveal', 'always'));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.labreset"]').click()); await page.waitForTimeout(300);
    check('8s H6: « Réinitialiser les réglages »: the defaults, the language and « Ne pas déranger » kept', await ev(() => decklab.preset() === 'gnosix' && decklab.prefs.dnd === true && decklab.prefs.lang === 'fr'));
    check('8s H6: … and the JSON shown follows', await ev(() => document.querySelector('[data-entity="panel.main.settings"] pre.json').textContent === decklab.labJSON()));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.labcopy"]').click()); await page.waitForTimeout(300);
    check('8s H6: « Copier les réglages » says what happened', /Copié\.|Copie refusée/.test(await ev(() => document.querySelector('[data-entity="panel.main.settings"] [data-labcopied]').textContent)));
    // H7: « toujours » reduces the motion for the whole lab
    await ev(() => document.querySelector('[data-entity="panel.main.settings.reducedMotion.always"]').click()); await page.waitForTimeout(150);
    check('8s H7: « Mouvement réduit : toujours » reduces every motion', await ev(() => decklab.motionReduced() === true && decklab.prefs.reducedMotion === 'always'));
    check('8s H7: a preset keeps it', await ev(() => { decklab.applyPreset('master'); const ok = decklab.prefs.reducedMotion === 'always'; decklab.applyPreset('gnosix'); return ok; }));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.reducedMotion.system"]').click()); await page.waitForTimeout(150);
    check('8s H7: « Suivre le système » gives it back to the system', await ev(() => decklab.motionReduced() === false));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(200);
    // H9: F6 goes to the sidebar and back; its own keys hold there
    await ev(() => document.querySelector('[data-entity="card.main.1"]').focus());
    await page.keyboard.press('F6'); await page.waitForTimeout(80);
    check('8s H9: F6 goes to the sidebar', await ev(() => document.activeElement?.tagName === 'SUMMARY' && !!document.activeElement.closest('#side')));
    await page.keyboard.press('Tab'); await page.waitForTimeout(80);
    check('8s H9: Tab walks the sidebar (a preset)', await ev(() => document.activeElement?.dataset?.preset === 'gnosix'));
    await page.keyboard.press('Tab'); await page.keyboard.press('Enter'); await page.waitForTimeout(300);
    check('8s H9: Enter applies a preset from the keyboard', (await ev(() => decklab.preset())) === 'master');
    await page.keyboard.press('Escape'); await page.waitForTimeout(80);
    check('8s H9: Escape gives the shell back, where the keyboard was', await ev(() => document.activeElement?.dataset?.entity === 'card.main.1'));
    // English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(700);
    const en = await ev(() => ({ sum: document.querySelector('#checks summary span').textContent, top: document.querySelector('#side [data-preset=topbar] b').textContent, cs: document.querySelector('#checks .cs').textContent, row: document.querySelector('#checks .chk span').textContent }));
    check('8s H9: the sidebar in English', en.sum === 'Checks' && en.top === 'Top Bar' && en.cs === 'all good' && en.row === 'scene consistent', JSON.stringify(en));
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.lab"]').click()); await page.waitForTimeout(200);
    check('8s H9: Labo in English, its JSON untouched by the translation', await ev(() => document.querySelector('[data-entity="panel.main.settings"] .ptitle').textContent === 'Lab' && document.querySelector('[data-entity="panel.main.settings"] pre.json').textContent === decklab.labJSON()));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(200);
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    // back as it was before the section
    await ev(st => { decklab.applyLabState(st); decklab.setPref('dnd', false); }, st0); await page.waitForTimeout(400);
    check('8s: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0));
  }

  // ---- tranche 8o: macros, jokers and commands in the one table (the v2's, Q-16, O1–O9) ----
  {
    const reg = () => ev(() => decklab.controls().reg);
    const conf = () => ev(() => decklab.controls().conf);
    const rev = () => ev(() => decklab.controls().reg.rev);
    const titles = () => ev(() => decklab.notices().list.map(n => n.title));
    const joker = 'card.main.macro.focus-mode', winsBefore = await ev(() => Object.keys(decklab.wm.windows));
    const r0 = await reg();
    check('8o O1: two macros in the table, « Mode focus » on Super+F1', r0.actions['macro.focus-mode']?.kind === 'macro' && r0.actions['macro.morning']?.kind === 'macro'
      && r0.binds.some(b => b.action === 'macro.focus-mode' && b.key === 'F1' && b.mods.join() === 'SUPER'));
    check('8o O2: its Hyprland line is one exec, without a fallback', (await conf()).includes('bind = SUPER, F1, exec, gnosix-ctl action macro.focus-mode\n'));
    // O7: the joker in the hand, common, named
    check('8o O7: the joker is a common card of every hand', await ev(() => { const e = decklab.scene().entities; return e['card.main.macro.focus-mode']?.scope === 'common' && !!e['card.side.macro.focus-mode']; }));
    check('8o O7: it is named as a joker', await ev(j => document.querySelector(`[data-entity="${j}"]`).getAttribute('aria-label') === 'Mode focus, joker', joker));
    // O8: its sheet
    await page.locator(`[data-entity="${joker}"]`).click({ button: 'right' }); await page.waitForTimeout(350);
    const items = await ev(j => [...document.querySelectorAll(`[data-entity="sheet.${j}"] .mi`)].map(n => n.textContent.trim() + ':' + n.getAttribute('role')), joker);
    check('8o O8: the joker\'s sheet: play, edit, disarm; no join or launch', JSON.stringify(items) === '["Jouer le joker:menuitem","Modifier la macro…:menuitem","Désarmer partout:menuitem"]', JSON.stringify(items));
    await shot('8o-joker-sheet');
    await page.keyboard.press('Escape'); await page.waitForTimeout(250);
    // O3 + O8: a click plays it, step by step
    const ws0 = await ev(() => decklab.scene().outputs.main.ws.active), n0 = await ev(() => Object.keys(decklab.wm.windows).length);
    await ev(() => decklab.setPref('dnd', false));
    await page.locator(`[data-entity="${joker}"]`).click(); await page.waitForTimeout(120);
    check('8o O3: playing says so, « ★ Mode focus, 4 étapes »', await ev(() => decklab.notices().list[0]?.title === '★ Mode focus' && decklab.notices().list[0]?.body === '4 étapes'));
    check('8o O3: step by step (not all at once)', await ev(n => Object.keys(decklab.wm.windows).length < n + 2, n0));
    await page.waitForTimeout(900);
    const after = await ev(n => ({ ws: decklab.scene().outputs.main.ws.active, apps: Object.values(decklab.wm.windows).slice(n).map(w => w.app + '@' + w.ws), dnd: decklab.prefs.dnd }), n0);
    check('8o O3: the four steps ran: workspace 3, Terminal and Navigateur there, « Ne pas déranger »', after.ws === 3 && JSON.stringify(after.apps) === '["terminal@3","browser@3"]' && after.dnd === true, JSON.stringify(after));
    await live('8o: a macro played');
    await ev(() => decklab.setPref('dnd', false));
    // O8: dropped on the desktop of workspace 1: the workspace step is skipped, the windows open here
    await page.keyboard.press('Alt+1'); await page.waitForTimeout(200);
    const out = await ev(() => { const r = document.querySelector('[data-out="main"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height * 0.42 }; });
    const n1 = await ev(() => Object.keys(decklab.wm.windows).length);
    await grab(`[data-entity="${joker}"]`);
    await page.mouse.move(out.x, out.y, { steps: 15 }); await page.waitForTimeout(100);
    await page.mouse.up(); await page.waitForTimeout(60);
    check('8o O8: … the first window flies from the drop', await ev(() => decklab.flights().some(f => f.output === 'main' && !f.done)));
    await page.waitForTimeout(850);
    const dropped = await ev(n => ({ ws: decklab.scene().outputs.main.ws.active, apps: Object.values(decklab.wm.windows).slice(n).map(w => w.app + '@' + w.ws) }), n1);
    check('8o O8: dropped on the desktop, the macro plays here: no workspace step, its windows on this workspace', dropped.ws === 1 && JSON.stringify(dropped.apps) === '["terminal@1","browser@1"]', JSON.stringify(dropped));
    await ev(() => decklab.setPref('dnd', false));
    // O6: the table's shortcuts act in the lab: a launcher, a command, a macro
    const n2 = await ev(() => Object.keys(decklab.wm.windows).length);
    await page.keyboard.press('Alt+e'); await page.waitForTimeout(200);
    check('8o O6: Super+E (a launcher) opens Fichiers in the lab', await ev(n => Object.values(decklab.wm.windows).slice(n).some(w => w.app === 'files'), n2));
    await page.keyboard.press('Alt+Shift+p'); await page.waitForTimeout(200);
    check('8o O5/O6: Super+Shift+P (a command) is shown, not run: « $ grim … »', await ev(() => decklab.notices().list[0]?.title === 'Capture de zone' && decklab.notices().list[0]?.body.startsWith('$ grim')));
    await page.keyboard.press('Alt+F1'); await page.waitForTimeout(900);
    check('8o O6: Super+F1 plays « Mode focus »', (await titles()).includes('★ Mode focus') && await ev(() => decklab.scene().outputs.main.ws.active === 3));
    await ev(() => decklab.setPref('dnd', false));
    await page.keyboard.press('Alt+1'); await page.waitForTimeout(200);
    // O8: « Modifier la macro… » opens Contrôles on its name
    await ev(j => decklab.openSheet(j), joker); await page.waitForTimeout(300);
    await page.locator(`[data-entity="sheet.${joker}.editmacro"]`).click(); await page.waitForTimeout(450);
    check('8o O8: « Modifier la macro… » opens Réglages › Contrôles on the macro', await ev(() => decklab.scene().entities['panel.main.settings']?.page === 'controls'
      && document.activeElement?.dataset.entity === 'panel.main.settings.mac.macro.focus-mode.ctlname'));
    check('8o O8: … brought into view', await ev(() => { const f = document.activeElement, pg = f.closest('.setpage').getBoundingClientRect(), r = f.getBoundingClientRect(); return r.top >= pg.top && r.bottom <= pg.bottom; }));
    await shot('8o-controls-macros');
    // O4: rename: the table moves, the jokers follow (a paint)
    const log0 = await ev(() => decklab.store.log.length), rv0 = await rev();
    await page.keyboard.press('Control+a'); await page.keyboard.type('Concentration'); await page.keyboard.press('Tab'); await page.waitForTimeout(250);
    check('8o O4: a renamed macro: the table takes it (a new revision)', (await reg()).actions['macro.focus-mode'].name === 'Concentration' && (await rev()) > rv0);
    check('8o O4: … and its jokers are renamed, as a paint', await ev(() => decklab.scene().entities['card.main.macro.focus-mode'].label === 'Concentration' && decklab.scene().entities['card.side.macro.focus-mode'].label === 'Concentration')
      && await ev(n => !decklab.store.log.slice(n).some(x => x.topology && String(x.id || '').startsWith('card.')), log0));
    // O4: a step added, a step removed
    await ev(() => { const s = document.querySelector('[data-entity="panel.main.settings.mac.macro.morning.add"]'); s.value = 'cmd.colorpick'; s.dispatchEvent(new Event('change', { bubbles: true })); });
    await page.waitForTimeout(250);
    check('8o O4: a step added at the end', JSON.stringify((await reg()).actions['macro.morning'].steps) === '["wm.ws.1","launch.browser","launch.files","cmd.colorpick"]');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.macro.morning.s0"]').click()); await page.waitForTimeout(250);
    check('8o O4: a step removed', JSON.stringify((await reg()).actions['macro.morning'].steps) === '["launch.browser","launch.files","cmd.colorpick"]');
    check('8o O4: no macro is offered as a step (O2)', await ev(() => ![...document.querySelectorAll('[data-entity="panel.main.settings.mac.macro.morning.add"] option')].some(o => o.value.startsWith('macro.'))));
    // O4 + O7: a new macro, its joker armed, then deleted
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.new"]').click()); await page.waitForTimeout(300);
    check('8o O4: « Nouvelle macro » adds one, its name field focused', (await reg()).actions['macro.m1']?.name === 'Macro 1' && await ev(() => document.activeElement?.dataset.entity === 'panel.main.settings.mac.macro.m1.ctlname'));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.macro.m1.joker"]').click()); await page.waitForTimeout(300);
    check('8o O7: « Joker dans le Deck » arms it in the common hand', await ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.macro === 'macro.m1' && e.scope === 'common').length === Object.keys(decklab.scene().outputs).length)
      && await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.macro.m1.joker"]').getAttribute('aria-checked') === 'true'));
    await live('8o: a new joker');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.macro.m1.del"]').click()); await page.waitForTimeout(300);
    check('8o O9: a deleted macro leaves the table and every hand', !(await reg()).actions['macro.m1'] && await ev(() => !Object.values(decklab.scene().entities).some(e => e.macro === 'macro.m1')));
    // O5: a command's line changes its fallback in the block; run: a known program opens its app
    await ev(() => { const i = document.querySelector('[data-entity="panel.main.settings.cmd.cmd.colorpick.ctlcmd"]'); i.value = 'kitty --hold'; i.dispatchEvent(new Event('change', { bubbles: true })); });
    await page.waitForTimeout(250);
    check('8o O5: a changed command changes its fallback in the signed block', (await conf()).includes('gnosix-ctl action cmd.colorpick || kitty --hold') && await ev(() => decklab.checks().every(r => r.name !== 'table des raccourcis cohérente' || !r.errors.length)));
    const n3 = await ev(() => Object.keys(decklab.wm.windows).length);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.cmd.cmd.colorpick.run"]').click()); await page.waitForTimeout(250);
    check('8o O5: a known program opens its app', await ev(n => Object.values(decklab.wm.windows).slice(n).some(w => w.app === 'terminal'), n3));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.cmd.new"]').click()); await page.waitForTimeout(300);
    check('8o O5: « Nouvelle commande » adds one', (await reg()).actions['cmd.c1']?.kind === 'command');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.cmd.cmd.c1.run"]').click()); await page.waitForTimeout(250);
    check('8o O5: an unknown program is shown, not run', await ev(() => decklab.notices().list[0]?.body === '$ notify-send "Gnosix" "bonjour"'));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.cmd.cmd.c1.del"]').click()); await page.waitForTimeout(300);
    check('8o O9: a deleted command leaves the table', !(await reg()).actions['cmd.c1']);
    await ev(() => { const i = document.querySelector('[data-entity="panel.main.settings.cmd.launch.files.ctlcmd"]'); i.value = 'nautilus'; i.dispatchEvent(new Event('change', { bubbles: true })); });
    await page.waitForTimeout(250);
    check('8o O5: a launcher\'s command is editable, its fallback follows', (await conf()).includes('gnosix-ctl action launch.files || nautilus'));
    // the table's search (the v2's): a name, an action id or keys
    const shownRows = () => ev(() => [...document.querySelectorAll('[data-entity="panel.main.settings"] .srow.kb')].filter(r => !r.hidden).length);
    const all = await shownRows();
    await page.locator('[data-entity="panel.main.settings.ctlfilter"]').fill('espace 3'); await page.waitForTimeout(150);
    check('8o: the table\'s search keeps the rows that match (a name)', (await shownRows()) === 2 && await ev(() => [...document.querySelectorAll('.kgroup')].filter(g => !g.hidden).length === 1), String(await shownRows()));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.ctlfilter"]').scrollIntoView({ block: 'start' })); await shot('8o-controls-search');
    await page.locator('[data-entity="panel.main.settings.ctlfilter"]').fill('F1'); await page.waitForTimeout(150);
    check('8o: … keys', (await shownRows()) === 1);
    await page.locator('[data-entity="panel.main.settings.ctlfilter"]').fill('zzz'); await page.waitForTimeout(150);
    check('8o: … and says when nothing matches', (await shownRows()) === 0 && await ev(() => !document.querySelector('[data-ctlnone]').hidden));
    await page.locator('[data-entity="panel.main.settings.ctlfilter"]').fill(''); await page.waitForTimeout(150);
    check('8o: an empty search shows the whole table', (await shownRows()) === all && all > 60, String(all));
    // O9: English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    check('8o O9: the macros section is English', await ev(() => /New macro/.test(document.querySelector('[data-entity="panel.main.settings"]').textContent) && /Joker in the Deck/.test(document.querySelector('[data-entity="panel.main.settings"]').textContent)));
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await live('8o: the controls edited');
    await shot('8o-controls-commands');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    // the lab's table back to its origin for what follows
    await ev(keep => { decklab.setPref('dnd', false); for (const id of Object.keys(decklab.wm.windows)) if (!keep.includes(id)) decklab.closeWindow(id); }, winsBefore);
    await ev(() => decklab.ctlReset());
    check('8o: the table is back to its origin', (await reg()).actions['macro.focus-mode'].name === 'Mode focus' && await ev(() => decklab.scene().entities['card.main.macro.focus-mode']?.label === 'Mode focus'));
  }

  // ---- tranche 8u: the AppStack's « ★ Jokers » rubric (the v2's, Q-19, K1–K8) ----
  {
    const AS = 'appstack.main', JT = `${AS}.app.joker.macro.focus-mode`, JM = `${AS}.app.joker.macro.morning`;
    const winsAt = await ev(() => Object.keys(decklab.wm.windows));
    const stateOf = () => ev(id => decklab.scene().entities[id]?.state, AS);
    const active = () => ev(() => document.activeElement?.dataset?.entity || null);
    const tiles = () => ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .astile`)].map(n => n.dataset.app), AS);
    const railOf = () => ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .asrail [data-cat]`)].map(n => [n.dataset.cat, n.textContent.trim(), n.classList.contains('empty')]), AS);
    const jokersIn = out => ev(o => Object.values(decklab.scene().entities).filter(e => e.kind === 'card' && e.output === o && e.macro).map(e => e.macro).sort(), out);
    const jokerCard = (m, out = 'main') => ev(([mm, o]) => Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.output === o && e.macro === mm)?.id || null, [m, out]);
    // opened with its last search forgotten (the AppStack keeps it per output)
    const openStack = async () => { await page.mouse.move(700, 300); await page.keyboard.press('Control+Space'); await page.waitForTimeout(350); await page.locator(`[data-entity="${AS}.q"]`).fill(''); await page.waitForTimeout(150); };
    await ev(() => decklab.setPref('dnd', false));
    await page.keyboard.press('Alt+1'); await page.waitForTimeout(200);
    await openStack();
    // K1: the rubric, last, always; « Tout » holds no joker
    const r0 = await railOf();
    check('8u K1: « ★ Jokers » is the rail\'s last rubric', r0.at(-1)[0] === 'jokers' && r0.at(-1)[1] === '★Jokers' && !r0.at(-1)[2], JSON.stringify(r0));
    check('8u K1: « Tout » lists no joker', !(await tiles()).some(a => a.startsWith('joker:')));
    // K2: the macros, in table order, named, with their face
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(250);
    check('8u K2: the rubric lists the macros in the table\'s order', JSON.stringify(await tiles()) === '["joker:macro.focus-mode","joker:macro.morning"]', JSON.stringify(await tiles()));
    check('8u K2/K7: a tile is named by its macro, « joker », and armed when it is', await ev(([a, b]) => document.querySelector(`[data-entity="${a}"]`).getAttribute('aria-label') === 'Mode focus, joker, armée'
      && document.querySelector(`[data-entity="${b}"]`).getAttribute('aria-label') === 'Matin, joker' && !!document.querySelector(`[data-entity="${a}"] .mk.armed`) && !document.querySelector(`[data-entity="${b}"] .mk.armed`), [JT, JM]));
    check('8u K2: no letter heading; the face is the joker\'s (its pink)', await ev(([id, t]) => !document.querySelector(`[data-entity="${id}"] .assec h3`)
      && getComputedStyle(document.querySelector(`[data-entity="${t}"] .face`)).getPropertyValue('--app').trim().toLowerCase() === decklab.tokens['app-joker'].toLowerCase(), [AS, JT]));
    await shot('8u-jokers');
    // K3: searched by name, counted; another mode finds none
    await page.locator(`[data-entity="${AS}.q"]`).fill('mat'); await page.waitForTimeout(200);
    check('8u K3: searched by name, counted on the rail', JSON.stringify(await tiles()) === '["joker:macro.morning"]' && (await railOf()).at(-1)[1] === '★Jokers1', JSON.stringify([await tiles(), (await railOf()).at(-1)]));
    await page.locator(`[data-entity="${AS}.q"]`).fill('@e mat'); await page.waitForTimeout(200);
    check('8u K3: in another mode a joker matches nothing', (await tiles()).length === 0 && (await railOf()).at(-1)[2]);
    await page.locator(`[data-entity="${AS}.q"]`).fill(''); await page.waitForTimeout(200);
    // K5: the actions of a joker tile
    await page.locator(`[data-entity="${JM}"]`).click({ button: 'right' }); await page.waitForTimeout(250);
    const acts = await ev(id => [...document.querySelectorAll(`[data-entity="${id}"] .asact [data-act]`)].map(n => n.dataset.act), AS);
    check('8u K5: a joker\'s actions: play, arm (everywhere, here), edit its macro', JSON.stringify(acts) === '["play","arm","armlocal","editmacro"]', JSON.stringify(acts));
    await shot('8u-joker-actions');
    // K5: arm everywhere: the common hand of every output
    await page.locator(`[data-entity="${AS}.act.arm"]`).click(); await page.waitForTimeout(300);
    check('8u K5: « Armer partout » arms the joker in every hand', JSON.stringify(await jokersIn('main')) === '["macro.focus-mode","macro.morning"]'
      && JSON.stringify(await jokersIn('side')) === '["macro.focus-mode","macro.morning"]'
      && await ev(id => decklab.scene().entities[id]?.scope === 'common' && decklab.scene().entities[id]?.label === 'Matin', await jokerCard('macro.morning')), JSON.stringify([await jokersIn('main'), await jokersIn('side')]));
    check('8u K5: … the notice names the macro', await ev(() => decklab.notices().list[0]?.title === 'Matin' && decklab.notices().list[0]?.body === 'Armée partout'));
    check('8u K5: the keyboard goes to the first action, now « Désarmer partout »', (await active()) === `${AS}.act.play` && await ev(id => !!document.querySelector(`[data-entity="${id}.act.disarm"]`), AS));
    await page.locator(`[data-entity="${AS}.act.disarm"]`).click(); await page.waitForTimeout(300);
    check('8u K5: « Désarmer partout » takes it out of every hand', JSON.stringify(await jokersIn('main')) === '["macro.focus-mode"]' && await ev(() => decklab.notices().list[0]?.title === 'Matin'));
    await page.keyboard.press('Escape'); await page.waitForTimeout(150);
    // K6: carried into the hand, it arms there
    const hand = await ev(() => { const r = document.querySelector('[data-entity="card.main.1"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await grab(`[data-entity="${JM}"] .face`);
    await page.mouse.move(hand.x, hand.y, { steps: 15 }); await page.waitForTimeout(150);
    await page.mouse.up(); await page.waitForTimeout(400);
    check('8u K6: a joker tile dropped in the hand arms it there', JSON.stringify(await jokersIn('main')) === '["macro.focus-mode","macro.morning"]');
    // K6: a hand joker dropped on the AppStack is disarmed, the notice names it
    if (!(await ev(id => !!decklab.scene().entities[id], AS))) await openStack();
    const asBox = await ev(id => { const r = document.querySelector(`[data-entity="${id}"] .asgrid`).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; }, AS);
    await grab(`[data-entity="${await jokerCard('macro.morning')}"]`);
    await page.mouse.move(asBox.x, asBox.y, { steps: 15 }); await page.waitForTimeout(150);
    await page.mouse.up(); await page.waitForTimeout(400);
    check('8u K6: a hand joker dropped on the AppStack is disarmed; the notice names its macro', JSON.stringify(await jokersIn('main')) === '["macro.focus-mode"]'
      && await ev(() => decklab.notices().list[0]?.title === 'Matin'), JSON.stringify(await ev(() => decklab.notices().list[0])));
    // K4: a click plays the macro; the AppStack closes as after a launch
    if (!(await ev(id => !!decklab.scene().entities[id], AS))) await openStack();
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(200);
    const n0 = await ev(() => Object.keys(decklab.wm.windows).length);
    await page.locator(`[data-entity="${JM}"]`).click(); await page.waitForTimeout(900);
    const played = await ev(n => ({ ws: decklab.scene().outputs.main.ws.active, apps: Object.values(decklab.wm.windows).slice(n).map(w => w.app + '@' + w.ws), head: decklab.notices().list.map(x => x.title) }), n0);
    check('8u K4: a click on a joker tile plays its macro (« ★ Matin »: workspace 1, Navigateur, Fichiers)', played.head.includes('★ Matin') && JSON.stringify(played.apps) === '["browser@1","files@1"]', JSON.stringify(played));
    check('8u K4: … and the AppStack closes, as after a launch', !(await ev(id => !!decklab.scene().entities[id], AS)));
    // K6: dropped on the desktop, it plays there (the workspace step skipped)
    await page.keyboard.press('Alt+2'); await page.waitForTimeout(200);
    await openStack();
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(200);
    const n1 = await ev(() => Object.keys(decklab.wm.windows).length);
    const desk = await ev(() => { const r = document.querySelector('[data-out="main"]').getBoundingClientRect(); return { x: r.left + r.width * 0.75, y: r.top + r.height * 0.3 }; });
    await grab(`[data-entity="${JM}"] .face`);
    await page.mouse.move(desk.x, desk.y, { steps: 15 }); await page.waitForTimeout(100);
    await page.mouse.up(); await page.waitForTimeout(900);
    const dropped = await ev(n => ({ ws: decklab.scene().outputs.main.ws.active, apps: Object.values(decklab.wm.windows).slice(n).map(w => w.app + '@' + w.ws) }), n1);
    check('8u K6: dropped on the desktop, the macro plays there (workspace 2 kept)', dropped.ws === 2 && JSON.stringify(dropped.apps) === '["browser@2","files@2"]', JSON.stringify(dropped));
    // K4 by the keyboard: Enter in the field on the first result
    await openStack();
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(150);
    await page.locator(`[data-entity="${AS}.q"]`).fill('focus'); await page.waitForTimeout(150);
    await page.keyboard.press('Enter'); await page.waitForTimeout(150);
    check('8u K4: Enter in the field plays the first joker found', await ev(() => decklab.notices().list.some(x => x.title === '★ Mode focus')));
    await page.waitForTimeout(800);
    await ev(() => decklab.setPref('dnd', false));
    await page.keyboard.press('Alt+1'); await page.waitForTimeout(200);
    // K5: « Modifier la macro… » gives way to the Réglages, on the macro
    await openStack();
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(150);
    await page.locator(`[data-entity="${JM}"]`).click({ button: 'right' }); await page.waitForTimeout(200);
    await page.locator(`[data-entity="${AS}.act.editmacro"]`).click(); await page.waitForTimeout(450);
    check('8u K5: « Modifier la macro… » closes the AppStack and opens Contrôles on the macro', !(await ev(id => !!decklab.scene().entities[id], AS))
      && await ev(() => decklab.scene().entities['panel.main.settings']?.page === 'controls' && document.activeElement?.dataset.entity === 'panel.main.settings.mac.macro.morning.ctlname'));
    // K8: the table decides: renamed, the tile follows; a new macro enters; deleted, it leaves
    await page.keyboard.press('Control+a'); await page.keyboard.type('Aube'); await page.keyboard.press('Tab'); await page.waitForTimeout(250);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.new"]').click()); await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await openStack();
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(200);
    check('8u K8: a renamed macro renames its tile; a new one enters', JSON.stringify(await tiles()) === '["joker:macro.focus-mode","joker:macro.morning","joker:macro.m1"]'
      && await ev(t => document.querySelector(`[data-entity="${t}"] .an`).textContent === 'Aube', JM), JSON.stringify(await tiles()));
    // K7: the keyboard: Tab to the rail, End reaches the rubric, Right into its tiles
    await page.locator(`[data-entity="${AS}.cat.all"]`).focus(); await page.keyboard.press('End'); await page.waitForTimeout(150);
    check('8u K7: End in the rail reaches « ★ Jokers »', (await stateOf()).cat === 'jokers' && (await active()) === `${AS}.cat.jokers`);
    await page.keyboard.press('ArrowRight'); await page.waitForTimeout(100);
    check('8u K7: Right goes into its tiles', (await active()) === JT, String(await active()));
    // K7: English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    check('8u K7: English: the rubric and its actions', await ev(id => document.querySelector(`[data-entity="${id}.cat.jokers"]`).textContent.trim() === '★Jokers', AS));
    await page.locator(`[data-entity="${JT}"]`).click({ button: 'right' }); await page.waitForTimeout(200);
    check('8u K7: … « Play the joker »', await ev(id => /Play the joker/.test(document.querySelector(`[data-entity="${id}"] .asact`).textContent), AS));
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await live('8u: the jokers rubric');
    // K1: with no macro, the rubric stays, marked empty, and says where one is made
    await page.keyboard.press('Escape'); await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    const settingsCard = await ev(() => Object.values(decklab.scene().entities).find(e => (e.kind === 'deckmodule' || e.kind === 'module') && e.module === 'settings' && e.output === 'main').id);
    const controlsPage = async () => { await ev(c => decklab.openSettings(c), settingsCard); await ev(() => decklab.store.dispatch({ type: 'entity.set', id: 'panel.main.settings', patch: { page: 'controls' } })); await page.waitForTimeout(400); };
    await controlsPage();
    for (const id of ['macro.focus-mode', 'macro.morning', 'macro.m1']) { await ev(i => document.querySelector(`[data-entity="panel.main.settings.mac.${i}.del"]`)?.click(), id); await page.waitForTimeout(250); }
    check('8u K1: (the table has no macro left)', await ev(() => Object.values(decklab.controls().reg.actions).every(a => a.kind !== 'macro')));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await openStack();
    await page.locator(`[data-entity="${AS}.cat.jokers"]`).click(); await page.waitForTimeout(200);
    check('8u K1: with no macro the rubric stays, marked empty, and says where one is made', (await railOf()).at(-1)[2] && (await tiles()).length === 0
      && await ev(id => /Réglages › Contrôles › Macros en crée une/.test(document.querySelector(`[data-entity="${id}"] .asgrid`).textContent), AS));
    await shot('8u-jokers-empty');
    await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    // the lab back to its origin: the table, the joker of « Mode focus » (last of the common hand)
    await ev(keep => { decklab.setPref('dnd', false); for (const id of Object.keys(decklab.wm.windows)) if (!keep.includes(id)) decklab.closeWindow(id); }, winsAt);
    await ev(() => decklab.ctlReset());
    await controlsPage();
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.macro.focus-mode.joker"]').click()); await page.waitForTimeout(250);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await page.keyboard.press('Alt+1'); await page.waitForTimeout(200);
    check('8u: the table and the hand are back to their origin', await ev(() => decklab.controls().reg.actions['macro.morning'].name === 'Matin' && decklab.scene().entities[Object.keys(decklab.scene().entities).find(k => decklab.scene().entities[k].macro === 'macro.focus-mode' && decklab.scene().entities[k].output === 'main')]?.scope === 'common'
      && !Object.values(decklab.scene().entities).some(e => e.macro === 'macro.morning') && !decklab.scene().entities['appstack.main']));
  }
  // ---- tranche 8v: the Deck's card forms and the fan (the v2's, Q-20, V1–V10) ----
  {
    const st0 = await ev(() => decklab.labState());
    // each Deck item of main: its kind, its box, its rotation (the Deck is on the bottom side: no side rotation)
    const deck = () => ev(() => [...document.querySelectorAll('[data-out="main"] .deck > [data-entity]')].map(n => {
      const e = decklab.scene().entities[n.dataset.entity], m = /rotate\(([-\d.e]+)deg\)/.exec(n.style.transform), t = /translate\(([-\d.e]+)px, ([-\d.e]+)px\)/.exec(n.style.transform);
      return { id: n.dataset.entity, kind: e?.kind, tok: n.classList.contains('token'), w: parseFloat(n.style.width), h: parseFloat(n.style.height), rot: m ? +m[1] : 0, x: t ? +t[1] : 0, y: t ? +t[2] + parseFloat(n.style.height) / 2 : 0 };
    }).filter(c => c.kind).sort((a, b) => a.x - b.x));
    // (the modules are round tokens by default, Q-33: the cards' size is the others')
    const cardsOf = d => d.filter(c => !c.tok);
    const set = p => ev(p => { for (const [k, v] of Object.entries(p)) decklab.setPref(k, v); }, p);
    const green = () => ev(() => decklab.checks().filter(c => c.errors.length).map(c => c.name + ': ' + c.errors.join(';')));
    await page.mouse.move(700, 200);
    await ev(() => decklab.applyPreset('gnosix')); await page.waitForTimeout(500);
    // V1: a row by default: nothing tilts, nothing is lifted
    const d0 = await deck();
    check('8v V1: by default the Deck is a straight row (Q-20)', d0.length > 5 && d0.every(c => Math.abs(c.rot) < 1e-6) && new Set(cardsOf(d0).map(c => Math.round(c.y))).size === 1, JSON.stringify(d0.map(c => [c.rot, Math.round(c.y)])));
    check('8v V2: … of the v3\'s cards, 48 × 67', cardsOf(d0).every(c => Math.round(c.w) === 48 && Math.round(c.h) === 67));
    check('P8: by default the modules are round tokens, 32 px (v2 0.66 of the card, Q-33)', d0.filter(c => c.tok).length === 3 && d0.filter(c => c.tok).every(c => Math.round(c.w) === 32 && Math.round(c.h) === 32), JSON.stringify(d0.filter(c => c.tok)));
    // V1: the fan takes the hand only
    await set({ composition: 'fan' }); await page.waitForTimeout(700);
    const d1 = await deck(), hand = d1.filter(c => c.kind === 'card'), rest = d1.filter(c => c.kind !== 'card');
    check('8v V1: « Éventail » tilts the hand, symmetric, its centre lifted', Math.abs(hand[0].rot + hand.at(-1).rot) < 0.01 && Math.abs(hand[0].rot) > 3 && Math.min(...hand.map(c => c.y)) < hand[0].y - 3, JSON.stringify(hand.map(c => [c.rot.toFixed(2), Math.round(c.y)])));
    check('8v V1: … the module cards and the cache stay straight', rest.length >= 3 && rest.every(c => Math.abs(c.rot) < 1e-6));
    check('8v V6: the fan leaves every check green', (await green()).length === 0, JSON.stringify(await green()));
    await shot('8v-fan');
    // V2/V3/V6: each form, each face, both compositions: the sizes, the faces, the checks
    const bad = [];
    for (const form of ['tile', 'playing', 'tarot']) for (const face of ['ivory', 'dark']) for (const composition of ['row', 'fan']) {
      await set({ cardForm: form, cardFace: face, composition }); await page.waitForTimeout(450);
      const d = await deck(), want = form === 'tile' ? [48, 48] : form === 'tarot' ? [48, 84] : [48, 67];
      if (!cardsOf(d).every(c => Math.round(c.w) === want[0] && Math.round(c.h) === want[1])) bad.push(`${form}/${face}/${composition}: size`);
      const g = await green(); if (g.length) bad.push(`${form}/${face}/${composition}: ${g.join(' | ')}`);
    }
    check('8v V2/V6: every form × face × composition has its size, and every check stays green', !bad.length, bad.join(' ; '));
    // V3: the faces
    await set({ cardForm: 'playing', cardFace: 'ivory', composition: 'row' }); await page.waitForTimeout(400);
    const faces = () => ev(() => { const f = document.querySelector('[data-out="main"] .deck [data-entity="card.main.1"]'), jid = Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.output === 'main' && e.macro)?.id, j = jid && document.querySelector(`[data-out="main"] .deck [data-entity="${jid}"]`);
      const vis = n => n && getComputedStyle(n).display !== 'none';
      return { corners: [...f.querySelectorAll('.idx')].filter(vis).map(n => n.textContent).join(), red: [...document.querySelectorAll('[data-out="main"] .deck .idx.red')].length,
        jokerCorners: j ? j.querySelectorAll('.idx').length : -1, bg: getComputedStyle(f).backgroundColor, pip: getComputedStyle(f.querySelector('.pip')).backgroundColor,
        nm: vis(f.querySelector('.nm')), label: f.getAttribute('aria-label') }; });
    const fp = await faces();
    check('8v V3: a card carries its corners, its initial and its suit (Fichiers: F ♣); a name shown takes its foot', fp.corners === (fp.nm ? 'F♣' : 'F♣,F♣'), JSON.stringify(fp));
    check('8v V3: the red suits are red (♦ Internet, ♥ Multimédia); a joker has no corners', fp.red >= 4 && fp.jokerCorners === 0, JSON.stringify(fp));
    const label0 = fp.label;
    await set({ cardForm: 'tile' }); await page.waitForTimeout(400);
    const ft = await faces();
    check('8v V3: a tile: no corners, no name, a dark square, the icon in the app\'s colour', ft.corners === '' && !ft.nm && ft.bg !== fp.bg && /rgba\(0, 0, 0, 0\)|transparent/.test(ft.pip), JSON.stringify(ft));
    await shot('8v-tile');
    // V6: the card carried keeps its form and face (its corners inside it)
    const p4 = await grab('[data-entity="card.main.4"]');
    await page.mouse.move(p4.x + 30, p4.y - 140, { steps: 5 }); await page.waitForTimeout(150);
    const held = await ev(() => { const h = document.querySelector('.held'), d = document.querySelector('[data-out="main"] .deck [data-entity="card.main.4"]');
      return h && { form: h.dataset.form, same: getComputedStyle(h).backgroundColor === getComputedStyle(d).backgroundColor, corners: [...h.querySelectorAll('.idx')].filter(n => getComputedStyle(n).display !== 'none').length }; });
    await page.mouse.move(p4.x, p4.y, { steps: 5 }); await page.mouse.up(); await page.waitForTimeout(200);
    await page.mouse.move(700, 200, { steps: 4 }); await page.waitForTimeout(500);
    check('8v V6: a carried tile is still a tile (form, face, no corners)', held && held.form === 'tile' && held.same && held.corners === 0, JSON.stringify(held));
    await set({ cardForm: 'tarot', cardSize: 44 }); await page.waitForTimeout(500);
    const fta = await ev(() => { const f = document.querySelector('[data-out="main"] .deck [data-entity="card.main.1"]'); const nm = f.querySelector('.nm');
      return { corners: [...f.querySelectorAll('.idx')].filter(n => getComputedStyle(n).display !== 'none').length, nm: getComputedStyle(nm).display !== 'none', text: nm.textContent, fits: nm.getBoundingClientRect().width <= f.getBoundingClientRect().width + 0.5 }; });
    check('8v V3: a tarot card: one corner, its name across its foot, never cut', fta.corners === 1 && fta.nm && fta.fits, JSON.stringify(fta));
    await set({ cardForm: 'playing', cardSize: 48, cardFace: 'dark' }); await page.waitForTimeout(400);
    const fd = await faces();
    const p5 = await grab('[data-entity="card.main.4"]');
    await page.mouse.move(p5.x + 30, p5.y - 140, { steps: 5 }); await page.waitForTimeout(150);
    const held2 = await ev(() => { const h = document.querySelector('.held'), d = document.querySelector('[data-out="main"] .deck [data-entity="card.main.4"]');
      return h && { same: getComputedStyle(h).backgroundColor === getComputedStyle(d).backgroundColor, corners: [...h.querySelectorAll('.idx')].filter(n => getComputedStyle(n).display !== 'none' && getComputedStyle(n).position === 'absolute').length }; });
    await page.mouse.move(p5.x, p5.y, { steps: 5 }); await page.mouse.up(); await page.waitForTimeout(200);
    await page.mouse.move(700, 200, { steps: 4 }); await page.waitForTimeout(500);
    check('8v V6: a carried dark card keeps its face and its two corners, in place', held2 && held2.same && held2.corners === 2, JSON.stringify(held2));
    check('8v V4: « Sombre »: a dark face, its corners kept', fd.bg !== fp.bg && fd.corners === fp.corners, JSON.stringify(fd));
    check('8v V9: the cards\' accessible names do not change with their form', fd.label === label0 && ft.label === label0, JSON.stringify([label0, ft.label, fd.label]));
    await shot('8v-dark');
    // V2/V5: the size and the wave's magnification
    await set({ cardFace: 'ivory', cardSize: 64 }); await page.waitForTimeout(450);
    check('8v V2: the size sets every card (64 × 90)', cardsOf(await deck()).every(c => Math.round(c.w) === 64 && Math.round(c.h) === 90) && (await green()).length === 0);
    await set({ cardSize: 48, magnify: 2 }); await page.waitForTimeout(300);
    const c1 = await ev(() => { const r = document.querySelector('[data-out="main"] .deck [data-entity="card.main.3"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await page.mouse.move(c1.x, c1.y, { steps: 4 }); await page.waitForTimeout(700);
    const hw = await ev(() => parseFloat(document.querySelector('[data-out="main"] .deck [data-entity="card.main.3"]').style.width));
    check('8v V5: the wave magnifies by the setting (×2 at the pointer)', Math.abs(hw - 96) < 3, String(hw));
    await page.mouse.move(700, 200); await page.waitForTimeout(500);
    // V9: Réglages › Deck acts
    await set({ magnify: 1.5 });
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.deck"]').click()); await page.waitForTimeout(250);
    const pg = () => ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage');
      return { prefs: [...new Set([...p.querySelectorAll('[data-pref]')].map(n => n.dataset.pref))].join(), faceOff: p.querySelector('[data-entity="panel.main.settings.cardFace.dark"]').getAttribute('aria-disabled') === 'true' || p.querySelector('[data-entity="panel.main.settings.cardFace.dark"]').disabled,
        arcOff: p.querySelector('[data-entity="panel.main.settings.fanArc"]').disabled, waits: p.querySelector('.building small')?.textContent || '' }; });
    const p0 = await pg();
    check('8v V9: Réglages › Deck holds the form, face, size, magnification and the composition with its fan', p0.prefs.includes('cardForm,cardFace,cardSize,magnify') && p0.prefs.includes('composition,fanArc,fanRot,fanLift'), p0.prefs);
    // (the port campaign made the Deck's edge a setting: « Attend » no longer names it, nor the cards' form)
    check('8v V5: in a row the fan\'s settings are greyed; the Deck page waits for nothing (all ported)', p0.arcOff && p0.waits === '', JSON.stringify(p0));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.cardForm.tile"]').click()); await page.waitForTimeout(300);
    check('8v V4/V9: a click on « Tuile » sets it; the face is then greyed', await ev(() => decklab.prefs.cardForm === 'tile') && (await pg()).faceOff);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.composition.fan"]').click()); await page.waitForTimeout(300);
    check('8v V5/V9: « Éventail » sets it; its settings come alive', await ev(() => decklab.prefs.composition === 'fan') && !(await pg()).arcOff);
    await shot('8v-settings');
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(400);
    check('8v V9: the page is English', await ev(() => { const t = document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent; return /Card form/.test(t) && /Composition of the hand/.test(t) && /Tile/.test(t) && /Fan arc/.test(t) && !/Forme des cartes/.test(t); }));
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    // V7: the presets
    for (const [id, want] of [['tiles', { cardForm: 'tile', composition: 'row' }], ['fan', { composition: 'fan', fanArc: 0.7, fanRot: 10, fanLift: 14, cardForm: 'playing' }], ['tarot', { cardForm: 'tarot', cardSize: 44, composition: 'fan', fanArc: 0.5, fanRot: 6, magnify: 1.35 }], ['topbar', { cardFace: 'dark', cardForm: 'playing' }]]) {
      await ev(i => document.querySelector(`#side [data-preset="${i}"]`).click(), id); await page.waitForTimeout(500);
      const got = await ev(keys => Object.fromEntries(keys.map(k => [k, decklab.prefs[k]])), Object.keys(want));
      check(`8v V7: the preset « ${id} » sets ${Object.keys(want).join(', ')}, and is marked`, JSON.stringify(got) === JSON.stringify(want) && (await ev(() => decklab.preset())) === id && (await green()).length === 0, JSON.stringify(got));
      if (id === 'tarot') await shot('8v-tarot');
    }
    // V8: kept, and shown in the lab's JSON
    check('8v V8: the card settings are kept and in the lab\'s JSON', await ev(() => { const s = JSON.parse(localStorage.getItem('decklabv3.prefs')).prefs, j = JSON.parse(decklab.labJSON()); return s.cardFace === 'dark' && (j.prefs || j).cardFace === 'dark'; }));
    // V6: a flight from a tarot card leaves at its size
    await ev(() => decklab.applyPreset('tarot')); await page.waitForTimeout(500);
    await live('8v: the Deck as Tarot');
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(1200);
    const st1 = await ev(() => decklab.labState()), d9 = await deck();
    check('8v: the lab is back as it was (a row of 48 × 67 cards)', JSON.stringify(st1) === JSON.stringify(st0) && cardsOf(d9).every(c => Math.abs(c.rot) < 0.01 && Math.round(c.h) === 67),
      JSON.stringify({ diff: Object.keys(st0.prefs).filter(k => JSON.stringify(st0.prefs[k]) !== JSON.stringify(st1.prefs[k])), wm: JSON.stringify(st0.wm) === JSON.stringify(st1.wm), rails: JSON.stringify(st0.rails) + JSON.stringify(st1.rails), d: cardsOf(d9).filter(c => Math.abs(c.rot) >= 0.01 || Math.round(c.h) !== 67).map(c => c.id) }));
  }
  // ---- tranche 8w: a filled field keeps the keyboard; the surfaces at the grab (the v2's, W1–W5) ----
  {
    const st0 = await ev(() => decklab.labState()), scope0 = await ev(() => decklab.prefs.cursorScope);
    const open = id => ev(i => !!decklab.scene().entities[i], id);
    const active = () => ev(() => document.activeElement?.dataset?.entity || null);
    await ev(() => decklab.applyPreset('gnosix')); await page.waitForTimeout(400);
    // W2: the setting, on by default, in Comportement
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.behaviour"]').click()); await page.waitForTimeout(250);
    check('8w W2: Réglages › Comportement: « Fermer les surfaces quand une carte est saisie », on by default', await ev(() => decklab.prefs.closeOnGrab === true && document.querySelector('[data-entity="panel.main.settings.closeOnGrab"]')?.getAttribute('aria-checked') === 'true'));
    // W1: a filled field elsewhere than the AppStack keeps the keyboard from the cursor
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.controls"]').click()); await page.waitForTimeout(250);
    const bar0 = await ev(() => decklab.prefs.barReveal);
    await ev(() => { decklab.setPref('cursorScope', 'all'); decklab.setPref('barReveal', 'always'); }); // (the Bar shown: its module is the other element)
    await page.locator('[data-entity="panel.main.settings.ctlfilter"]').click(); await page.keyboard.type('F1'); await page.waitForTimeout(150);
    const win = await ev(() => { const w = document.querySelector('[data-out="main"] .win'); const r = w.getBoundingClientRect(); return { x: r.left + 30, y: r.top + 60 }; });
    await page.mouse.move(win.x, win.y, { steps: 6 }); await page.mouse.move(win.x + 40, win.y + 30, { steps: 6 }); await page.waitForTimeout(200);
    check('8w W1: the table\'s search, filled, keeps the keyboard when the cursor crosses a window', (await active()) === 'panel.main.settings.ctlfilter', String(await active()));
    await page.locator('[data-entity="panel.main.settings.ctlfilter"]').fill(''); await page.locator('[data-entity="panel.main.settings.ctlfilter"]').focus(); await page.waitForTimeout(100);
    // (onto a Bar module: entering another element retakes)
    const other = await ev(() => { const r = document.querySelector('[data-entity="mod.main.workspaces"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await page.mouse.move(other.x, other.y, { steps: 8 }); await page.mouse.move(other.x + 20, other.y + 20, { steps: 4 }); await page.waitForTimeout(250);
    check('8w W1: … an empty field holds nothing: the cursor takes the keyboard', (await active()) !== 'panel.main.settings.ctlfilter', String(await active()));
    await ev(([s, b]) => { decklab.setPref('cursorScope', s); decklab.setPref('barReveal', b); }, [scope0, bar0]);
    // W4: on (Q-02): a press on a hand card closes the panel
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    const pressCard = async () => { const p = await grab('[data-entity="card.main.2"]'); const st = { panel: await open('panel.main.settings'), sheet: await open('sheet.card.main.3') }; await page.mouse.up(); await page.waitForTimeout(400); return st; };
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    const on = await pressCard();
    check('8w W4: on (the default, Q-02): a card grabbed closes the panel', !on.panel, JSON.stringify(on));
    // W3: off: the panel stays while a card is held; the sheets close
    await ev(() => decklab.setPref('closeOnGrab', false));
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    const off = await pressCard();
    check('8w W3: off: a card grabbed leaves the panel open', off.panel, JSON.stringify(off));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await ev(() => decklab.openSheet('card.main.3')); await page.waitForTimeout(300);
    const offSheet = await pressCard();
    check('8w W3: … but a sheet closes (it belongs to its card)', !offSheet.sheet, JSON.stringify(offSheet));
    // W3: off: a tile carried out of the AppStack leaves it open
    await page.mouse.move(700, 300); await page.keyboard.press('Control+Space'); await page.waitForTimeout(350);
    await page.locator('[data-entity="appstack.main.q"]').fill(''); await page.waitForTimeout(150);
    const tile = await ev(() => { const r = document.querySelector('[data-entity="appstack.main"] .astile .face').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    const asR = await ev(() => { const r = document.querySelector('[data-entity="appstack.main"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top - 80 }; });
    await page.mouse.move(tile.x, tile.y); await page.mouse.down(); await page.waitForTimeout(300);
    await page.mouse.move(asR.x, asR.y, { steps: 10 }); await page.waitForTimeout(200);
    const stays = await open('appstack.main');
    await page.mouse.move(tile.x, tile.y, { steps: 10 }); await page.waitForTimeout(100); await page.mouse.up(); await page.waitForTimeout(300);
    check('8w W3: off: a tile carried out of the AppStack leaves it open', stays);
    await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    if (await open('appstack.main')) { await page.keyboard.press('Escape'); await page.waitForTimeout(200); }
    // W5: kept, and English
    check('8w W5: the setting is kept', await ev(() => JSON.parse(localStorage.getItem('decklabv3.prefs')).prefs.closeOnGrab === false));
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.behaviour"]').click()); await page.waitForTimeout(250);
    check('8w W5: English', await ev(() => /Close the surfaces when a card is grabbed/.test(document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent)));
    const heads = await ev(() => [...document.querySelectorAll('[data-entity="panel.main.settings"] .setpage h3.grp')].map(h => h.textContent));
    check('8w W5: … the page\'s headings too (« Le curseur » was left in French)', heads.includes('The cursor') && heads.includes('The cards') && !heads.some(h => /^(Le|Les|La) /.test(h)), JSON.stringify(heads));
    await shot('8w-behaviour');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('8w: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && await ev(() => decklab.prefs.closeOnGrab === true));
  }
  // ---- tranche 8x: the dictation, the microphone's card and its bubble (the shell's, X1–X10; Q-21) ----
  {
    const st0 = await ev(() => decklab.labState());
    await ev(() => decklab.applyPreset('gnosix')); await page.waitForTimeout(400);
    const D = () => ev(() => decklab.dictation());
    const mic = 'card.main.module.dictation';
    const bubble = out => ev(o => { const n = document.querySelector(`[data-out="${o}"] .dictbubble`); if (!n || getComputedStyle(n).display === 'none') return null;
      const r = n.getBoundingClientRect(), k = n.closest('.out').getBoundingClientRect().width / n.closest('.out').offsetWidth;
      return { x: r.left, y: r.top, w: r.width, h: r.height, k, mode: n.dataset.mode, st: n.querySelector('.st').textContent, tm: n.querySelector('.tm').textContent, tx: n.querySelector('.tx').textContent,
        clip: getComputedStyle(n).clipPath, op: [n, ...n.querySelectorAll('*')].every(x => getComputedStyle(x).opacity === '1'), scale: n.querySelector('.dot').style.scale }; }, out);
    const green = async () => (await ev(() => decklab.checks().filter(c => c.errors.length).map(c => c.name + ': ' + c.errors[0])));
    const center = sel => ev(q => { const r = document.querySelector(q).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, r: r.right, b: r.bottom, l: r.left, t: r.top }; }, sel);
    const stop = async () => { if ((await D()).state !== 'idle') { await ev(() => decklab.dictToggle()); await page.waitForTimeout(80); } if ((await D()).state !== 'idle') await ev(() => decklab.dictToggle()); await page.waitForTimeout(500); };
    // X1: the microphone's card, the first of the Deck's modules (the shell's order)
    const mods = await ev(() => [...document.querySelectorAll('[data-out="main"] .deck .card.deckmodule')].sort((a, b) => a.getBoundingClientRect().x - b.getBoundingClientRect().x).map(n => n.getAttribute('aria-label')));
    check('8x X1: the Deck\'s modules, as in the shell: Dictée, Réglages, Applications', JSON.stringify(mods) === '["Dictée","Réglages","Applications"]', JSON.stringify(mods));
    check('8x X1: its face is the microphone', await ev(c => !!document.querySelector(`[data-entity="${c}"] .pip svg`), mic));
    // X2/X3: a click listens, the card is marked and pressed; the Bar shows it (X8)
    check('8x X2: at rest the card is not pressed', await ev(c => document.querySelector(`[data-entity="${c}"]`).getAttribute('aria-pressed') === 'false', mic));
    await page.mouse.move(500, 350);
    const t0 = await ev(() => decklab.store.topologyRevision);
    // (a click event: a real click would carry the pointer to the card, and the companion keeps the side it took there)
    await ev(c => document.querySelector(`[data-entity="${c}"]`).click(), mic); await page.waitForTimeout(40);
    const early = await bubble('main');
    check('8x X7 (Q-21): it grows, nothing fades: every part at full opacity, a cut on the opening', !!early && early.op && /inset/.test(early.clip), JSON.stringify(early));
    await page.mouse.move(500, 350); await page.waitForTimeout(700);
    check('8x X3: a click on the card listens', (await D()).state === 'recording');
    check('8x X2: listening, the card is marked and pressed', await ev(c => { const n = document.querySelector(`[data-entity="${c}"]`); return n.classList.contains('rec') && n.getAttribute('aria-pressed') === 'true'; }, mic));
    check('8x X8: the Bar shows it (the v2\'s point, on the system\'s state)', await ev(() => document.querySelector('[data-out="main"] .bar [data-entity="mod.main.status"]').classList.contains('mic')));
    check('8x X2: the toggle is the publisher\'s state, not a topology', (await ev(() => decklab.store.topologyRevision)) === t0);
    // X4/X5: the companion, beside the pointer, on its output only, taking no click
    let b = await bubble('main');
    const k = b?.k || 1;
    check('8x X4: the companion stands below and right of the pointer, at its distance', !!b && b.mode === 'free' && Math.abs((b.x - 500) / k - 20) < 3 && Math.abs((b.y - 350) / k - 20) < 3, JSON.stringify(b));
    check('8x X9: the bubble says the state, not each letter: one live region, « En écoute »', b?.st === 'En écoute' && await ev(() => document.querySelectorAll('[data-out="main"] .dictbubble [role=status]').length === 1 && !document.querySelector('[data-out="main"] .dictbubble .tx[aria-live], [data-out="main"] .dictbubble[aria-live]')));
    check('8x X5: it takes no click', await ev(o => { const n = document.querySelector('[data-out="main"] .dictbubble'), r = n.getBoundingClientRect(); return !n.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)) && getComputedStyle(n).pointerEvents === 'none'; }));
    check('8x X5: the live checks stay green with the bubble out', (await green()).length === 0, JSON.stringify(await green()));
    // X6: the text arrives, typed; the timer runs
    const tx0 = b.tx.length; await page.waitForTimeout(1300); b = await bubble('main');
    check('8x X6: the text arrives by pieces and is typed in; the timer is m:ss', b.tx.length > tx0 && /^0:0[1-9]$/.test(b.tm), `${tx0} → ${b.tx.length}, ${b.tm}`);
    // X7: the dot breathes by its scale (two moments differ, within 55–100 %)
    const s1 = +(await bubble('main')).scale; await page.waitForTimeout(500); const s2 = +(await bubble('main')).scale;
    check('8x X7 (Q-21): the listening dot breathes by its scale', s1 !== s2 && Math.min(s1, s2) >= 0.55 - 1e-6 && Math.max(s1, s2) <= 1 + 1e-6, `${s1} ${s2}`);
    // X5: one output at a time: the companion goes with the pointer to the portrait output
    const side = await center('[data-out="side"]');
    await page.mouse.move(side.x, side.y, { steps: 6 }); await page.waitForTimeout(600);
    check('8x X5: the companion goes with the pointer: on the portrait output, gone from the main one', !!(await bubble('side')) && !(await bubble('main')));
    await shot('8x-companion');
    // X3: a second click writes out, then rests; the bubble closes
    await page.mouse.move(500, 350, { steps: 4 });
    await page.locator(`[data-entity="${mic}"]`).click(); await page.waitForTimeout(60);
    check('8x X3: a second click writes out (« Transcription… »)', (await D()).state === 'transcribing' && (await bubble('main'))?.st === 'Transcription…');
    await page.waitForTimeout(1400);
    check('8x X3: … then rests, and the bubble closes', (await D()).state === 'idle' && !(await bubble('main')) && await ev(c => document.querySelector(`[data-entity="${c}"]`).getAttribute('aria-pressed') === 'false', mic));
    // X4/X7: on the card: extruded from the microphone's card, one matter with the Deck (Q-21)
    await ev(() => decklab.setPref('dictBubble', 'card'));
    // (sampled at the first frames after the click, in the page: a slow frame must not pass for an early one)
    const bx = await ev(c => new Promise(res => { document.querySelector(`[data-entity="${c}"]`).click(); const at = () => { const x = decklab.views.find(v => v.id === 'main').bub.ext; return x && { ...x.current(), src: x.src, dst: x.dst }; }; requestAnimationFrame(() => requestAnimationFrame(() => res(at()))); }), mic);
    const bxLanded = await page.waitForFunction(() => { const x = decklab.views.find(v => v.id === 'main').bub.ext, c = x && x.current(); return c && c.a === x.dst.a && c.b === x.dst.b && c.top === x.dst.top; }, null, { timeout: 2000 }).then(() => true, () => false);
    check('10 · M2: the dictation on its card comes out of the microphone\'s card: narrow and low at first, nearer its foot than its place, landed', !!bx && bx.b - bx.a < bx.dst.b - bx.dst.a && bx.top - bx.src.top < (bx.dst.top - bx.src.top) / 2 && bxLanded, JSON.stringify(bx));
    await page.waitForTimeout(400);
    b = await bubble('main'); const mc = await center(`[data-entity="${mic}"]`), dk = await ev(() => Math.min(...[...document.querySelectorAll('[data-out="main"] .deck .card, [data-out="main"] .deck .stash')].map(n => n.getBoundingClientRect().top)));
    check('8x X4: on the card it stands over the microphone\'s card, out of the Deck (no surface of its own)', !!b && b.mode === 'card' && b.x <= mc.x && b.x + b.w >= mc.x && b.y + b.h <= dk && dk - (b.y + b.h) < 20 * k, JSON.stringify({ b, mc, dk }));
    check('8x X7 (Q-21): … the Deck\'s matter holds it: the surfaces contain their content, the contour stays regular', (await green()).length === 0, JSON.stringify(await green()));
    await shot('8x-card');
    // X5: anchored, it stays on the output where the dictation began
    await page.mouse.move(side.x, side.y, { steps: 6 }); await page.waitForTimeout(400);
    check('8x X5: anchored, it stays where the dictation began (the pointer gone to the other output)', !!(await bubble('main')) && !(await bubble('side')));
    await stop();
    // X5: the card form without its card (carried into the Bar) takes the corner
    await ev(c => decklab.moduleDrop(c, 'bar', 0), mic); await page.waitForTimeout(400);
    await page.mouse.move(500, 350);
    await ev(() => document.querySelector('[data-out="main"] .bar [data-entity="mod.main.dictation"]').click()); await page.waitForTimeout(700);
    b = await bubble('main'); const hole = await ev(() => { const r = document.querySelector('[data-out="main"]').getBoundingClientRect(); return { r: r.right, t: r.top }; });
    check('8x X1/X3: in the Bar, the microphone module toggles the same dictation', (await D()).state === 'recording');
    check('8x X5: without its card in the Deck, the card form takes the corner (top right)', !!b && b.mode === 'free' && hole.r - (b.x + b.w) < 60 * k && b.y - hole.t < 60 * k, JSON.stringify({ b, hole }));
    await stop();
    await ev(() => document.querySelector('[data-entity="panel.main.settings.modreset"]') ? 0 : decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.deck"]').click()); await page.waitForTimeout(250);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.modreset"]').click()); await page.waitForTimeout(300);
    check('8x X1: « Rétablir la place d\'origine » puts the microphone back first in the Deck', await ev(() => decklab.scene().entities['card.main.module.dictation']?.order === 90));
    // X2: no publisher: a click is refused and a notice says why
    await ev(() => decklab.setPref('dictPublisher', false)); await page.waitForTimeout(150);
    const nn = await ev(() => decklab.notices().list.length);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await page.locator(`[data-entity="${mic}"]`).click(); await page.waitForTimeout(300);
    check('8x X2: no publisher: the card says so, a click is refused with a notice', (await D()).state === 'idle' && (await D()).face === 'unavailable'
      && await ev(([c, n]) => document.querySelector(`[data-entity="${c}"]`).classList.contains('off') && decklab.notices().list.length === n + 1 && /Aucun éditeur de dictée/.test(decklab.notices().list[0].body), [mic, nn]));
    await ev(() => decklab.setPref('dictPublisher', true));
    // X3: Super+D (the table) toggles it
    await ev(() => decklab.setPref('dictBubble', 'corner')); await page.mouse.move(500, 350);
    await page.keyboard.press('Alt+d'); await page.waitForTimeout(700);
    check('8x X3: Super+D listens', (await D()).state === 'recording' && (await bubble('main'))?.mode === 'free');
    await shot('8x-corner');
    await stop();
    // X7: under reduced motion it opens at once and the dot holds still
    await ev(() => decklab.setPref('reducedMotion', 'always'));
    await page.locator(`[data-entity="${mic}"]`).click(); await page.waitForTimeout(60);
    b = await bubble('main');
    check('8x X7: reduced motion: open at once, the dot still', !!b && /^inset\(0px/.test(b.clip) && b.scale === '1', JSON.stringify(b));
    await stop();
    await ev(() => decklab.setPref('reducedMotion', 'system'));
    // X10: Réglages › Dictée acts, its « Attend : » gone; the distance only for the companion; kept; English
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.dictation"]').click()); await page.waitForTimeout(250);
    const pg = () => ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); return { building: !!p.querySelector('.building'), forms: [...p.querySelectorAll('[data-pref=dictBubble]')].map(n => n.dataset.value + ':' + n.getAttribute('aria-checked')).join(), gapOff: !!p.querySelector('[data-pref=dictGap]')?.disabled, text: p.textContent }; });
    let P = await pg();
    check('8x X10: Réglages › Dictée: the three forms, its « Attend : » gone', !P.building && P.forms === 'companion:false,card:false,corner:true', JSON.stringify(P));
    check('8x X10: the distance from the pointer is for the companion only (greyed here)', P.gapOff);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.dictBubble.companion"]').click()); await page.waitForTimeout(250);
    P = await pg();
    check('8x X10: choosing « Suit le pointeur » acts and frees the distance', P.forms.startsWith('companion:true') && !P.gapOff && await ev(() => decklab.prefs.dictBubble === 'companion'));
    check('8x X10: the setting is kept', await ev(() => JSON.parse(localStorage.getItem('decklabv3.prefs')).prefs.dictBubble === 'companion'));
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.dictation"]').click()); await page.waitForTimeout(250);
    P = await pg();
    check('8x X10: English', /The dictation bubble/.test(P.text) && /Follows the pointer/.test(P.text) && /Distance from the pointer/.test(P.text) && !/bulle|pointeur/.test(P.text), P.text.slice(0, 160));
    await shot('8x-settings');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await page.mouse.move(500, 350); await page.locator(`[data-entity="${mic}"]`).click(); await page.waitForTimeout(1400);
    check('8x X10: … the bubble too (« Listening », the English text)', (await bubble('main'))?.st === 'Listening' && /^Hello/.test((await bubble('main'))?.tx), JSON.stringify(await bubble('main')));
    await stop();
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('8x: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await D()).state === 'idle');
  }
  // ---- tranche 8y: « Master » whole: follow_mouse, the inactive windows veiled (the v2's, Y1–Y8; Q-22) ----
  {
    const st0 = await ev(() => decklab.labState());
    await ev(() => decklab.applyPreset('gnosix')); await page.waitForTimeout(400);
    await ev(() => decklab.setPref('cursorScope', 'all'));
    const cfg = k => ev(key => decklab.wm.cfg[key], k);
    const setWm = (k, v) => ev(([key, val]) => { decklab.wm.cfg[key] = val; decklab.repaintPanels?.(); }, [k, v]);
    const wins = () => ev(() => [...document.querySelectorAll('[data-out="main"] .win')].map(n => { const r = n.getBoundingClientRect(); return { id: n.dataset.win, x: r.left + r.width / 2, y: r.top + r.height / 2, dim: getComputedStyle(n).getPropertyValue('--dim').trim(), veil: getComputedStyle(n, '::after').backgroundColor }; }));
    const focus = () => ev(() => decklab.wm.focus);
    // Y1: the option in Réglages › Fenêtres, its group, its four modes, 1 by default
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.windows"]').click()); await page.waitForTimeout(250);
    const fw = await ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); return { grps: [...p.querySelectorAll('h3.grp')].map(h => h.textContent).join(), modes: [...p.querySelectorAll('[data-wm=followMouse]')].map(n => n.dataset.value + ':' + n.getAttribute('aria-checked')).join(), strengthOff: !!p.querySelector('[data-wm=dimStrength]')?.disabled, text: p.textContent }; });
    check('8y Y1: Réglages › Fenêtres: « Entrée » with follow_mouse 0–3, 1 by default, its effect said', /Entrée/.test(fw.grps) && fw.modes === '0:false,1:true,2:false,3:false' && /follow_mouse 1 · Le clavier suit le pointeur/.test(fw.text), JSON.stringify(fw).slice(0, 300));
    check('8y Y4: « Décoration »: the veil off by default, its strength greyed without it', /Décoration/.test(fw.grps) && fw.strengthOff && (await cfg('dimInactive')) === false);
    // Y1: a mode chosen acts, is written to hyprland.conf and is kept
    await ev(() => document.querySelector('[data-entity="panel.main.settings.followMouse.2"]').click()); await page.waitForTimeout(250);
    check('8y Y1/Y7: choosing 2 sets the wm, writes input:follow_mouse = 2, and is kept', (await cfg('followMouse')) === 2
      && await ev(() => document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent.includes('input:follow_mouse = 2') && JSON.parse(localStorage.getItem('decklabv3.wm')).cfg.followMouse === 2));
    // Y2: Comportement says why the cursor rows do nothing
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.behaviour"]').click()); await page.waitForTimeout(250);
    const beh = await ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); return { off: [...p.querySelectorAll('[data-pref=cursorScope]')].every(n => n.getAttribute('aria-disabled') === 'true'), text: p.textContent }; });
    check('8y Y2 (Q-22): under 2, « Le curseur donne le clavier » is greyed and says why', beh.off && /Sans effet : follow_mouse vaut 2/.test(beh.text), beh.text.slice(0, 200));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    // Y2: under 2 the cursor gives the keyboard to nothing: not a window, not a card
    let W = await wins();
    const f0 = await focus(), wB = W.find(w => w.id !== f0);
    await page.mouse.move(wB.x, wB.y, { steps: 6 }); await page.mouse.move(wB.x + 15, wB.y + 10, { steps: 3 }); await page.waitForTimeout(200);
    check('8y Y2: under 2, hovering another window leaves the keyboard where it is', (await focus()) === f0, `${f0} → ${await focus()}`);
    const ae0 = await ev(() => document.activeElement?.dataset?.entity || null);
    const card = await ev(() => { const r = document.querySelector('[data-entity="card.main.module.settings"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await page.mouse.move(card.x, card.y, { steps: 6 }); await page.waitForTimeout(200);
    check('8y Y2: … nor does hovering a card', (await ev(() => document.activeElement?.dataset?.entity || null)) === ae0);
    // Y3: under 2 a click gives it
    await page.mouse.move(wB.x, wB.y, { steps: 4 }); await page.mouse.down(); await page.mouse.up(); await page.waitForTimeout(200);
    check('8y Y3: under 2, a click on a window gives it the keyboard', (await focus()) === wB.id);
    // Y3: under 3 a click on a window does not
    await setWm('followMouse', 3);
    W = await wins(); const wC = W.find(w => w.id !== wB.id);
    await page.mouse.move(wC.x, wC.y, { steps: 4 }); await page.mouse.down(); await page.mouse.up(); await page.waitForTimeout(200);
    check('8y Y3: under 3, a click on a window does not give it the keyboard', (await focus()) === wB.id, String(await focus()));
    // Y2: under 1 the cursor decides again (the 7k behaviour, unchanged)
    await setWm('followMouse', 1); await page.waitForTimeout(50);
    await page.mouse.move(wC.x + 20, wC.y + 20, { steps: 6 }); await page.waitForTimeout(200);
    check('8y Y2: back under 1, hovering a window gives it the keyboard (7k unchanged)', (await focus()) === wC.id, String(await focus()));
    // Y4/Y5: the veil: the inactive windows only, at their strength, no fade; never the Bar, the Deck or the surfaces
    await setWm('dimInactive', true); await page.waitForTimeout(100);
    W = await wins();
    const act = W.find(w => w.id === wC.id), ina = W.filter(w => w.id !== wC.id);
    check('8y Y5: the veil covers the inactive windows at dim_strength (0,2), not the focused one', act.dim === '0' && ina.length > 0 && ina.every(w => w.dim === '0.2' && w.veil !== 'rgba(0, 0, 0, 0)'), JSON.stringify(W.map(w => [w.id, w.dim, w.veil])));
    check('8y Y5: it changes at once (no transition, no fade)', await ev(() => [...document.querySelectorAll('.win')].every(n => getComputedStyle(n, '::after').transitionDuration.split(',').every(d => parseFloat(d) === 0) && getComputedStyle(n, '::after').opacity === '1')));
    check('8y Y5: never on the Bar, the Deck or the surfaces', await ev(() => !document.querySelector('.bar [style*="--dim"], .deck [style*="--dim"], .surfaces [style*="--dim"]')));
    await shot('8y-veil');
    // Y6: « Master » is the v2's
    await ev(() => decklab.applyPreset('master')); await page.waitForTimeout(400);
    check('8y Y6: « Master »: master in the centre, follow_mouse 2, the inactive windows veiled', await ev(() => { const c = decklab.wm.cfg; return c.layout === 'master' && c.orientation === 'center' && c.followMouse === 2 && c.dimInactive === true; }));
    check('8y Y6: … and the sidebar marks it', await ev(() => document.querySelector('#side .preset[aria-pressed=true]')?.textContent.includes('Master')));
    await shot('8y-master');
    // Y7: English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.windows"]').click()); await page.waitForTimeout(250);
    const en = await ev(() => document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent);
    check('8y Y7: English (Fenêtres)', /Input/.test(en) && /The keyboard and the pointer/.test(en) && /2 · hover/.test(en) && /The pointer hovers; a click gives the keyboard\./.test(en) && /Veil the inactive windows/.test(en), en.slice(0, 200));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.behaviour"]').click()); await page.waitForTimeout(250);
    const enb = await ev(() => document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent);
    check('8y Y7: English (Comportement): « No effect: follow_mouse is 2 (Settings › Windows). »', /No effect: follow_mouse is 2 \(Settings › Windows\)\./.test(enb), enb.slice(0, 200));
    await shot('8y-behaviour');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('8y: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await cfg('followMouse')) === 1 && (await cfg('dimInactive')) === false);
  }
  // ---- tranche 8z: the second screen's form and side (the v2's, Z1–Z8; Q-23) ----
  {
    const st0 = await ev(() => decklab.labState());
    const side = () => ev(() => { const o = decklab.scene().outputs.side; const v = decklab.views.find(x => x.id === 'side'); return o ? { rect: o.rect, desc: o.desc, rail: o.rail, w: v && parseFloat(v.root.style.width), h: v && parseFloat(v.root.style.height), label: v?.root.getAttribute('aria-label') } : null; });
    const ents = () => ev(() => Object.keys(decklab.scene().entities).filter(k => decklab.scene().entities[k].output === 'side').sort().join());
    const text = () => ev(() => document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent);
    const pick = async (k, v) => { await ev(e => document.querySelector(`[data-entity="panel.main.settings.${e}"]`).click(), `${k}.${v}`); await page.waitForTimeout(400); };
    const clean = async () => (await ev(() => decklab.checks().filter(c => c.errors.length).map(c => c.name + ': ' + c.errors[0])));
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.display"]').click()); await page.waitForTimeout(250);
    // Z2: the v2's two segs, in their order; the side only with a screen
    const segs = await ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); return { forms: [...p.querySelectorAll('[data-pref=screen2]')].map(n => n.dataset.value + ':' + n.getAttribute('aria-checked')).join(), sides: [...p.querySelectorAll('[data-pref=screen2Side]')].map(n => n.dataset.value + ':' + n.getAttribute('aria-checked')).join(), sw: !!p.querySelector('[data-outputs]') }; });
    check('8z Z2: « Second écran »: aucun, portrait, paysage, QHD (portrait here); « Côté »: right, left; no switch left', segs.forms === 'off:false,portrait:true,landscape:false,qhd:false' && segs.sides === 'right:true,left:false' && !segs.sw, JSON.stringify(segs));
    // Z3: a form changed resizes the screen in place: the same entities, the same view, no output removed
    const e0 = await ents(), v0 = await ev(() => { const v = decklab.views.find(x => x.id === 'side'); v.root.dataset.z = 'kept'; return v.root.dataset.z; });
    const ws0 = await ev(() => decklab.scene().outputs.side.ws.active);
    await pick('screen2', 'landscape');
    let S = await side();
    check('8z Z3: « Paysage »: the screen is 1920×1080, right of main, 48 px apart, centres level', JSON.stringify(S.rect) === JSON.stringify({ x: 1968, y: 0, w: 1920, h: 1080 }) && S.w === 1920 && S.h === 1080 && S.desc === 'Moniteur paysage' && S.label === 'Moniteur paysage', JSON.stringify(S));
    check('8z Z3 (Q-23): resized in place: its Bar, Deck, hand and modules stay; the same view; its workspace kept', (await ents()) === e0 && v0 === 'kept' && await ev(() => decklab.views.find(x => x.id === 'side').root.dataset.z === 'kept') && (await ev(() => decklab.scene().outputs.side.ws.active)) === ws0);
    check('8z Z3: its windows reflow inside it', await ev(() => { const v = decklab.views.find(x => x.id === 'side'), r = v.root.getBoundingClientRect(); return [...v.root.querySelectorAll('.win')].every(n => { const b = n.getBoundingClientRect(); return b.left >= r.left - 1 && b.right <= r.right + 1 && b.top >= r.top - 1 && b.bottom <= r.bottom + 1; }); }));
    check('8z Z3: every check green after the resize', (await clean()).length === 0, (await clean()).join(' | '));
    check('8z Z7: the map in Affichage draws it', /Moniteur paysage1920×1080/.test(await text()));
    await shot('8z-landscape');
    // Z4: the side: left of main, the Bar where it was
    await pick('screen2Side', 'left');
    S = await side();
    check('8z Z4: « À gauche »: the screen left of main, 48 px apart; its Bar keeps its side', S.rect.x === -1968 && S.rect.y === 0 && S.rail === 'right' && (await ents()) === e0, JSON.stringify(S));
    check('8z Z4: on the stage it is drawn left of main', await ev(() => { const a = decklab.views.find(x => x.id === 'side').root.getBoundingClientRect(), b = decklab.views.find(x => x.id === 'main').root.getBoundingClientRect(); return a.right < b.left; }));
    await pick('screen2', 'qhd');
    S = await side();
    check('8z Z3: « QHD »: 2560×1440, left, centres level; checks green', JSON.stringify(S.rect) === JSON.stringify({ x: -2608, y: -180, w: 2560, h: 1440 }) && (await clean()).length === 0, JSON.stringify(S) + (await clean()).join());
    await shot('8z-qhd-left');
    // Z5: kept by a new page of the lab, in its form and side
    const storage = await ev(() => JSON.stringify({ ...localStorage }));
    const ctx5 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx5.addInitScript(s => { const o = JSON.parse(s); for (const k in o) localStorage.setItem(k, o[k]); }, storage);
    const p5 = await ctx5.newPage(); await p5.goto(page.url()); await p5.waitForTimeout(700);
    const back = await p5.evaluate(() => ({ rect: decklab.scene().outputs.side?.rect, views: document.querySelectorAll('.out').length, ok: decklab.checks().every(c => !c.errors.length) }));
    await ctx5.close();
    check('8z Z5: a new page finds the QHD screen on the left', JSON.stringify(back.rect) === JSON.stringify({ x: -2608, y: -180, w: 2560, h: 1440 }) && back.views === 2 && back.ok, JSON.stringify(back));
    // Z5: the old key still says the portrait (a lab that remembered it keeps it); a bad stored form is dropped
    const ctx6 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx6.addInitScript(() => { localStorage.setItem('decklabv3.outputs', 'main,side'); localStorage.setItem('decklabv3.prefs', JSON.stringify({ prefs: { screen2Side: 'up' } })); });
    const p6 = await ctx6.newPage(); await p6.goto(page.url()); await p6.waitForTimeout(700);
    const old = await p6.evaluate(() => ({ rect: decklab.scene().outputs.side?.rect, f: decklab.prefs.screen2, sd: decklab.prefs.screen2Side }));
    await ctx6.close();
    check('8z Z5: the old « main,side » key means the portrait at right; a bad side is dropped', JSON.stringify(old.rect) === JSON.stringify({ x: 1968, y: -420, w: 1080, h: 1920 }) && old.f === 'portrait' && old.sd === 'right', JSON.stringify(old));
    // Z6: a preset keeps the second screen (the outputs, Q-17)
    await ev(() => decklab.applyPreset('topbar')); await page.waitForTimeout(400);
    S = await side();
    check('8z Z6: a preset keeps the second screen, its form and side', S && S.rect.w === 2560 && S.rect.x < 0 && await ev(() => decklab.prefs.screen2 === 'qhd' && decklab.prefs.screen2Side === 'left'));
    await ev(() => decklab.applyPreset('gnosix')); await page.waitForTimeout(400);
    // Z8: English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.display"]').click()); await page.waitForTimeout(250);
    const en = await text();
    check('8z Z8: English', /Second screen/.test(en) && /Landscape/.test(en) && /Second screen side/.test(en) && /On the left/.test(en) && /QHD monitor2560×1440/.test(en) && /changing its form resizes it/.test(en), en.slice(0, 300));
    await shot('8z-en');
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    // back: none, then the portrait at right (an output switched on again, 8k)
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.display"]').click()); await page.waitForTimeout(250);
    await pick('screen2', 'off');
    check('8z Z2: « Aucun » switches it off and hides the side', (await side()) === null && await ev(() => !document.querySelector('[data-pref=screen2Side]')));
    await ev(() => decklab.setScreen2('portrait', 'right')); await page.waitForTimeout(500);
    S = await side();
    check('8z: back to the portrait at right', JSON.stringify(S.rect) === JSON.stringify({ x: 1968, y: -420, w: 1080, h: 1920 }) && S.desc === 'Moniteur portrait');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('8z: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await clean()).length === 0);
  }
  // ---- tranche 9a: the lab's Super and its drawings (the v2's, A1–A8; G1–G6) ----
  {
    const st0 = await ev(() => decklab.labState());
    const ws = () => ev(() => decklab.scene().outputs.main.ws.active);
    const btn = () => ev(() => { const b = document.getElementById('superBtn'); return { text: b.textContent, pressed: b.getAttribute('aria-pressed') }; });
    const openLab = async () => { await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350); await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.lab"]').click()); await page.waitForTimeout(250); };
    const close = async () => { await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250); };
    const winBox = () => ev(() => { const n = [...document.querySelectorAll('[data-out="main"] .win')].find(w => w.style.visibility !== 'hidden'); const r = n.getBoundingClientRect(); return { id: n.dataset.win, x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    const carrying = id => ev(i => document.querySelector(`.win[data-win="${i}"]`)?.style.zIndex === '40', id);
    const toWs = async (mods, n) => { await page.mouse.move(700, 300); await page.waitForTimeout(80); await page.keyboard.press(`${mods}${n}`); await page.waitForTimeout(250); };
    // A1: the header's button, Alt by default
    check('9a A1: the header has the « Super » latch: « Super = Alt », not pressed', JSON.stringify(await btn()) === JSON.stringify({ text: 'Super = Alt', pressed: 'false' }), JSON.stringify(await btn()));
    // A2: Réglages › Labo: the v2's three modes, then the drawings
    await openLab();
    const lab = await ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); return { mods: [...p.querySelectorAll('[data-pref=labMod]')].map(n => n.dataset.value + ':' + n.getAttribute('aria-checked')).join(), draws: ['guides', 'heat', 'graph'].map(k => p.querySelector(`[data-pref=${k}]`)?.getAttribute('aria-checked')).join(), grps: [...p.querySelectorAll('h3.grp')].map(h => h.textContent).join() }; });
    check('9a A2: Labo: « Super dans le labo » Alt (on), Ctrl+Alt, button only; « Tracés »: three switches, off', lab.mods === 'ALT:true,CTRL+ALT:false,LATCH:false' && lab.draws === 'false,false,false' && /Super,Tracés,Dictée/.test(lab.grps), JSON.stringify(lab));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.labMod.CTRL+ALT"]').click()); await page.waitForTimeout(200);
    check('9a A2: Ctrl+Alt chosen: the button says it, the help says it', (await btn()).text === 'Super = Ctrl+Alt' && await ev(() => /Ctrl\+Alt tient lieu de Super/.test(document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent)));
    await close();
    // A3: under Ctrl+Alt, Alt alone is not Super; Ctrl+Alt is
    const w0 = await ws();
    await toWs('Alt+', 3);
    check('9a A3: under Ctrl+Alt, Alt+3 does nothing', (await ws()) === w0, `${w0} → ${await ws()}`);
    await toWs('Control+Alt+', 3);
    check('9a A3: … and Ctrl+Alt+3 is Super+3 (workspace 3)', (await ws()) === 3);
    await toWs('Control+Alt+', w0);
    // A4: under Ctrl+Alt, Alt+drag does not carry a window, Ctrl+Alt+drag does
    let W = await winBox();
    await page.mouse.move(W.x, W.y, { steps: 3 }); await page.keyboard.down('Alt'); await page.mouse.down(); await page.mouse.move(W.x + 60, W.y + 40, { steps: 6 }); await page.waitForTimeout(120);
    const altCarry = await carrying(W.id);
    await page.mouse.up(); await page.keyboard.up('Alt'); await page.keyboard.press('Escape'); await page.waitForTimeout(300);
    W = await winBox();
    await page.mouse.move(W.x, W.y, { steps: 3 }); await page.keyboard.down('Control'); await page.keyboard.down('Alt'); await page.mouse.down(); await page.mouse.move(W.x + 60, W.y + 40, { steps: 6 }); await page.waitForTimeout(120);
    const caCarry = await carrying(W.id);
    await page.keyboard.press('Escape'); await page.mouse.up(); await page.keyboard.up('Alt'); await page.keyboard.up('Control'); await page.waitForTimeout(300);
    check('9a A4: under Ctrl+Alt, Alt+drag leaves the window, Ctrl+Alt+drag carries it', !altCarry && caCarry, JSON.stringify({ altCarry, caCarry }));
    // A5: button only: Alt is Alt; the latch holds Super for one chord, then lets go
    await ev(() => decklab.setPref('labMod', 'LATCH')); await page.waitForTimeout(100);
    check('9a A5: « Bouton seulement »: the button says « Super »', (await btn()).text === 'Super');
    await toWs('Alt+', 3);
    check('9a A5: Alt+3 does nothing', (await ws()) === w0);
    await page.click('#superBtn'); await page.waitForTimeout(100);
    check('9a A5: a click latches it (pressed)', (await btn()).pressed === 'true');
    await toWs('', 3);
    check('9a A5: latched, 3 is Super+3; the latch lets go after the chord', (await ws()) === 3 && (await btn()).pressed === 'false', JSON.stringify(await btn()));
    await toWs('', 1);
    check('9a A5: … and only one chord: 1 alone is 1 again', (await ws()) === 3);
    await page.click('#superBtn'); await page.waitForTimeout(80); await toWs('', w0);
    // A5: one press: latched, a press on a window carries it, and the latch lets go when it is up
    await page.click('#superBtn'); await page.waitForTimeout(80);
    W = await winBox();
    await page.mouse.move(W.x, W.y, { steps: 3 }); await page.mouse.down(); await page.mouse.move(W.x + 60, W.y + 40, { steps: 6 }); await page.waitForTimeout(120);
    const latchCarry = await carrying(W.id);
    await page.keyboard.press('Escape'); await page.mouse.up(); await page.waitForTimeout(250);
    check('9a A5: latched, a press carries a window; up, the latch lets go', latchCarry && (await btn()).pressed === 'false', JSON.stringify({ latchCarry, b: await btn() }));
    // A5: Contrôles names the lab's Super
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.controls"]').click()); await page.waitForTimeout(250);
    check('9a A5: Contrôles: « Dans le labo, le bouton Super tient lieu de Super »', await ev(() => /Dans le labo, le bouton Super tient lieu de Super\./.test(document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent)));
    await close();
    await ev(() => decklab.setPref('labMod', 'ALT')); await page.waitForTimeout(100);
    await toWs('Alt+', 3);
    check('9a A1: back on Alt, Alt+3 is Super+3 again (every gesture of the QA stands on it)', (await ws()) === 3 && (await btn()).text === 'Super = Alt');
    await toWs('Alt+', w0);
    // G2: the guides: the frame, the work area, one outline per Deck item, on every output
    await ev(() => decklab.setPref('guides', true)); await page.waitForTimeout(250);
    const g = await ev(() => decklab.views.map(v => ({ out: v.id, frame: v.root.querySelectorAll('.labdraw .g-frame').length, area: v.root.querySelectorAll('.labdraw .g-area').length, cards: v.root.querySelectorAll('.labdraw .g-card').length, n: v.last.geo.length, pe: getComputedStyle(v.root.querySelector('.labdraw')).pointerEvents, hid: v.root.querySelector('.labdraw').getAttribute('aria-hidden') })));
    check('9a G2: guides on every output: the frame, the area, an outline per Deck item; never a target, hidden from the tree', g.length === 2 && g.every(x => x.frame === 1 && x.area === 1 && x.cards === x.n && x.n > 0 && x.pe === 'none' && x.hid === 'true'), JSON.stringify(g));
    check('9a G2: a click on a card still reaches the card', await ev(() => { const c = document.querySelector('[data-out="main"] .deck .card'), r = c.getBoundingClientRect(); return document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)?.closest('.card') === c; }));
    // G3: the heat: dots along the contour, none under the margin; the shortest written
    await ev(() => decklab.setPref('heat', true)); await page.waitForTimeout(250);
    const h = await ev(() => { const v = decklab.views.find(x => x.id === 'main'), d = v.root.querySelector('.labdraw'); return { dots: d.querySelectorAll('circle').length, bad: d.querySelectorAll('.h-bad').length, text: d.querySelector('text')?.textContent || '' }; });
    check('9a G3: the heat: dots on the contour, none under the margin, the shortest written', h.dots > 20 && h.bad === 0 && /marge la plus courte \d+\.\d\d px · voulue 6 px/.test(h.text), JSON.stringify(h));
    await shot('9a-guides-heat');
    // G4: the focus graph: from the card that has the keyboard, the arrows the model gives
    await ev(() => decklab.setPref('graph', true));
    await ev(() => document.querySelector('[data-out="main"] .deck .card[data-kind=card]').focus()); await page.waitForTimeout(250);
    const fg = await ev(() => { const d = decklab.views.find(x => x.id === 'main').root.querySelector('.labdraw'); return { nodes: d.querySelectorAll('.f-node').length, from: d.querySelectorAll('.f-from').length, edges: d.querySelectorAll('.f-edge').length, keys: [...d.querySelectorAll('.f-key')].map(t => t.textContent).sort().join('') }; });
    check('9a G4: the focus graph: the places, the one with the keyboard, its arrows (← → in the Deck row)', fg.nodes > 5 && fg.from === 1 && fg.edges >= 2 && /←/.test(fg.keys) && /→/.test(fg.keys), JSON.stringify(fg));
    const before = await ev(() => document.activeElement?.dataset?.entity);
    await page.keyboard.press('ArrowRight'); await page.waitForTimeout(250);
    const moved = await ev(() => document.activeElement?.dataset?.entity);
    check('9a G4: the arrow follows the drawing: → moves the focus, and the graph moves with it', moved && moved !== before && await ev(() => decklab.views.find(x => x.id === 'main').root.querySelectorAll('.labdraw .f-from').length === 1));
    check('9a G5: every check green with the three drawings on', (await ev(() => decklab.checks().filter(c => c.errors.length).map(c => c.name))).length === 0);
    await shot('9a-graph');
    // G6: kept by a new page; a preset keeps them
    await ev(() => decklab.setPref('labMod', 'CTRL+ALT'));
    const storage = await ev(() => JSON.stringify({ ...localStorage }));
    const ctx7 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx7.addInitScript(s => { const o = JSON.parse(s); for (const k in o) localStorage.setItem(k, o[k]); }, storage);
    const p7 = await ctx7.newPage(); await p7.goto(page.url()); await p7.waitForTimeout(700);
    const back = await p7.evaluate(() => ({ mod: decklab.prefs.labMod, btn: document.getElementById('superBtn').textContent, frames: document.querySelectorAll('.labdraw .g-frame').length, dots: document.querySelectorAll('.labdraw circle').length }));
    await ctx7.close();
    check('9a G6: a new page finds the lab\'s Super and its drawings', back.mod === 'CTRL+ALT' && back.btn === 'Super = Ctrl+Alt' && back.frames === 2 && back.dots > 0, JSON.stringify(back));
    await ev(() => decklab.applyPreset('tiles')); await page.waitForTimeout(300);
    check('9a G6: a preset keeps them', await ev(() => decklab.prefs.labMod === 'CTRL+ALT' && decklab.prefs.guides && decklab.prefs.heat && decklab.prefs.graph));
    // A7/G7: English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    await openLab();
    const en = await ev(() => document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent);
    check('9a A7: English (Labo)', /Super in the lab/.test(en) && /Button only/.test(en) && /Drawings/.test(en) && /Geometry guides/.test(en) && /Margin heat/.test(en) && /Focus graph/.test(en) && /Ctrl\+Alt stands for Super/.test(en) && await ev(() => /shortest margin [\d.]+ px · wanted 6 px/.test(document.querySelector('.labdraw text')?.textContent || '')), en.slice(0, 300));
    await shot('9a-en');
    await close();
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    for (const k of ['guides', 'heat', 'graph']) await ev(key => decklab.setPref(key, false), k);
    await ev(() => decklab.setPref('labMod', 'ALT')); await page.waitForTimeout(250);
    check('9a: off, no drawing is left', await ev(() => [...document.querySelectorAll('.labdraw')].every(d => d.innerHTML === '')));
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('9a: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await ev(() => decklab.checks().filter(c => c.errors.length).length)) === 0);
  }
  // ---- tranche 9b: the block's receipts (the v2's, R1–R6) ----
  {
    const st0 = await ev(() => decklab.labState());
    const openCtl = async () => { await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350); await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.controls"]').click()); await page.waitForTimeout(300); };
    const rec = () => ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); const h = [...p.querySelectorAll('h3.grp')].map(x => x.textContent); return { grps: h.join(), items: [...p.querySelectorAll('.receipts li')].map(li => li.textContent), rev: decklab.controls().conf.match(/^# gnosix:begin rev=(\d+)/m)?.[1], n: decklab.controls().reg.binds.length }; });
    await openCtl();
    let R = await rec();
    check('9b R1: Contrôles › « Reçus », after the drift and before the table; six at most, newest first', /Écarts avec hyprland\.conf,Reçus,La table/.test(R.grps) && R.items.length >= 1 && R.items.length <= 6 && R.items.every(t => /^\d\d:\d\d:\d\drév\. \d+ · \d+ raccourcis · \d+ conflits? · .+$/.test(t)), JSON.stringify(R).slice(0, 400));
    // R2: a macro created, then deleted: a receipt each, read back from the block
    await ev(() => document.querySelector('[data-entity="panel.main.settings.mac.new"]').click()); await page.waitForTimeout(300);
    R = await rec();
    check('9b R2: « Nouvelle macro »: its receipt first, the block\'s revision, the table\'s count', R.items[0].endsWith('· macro créée') && R.items[0].includes(`rév. ${R.rev} · ${R.n} raccourcis`), JSON.stringify(R.items[0]) + ' rev ' + R.rev);
    const id = await ev(() => Object.keys(decklab.controls().reg.actions).filter(k => k.startsWith('macro.m')).sort().at(-1));
    await ev(i => document.querySelector(`[data-ctl="mdel"][data-act="${i}"]`).click(), id); await page.waitForTimeout(300);
    R = await rec();
    check('9b R2: deleted: « macro supprimée » first, the one before it kept', R.items[0].endsWith('· macro supprimée') && R.items[1].endsWith('· macro créée') && R.items[0].includes(`rév. ${R.rev} ·`), JSON.stringify(R.items.slice(0, 2)));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    // R3: a window option changed writes the block: « options de fenêtres »
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.windows"]').click()); await page.waitForTimeout(250);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.followMouse.2"]').click()); await page.waitForTimeout(250);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.controls"]').click()); await page.waitForTimeout(300);
    R = await rec();
    check('9b R3: a window option written: « options de fenêtres »', R.items[0].endsWith('· options de fenêtres') && R.items[0].includes(`rév. ${R.rev} ·`), JSON.stringify(R.items[0]));
    await shot('9b-receipts');
    // R5: English
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    await openCtl();
    const en = await rec();
    check('9b R5: English', /Receipts/.test(en.grps) && /^\d\d:\d\d:\d\drev\. \d+ · \d+ shortcuts · \d+ conflicts? · window options$/.test(en.items[0]), JSON.stringify(en.items[0]));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    // R4: a new page starts with one receipt, « démarrage » (the v2's: they are not kept)
    const storage = await ev(() => JSON.stringify({ ...localStorage }));
    const ctx8 = await browser.newContext({ viewport: { width: 1600, height: 900 } });
    await ctx8.addInitScript(s => { const o = JSON.parse(s); for (const k in o) localStorage.setItem(k, o[k]); }, storage);
    const p8 = await ctx8.newPage(); await p8.goto(page.url()); await p8.waitForTimeout(700);
    const fresh = await p8.evaluate(() => decklab.controls().receipts.map(r => r.why));
    await ctx8.close();
    check('9b R4: a new page starts with one receipt, « démarrage »', JSON.stringify(fresh) === JSON.stringify(['démarrage']), JSON.stringify(fresh));
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('9b: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await ev(() => decklab.checks().filter(c => c.errors.length).length)) === 0);
  }
  // ---- tranche 9d: the envelope stands at its module, the module is its neck (Q-29, Q-30) ----
  {
    const st0 = await ev(() => decklab.labState());
    await ev(() => { decklab.setPref('barPanelOpen', 'hover'); decklab.setPref('cornerSnap', true); decklab.setPref('cornerSnapPx', 40); }); await page.waitForTimeout(200);
    const ob = await page.locator('[data-out=main]').boundingBox();
    await page.mouse.move(ob.x + 1, ob.y + ob.height * 0.45, { steps: 3 }); await page.waitForTimeout(450);
    const hoverMod = async m => { const r = await page.locator(`[data-entity="mod.main.${m}"]`).boundingBox(); await page.mouse.move(r.x + r.width / 2, r.y + r.height / 2, { steps: 3 }); await page.waitForTimeout(500); };
    // where the envelope stands along the rail, and where its module's centre is (output pixels, rail frame)
    const where = m => ev(m => {
      const v = decklab.views.find(x => x.id === 'main'), T = v.topo, L = v.last, root = v.root, rr = root.getBoundingClientRect(), k = rr.width / T.w;
      const r = document.querySelector(`[data-entity="mod.main.${m}"]`).getBoundingClientRect(), F = T.Frail;
      const cx = (r.left + r.width / 2 - rr.left) / k, cy = (r.top + r.height / 2 - rr.top) / k;
      const u = (cx - F.o[0]) * F.t[0] + (cy - F.o[1]) * F.t[1];
      return { tab: decklab.scene().entities['env.main']?.tab, open: decklab.prefs.barPanelOpen, rail: T.rail, show: decklab.barShow('main'), span: L.railSpan, u, len: F.len, reg: (L.railProf && decklab.checks().find(c => c.name === 'main: contour régulier côté Bar')?.errors) || [] };
    }, m);
    await hoverMod('status');
    let W = await where('status');
    check('9d D1: the envelope on Réglages rapides stands centred on its module, the module its neck', W.tab === 'status' && W.span && W.span.flush === 0 && Math.abs((W.span.a + W.span.b) / 2 - W.u) < 1.5, JSON.stringify(W));
    check('9d D1: the Bar side stays regular (the envelope joins it with fillets)', W.reg.length === 0, JSON.stringify(W.reg));
    await shot('9d-envelope-at-module');
    await hoverMod('clock');
    W = await where('clock');
    check('9d D3: near the corner (its edge within the arc + 40 px), the agenda fuses with the corner, flush', W.tab === 'clock' && W.span.flush === -1 && W.span.a === 0, JSON.stringify(W));
    await hoverMod('notifs');
    const N = await where('notifs');
    // the v2's rule, whatever the centre's length: its edge within the corner's arc (18) + 40 px fuses, else it stands centred
    const rule = (W, px) => { const half = (W.span.b - W.span.a) / 2; return W.u - half < 18 + px ? W.span.flush === -1 && W.span.a === 0 : W.span.flush === 0 && Math.abs((W.span.a + W.span.b) / 2 - W.u) < 1.5; };
    check('9d D2: a hover on another module moves the envelope to it, by the same rule, a cut (Q-30): nothing left running', N.tab === 'notifs' && rule(N, 40) && (await ev(() => decklab.checks().filter(c => c.errors.length).length)) === 0, JSON.stringify(N));
    // D4: the two settings of the v2, in Réglages › Bar › Panneaux
    await ev(() => decklab.setPref('cornerSnap', false)); await page.waitForTimeout(250);
    await hoverMod('clock');
    W = await where('clock');
    check('9d D4: « Panneaux collés au coin » off: the agenda stands at its module too, kept inside the side', W.span.flush === 0 && W.span.a >= 18 + 24 - 0.5, JSON.stringify(W));
    await ev(() => { decklab.setPref('cornerSnap', true); decklab.setPref('cornerSnapPx', 0); }); await page.waitForTimeout(250);
    await hoverMod('session'); await hoverMod('clock');
    W = await where('clock');
    check('9d D4: « Distance de collage » 0: it fuses only when its edge would cross the corner\'s arc itself', rule(W, 0), JSON.stringify(W));
    await page.mouse.move(ob.x + ob.width / 2, ob.y + ob.height - 4, { steps: 3 }); await page.waitForTimeout(500);
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.bar"]').click()); await page.waitForTimeout(300);
    const rows = await ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); const sw = p.querySelector('[data-entity="panel.main.settings.cornerSnap"]'), rg = p.querySelector('[data-entity="panel.main.settings.cornerSnapPx"]'); return { sw: sw?.getAttribute('aria-checked'), rg: !!rg, text: p.textContent.includes('Panneaux collés au coin') && p.textContent.includes('Distance de collage') }; });
    check('9d D4: Réglages › Bar: « Panneaux collés au coin » and « Distance de collage »', rows.sw === 'true' && rows.rg && rows.text, JSON.stringify(rows));
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    const en = await ev(() => document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent);
    check('9d D5: English', en.includes('Panels snap to the corner') && en.includes('Snap distance') && en.includes('A panel stands at its module; near a corner, it fuses with it.'));
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('9d: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await ev(() => decklab.checks().filter(c => c.errors.length).length)) === 0);
  }
  // ---- the port campaign (2026-12-11): the v2 content v3 lacked ----
  {
    const st0 = await ev(() => decklab.labState());
    const green = () => ev(() => decklab.checks().filter(c => c.errors.length).map(c => `${c.name}: ${c.errors[0]}`));
    // P1 · the wallpaper and the window faces
    const face = await ev(() => { const ws = [...document.querySelectorAll('[data-out=main] .win')].map(n => n.querySelector('.wb')); const out = getComputedStyle(document.querySelector('[data-out=main]')).backgroundImage; return { face: ws.length > 0 && ws.every(w => w && w.getAttribute('aria-hidden') === 'true' && w.children.length > 0) && ws.some(w => w.textContent.length > 10), wall: /radial-gradient/.test(out) }; });
    check('port P1: the v2 wallpaper is under the windows, and each window shows a face hidden from assistive technology', face.face && face.wall, JSON.stringify(face));
    // P1 · Apparence
    await ev(() => { decklab.setPref('matTint', 'slate'); decklab.setPref('matOpacity', 0.5); decklab.setPref('matBlur', 8); decklab.setPref('edgeLight', 1); }); await page.waitForTimeout(150);
    const mat = await ev(() => { const t = getComputedStyle(document.querySelector('[data-out=main] .matter .tint')).backgroundColor, b = getComputedStyle(document.querySelector('[data-out=main] .matter .wp')).filter, e = getComputedStyle(document.querySelector('[data-out=main] .material .edge')).stroke; return { t, b, e }; });
    check('port P1: Apparence tints the matter, lets the wallpaper through, blurs it and lights its edge', /blur\(8px\)/.test(mat.b) && /0\.5|50%/.test(mat.t) && mat.e !== 'none', JSON.stringify(mat));
    // P1 · the Bar's thickness, the Deck's edge and reservation
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barThick', 48); decklab.setPref('deckEdge', 'right'); decklab.setPref('reserveDeck', true); }); await page.waitForTimeout(500);
    const dk = await ev(() => {
      const v = decklab.views.find(x => x.id === 'main'), T = v.topo, k = v.root.getBoundingClientRect().width / T.w;
      const cards = [...document.querySelectorAll('[data-out=main] .deck .card:not(.token)')].map(n => n.getBoundingClientRect());
      const deckL = Math.min(...cards.map(r => r.left)), wins = [...document.querySelectorAll('[data-out=main] .win')].map(n => n.getBoundingClientRect());
      return { side: T.side, bar: T.out.metrics.thickness, upright: cards.every(r => r.height >= r.width), clear: wins.every(r => r.right <= deckL + 1), k };
    });
    check('port P1: « Épaisseur de la Bar » sets the rail\'s thickness', dk.bar === 48, JSON.stringify(dk));
    check('port P1: the Deck on the right edge, its cards upright, the windows clear of its reserved band', dk.side === 'right' && dk.upright && dk.clear, JSON.stringify(dk));
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(450);
    check('port P1: the Réglages out of a side Deck fit and the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    await ev(() => decklab.setPref('deckEdge', 'left')); await page.waitForTimeout(300);
    check('port P1: the Deck never takes the Bar\'s edge: left on a left Bar goes right', await ev(() => decklab.views.find(x => x.id === 'main').topo.side) === 'right');
    await ev(() => { decklab.setPref('deckEdge', 'auto'); decklab.setPref('reserveDeck', false); }); await page.waitForTimeout(300);
    // P2 · the count badge
    await ev(() => decklab.setPref('stashBadge', false)); await page.waitForTimeout(150);
    check('port P2: « Pastille du nombre » off: no count on a pile', await ev(() => [...document.querySelectorAll('[data-out=main] .deck .stash .count')].every(n => n.textContent === '')));
    await ev(() => decklab.setPref('stashBadge', true));
    // P3 · Mouvements: a tuned duration reaches the flight
    await ev(() => decklab.setPref('motion', { 'desktop.window->deck.stash.card': { dur: 900 } }));
    const tuned = await ev(() => { const reg = decklab.views[0]; return true; });
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.motion"]').click()); await page.waitForTimeout(300);
    const mp = await ev(() => { const p = document.querySelector('[data-entity="panel.main.settings"] .setpage'); return { reset: !!p.querySelector('[data-motreset="desktop.window->deck.stash.card"]'), dur: p.querySelector('[data-entity="panel.main.settings.mot0.dur"]')?.value, rows: p.querySelectorAll('[data-mot]').length }; });
    check('port P3: Mouvements lists every contract with its duration, path and turn; a tuned one shows 900 ms and « Rétablir »', tuned && mp.reset && mp.dur === '900' && mp.rows > 20, JSON.stringify(mp));
    await ev(() => document.querySelector('[data-motreset="desktop.window->deck.stash.card"]').click()); await page.waitForTimeout(250);
    check('port P3: « Rétablir » gives the contract back as declared', await ev(() => !decklab.prefs.motion['desktop.window->deck.stash.card']));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    // P4 · Surfaces: « Reste » holds the Réglages through an outside press; « En sortant » closes them once left
    await ev(() => decklab.setPref('polPanel', 'persist'));
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(400);
    const ob = await page.locator('[data-out=main]').boundingBox();
    await page.mouse.click(ob.x + ob.width * 0.25, ob.y + ob.height * 0.3); await page.waitForTimeout(250);
    check('port P4: « Reste »: an outside press leaves the Réglages open', await ev(() => !!decklab.scene().entities['panel.main.settings']));
    await ev(() => decklab.setPref('polPanel', 'leave'));
    const pr = await page.locator('[data-entity="panel.main.settings"]').boundingBox();
    await page.mouse.move(pr.x + pr.width / 2, pr.y + pr.height / 2, { steps: 3 }); await page.waitForTimeout(200);
    check('port P4: « En sortant »: the pointer in it keeps it', await ev(() => !!decklab.scene().entities['panel.main.settings']));
    await page.mouse.move(ob.x + ob.width * 0.2, ob.y + ob.height * 0.25, { steps: 3 }); await page.waitForTimeout(600);
    check('port P4: « En sortant »: once left, it closes', await ev(() => !decklab.scene().entities['panel.main.settings']));
    await ev(() => decklab.setPref('polPanel', 'outside'));
    // P5 · the focus frame: its colours reach the window and the lines written for hyprland.conf
    await ev(() => { decklab.setPref('borderA', '#87a0f4'); decklab.setPref('borderB', '#ff6a00'); decklab.setPref('borderAngle', 90); }); await page.waitForTimeout(150);
    const fr = await ev(() => ({ bg: getComputedStyle(document.querySelector('[data-out=main] .win.active')).backgroundImage }));
    const conf = await ev(() => { decklab.openSettings('card.main.module.settings'); return true; }) && await (async () => { await page.waitForTimeout(350); await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.windows"]').click()); await page.waitForTimeout(250); return ev(() => document.querySelector('[data-entity="panel.main.settings"] pre.conf')?.textContent || ''); })();
    check('port P5: the focus frame is a gradient of its two colours at its angle on the active window', /linear-gradient\(90deg/.test(fr.bg) && /135, 160, 244/.test(fr.bg), fr.bg.slice(0, 160));
    check('port P5: hyprland.conf gets col.active_border and col.inactive_border', /general:col\.active_border = 0xee87a0f4 0xeeff6a00 90deg/.test(conf) && /general:col\.inactive_border = 0xee/.test(conf), conf.split('\n').filter(l => /col\./.test(l)).join(' | '));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    // P5 · the frame's thickness
    await ev(() => decklab.setPref('frame', 20)); await page.waitForTimeout(300);
    check('port P5: « Épaisseur du cadre » sets the frame around the screen', await ev(() => decklab.store.frame('main').insets.bottom === 20 && decklab.scene().outputs.main.metrics.border === 20));
    await ev(() => decklab.setPref('frame', 10));
    // P5 · the flights' tempo and the turn
    await ev(() => { decklab.setPref('flightMs', 640); decklab.setPref('flip', false); });
    const fl = await ev(() => { const F = decklab.views.find(x => x.id === 'main').flights, a = F.contract('desktop.window', 'deck.stash.card'), b = F.contract('deck.hand.card', 'desktop.window'); return { dur: a && a.dur, turn: b && b.turn }; });
    check('port P5: « Durée des vols » 640 ms doubles every flight; « La carte se retourne » off lands a card unturned', fl.dur === 680 && fl.turn === 'none', JSON.stringify(fl));
    await ev(() => { decklab.setPref('flightMs', 320); decklab.setPref('flip', true); });
    // P6 · hidden until the edge
    await page.mouse.move(ob.x + ob.width * 0.4, ob.y + ob.height * 0.3, { steps: 2 });
    await ev(() => decklab.setPref('deckHides', true)); await page.waitForTimeout(1400);
    const hid = await ev(() => { const v = decklab.views.find(x => x.id === 'main'); return { show: v.deckShow, inert: document.querySelector('[data-out=main] .deck').hasAttribute('inert') }; });
    check('port P6: « Masqué jusqu\'au bord »: away from its edge the Deck withdraws, inert', hid.show === 0 && hid.inert, JSON.stringify(hid));
    await page.mouse.move(ob.x + ob.width * 0.4, ob.y + ob.height - 2, { steps: 3 }); await page.waitForTimeout(700);
    const up = await ev(() => { const v = decklab.views.find(x => x.id === 'main'); return { show: v.deckShow, inert: document.querySelector('[data-out=main] .deck').hasAttribute('inert') }; });
    check('port P6: the pointer at the edge brings it up', up.show === 1 && !up.inert, JSON.stringify(up));
    check('port P6: the live checks stay green with a withdrawing Deck', (await green()).length === 0, JSON.stringify(await green()));
    await ev(() => decklab.setPref('deckHides', false));
    // P7 · the envelope glides from one module to the next, its content on a strip (Q-32)
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); decklab.setPref('envGlide', true); decklab.setPref('tempo', 0.5); }); await page.waitForTimeout(200);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(500);
    const gl = await ev(() => new Promise(res => {
      const out = []; document.querySelector('[data-entity="mod.main.clock"]').click();
      const t0 = performance.now(), tick = () => { const n = document.querySelector('[data-out=main] .envelope'), r = n.getBoundingClientRect(), v = decklab.views.find(x => x.id === 'main');
        out.push({ t: performance.now() - t0, top: v.envX ? v.envX.current().ba : null, h: r.height, old: !!n.querySelector(':scope > .envold'), glide: !!v.glide, oldHidden: n.querySelector(':scope > .envold')?.getAttribute('aria-hidden') === 'true' });
        if (performance.now() - t0 < 1000) requestAnimationFrame(tick); else res(out); }; requestAnimationFrame(tick); }));
    const mid = gl.filter(x => x.glide), tops = new Set(mid.map(x => Math.round(x.top)));
    check('port P7: from one module to the next the envelope glides on its springs (its matter between the two places), not a cut', mid.length > 5 && tops.size > 3, JSON.stringify(gl.slice(0, 3)));
    check('port P7: its old content passes on a strip, hidden from assistive technology, and leaves when it lands', mid.every(x => x.old && x.oldHidden) && !gl.at(-1).old && !gl.at(-1).glide, JSON.stringify(gl.at(-1)));
    check('port P7: landed, the live checks are green', (await green()).length === 0, JSON.stringify(await green()));
    await ev(() => { decklab.setPref('envGlide', false); decklab.setPref('tempo', 1); });
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(60);
    check('port P7: « Glissement du panneau » off: a cut, as before', await ev(() => !decklab.views.find(x => x.id === 'main').glide && !document.querySelector('[data-out=main] .envelope > .envold')));
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(200);
    // P8 · the modules' form (Q-33): tokens by default, cards, one menu token, « selon la place »
    const mods = () => ev(() => [...document.querySelectorAll('[data-out=main] .deck > .deckmodule')].map(n => ({ id: n.dataset.entity, kind: n.dataset.kind, tok: n.classList.contains('token'), w: Math.round(parseFloat(n.style.width)), h: Math.round(parseFloat(n.style.height)), r: n.style.borderRadius })));
    const m0 = await mods();
    check('port P8: by default the Deck\'s modules are round tokens', m0.length === 3 && m0.every(m => m.tok && m.w === m.h && parseFloat(m.r) * 2 >= m.w - 1), JSON.stringify(m0));
    await ev(() => decklab.setPref('moduleForm', 'cards')); await page.waitForTimeout(500);
    const m1 = await mods();
    check('port P8: « Cartes »: the modules are cards, the hand\'s size', m1.length === 3 && m1.every(m => !m.tok && m.w === 48 && m.h === 67), JSON.stringify(m1));
    await ev(() => decklab.setPref('tokScale', 1)); await ev(() => decklab.setPref('moduleForm', 'tokens')); await page.waitForTimeout(500);
    check('port P8: « Taille des jetons » sizes them', (await mods()).every(m => m.tok && m.w === 48), JSON.stringify(await mods()));
    await ev(() => decklab.setPref('tokScale', 0.4)); await page.waitForTimeout(500);
    check('port P8: … never under the minimum target (32 px)', (await mods()).every(m => m.w === 32), JSON.stringify(await mods()));
    await ev(() => decklab.setPref('tokScale', 0.66)); await ev(() => decklab.setPref('moduleForm', 'menu')); await page.waitForTimeout(500);
    const m2 = await mods(), kbDeck = await ev(() => { const s = decklab.scene(); return Object.values(s.entities).filter(e => e.within === 'deck.main' && !e.inMenu).map(e => e.kind); });
    check('port P8: « Bouton + menu »: one token stands for the modules, which leave the row and the keyboard\'s path', m2.length === 1 && m2[0].kind === 'modmenu' && m2[0].tok && !kbDeck.includes('deckmodule'), JSON.stringify({ m2, kbDeck }));
    check('port P8: … the scene\'s checks hold (the modules keep their orders)', (await green()).length === 0, JSON.stringify(await green()));
    await ev(() => document.querySelector('[data-entity="modmenu.main"]').click()); await page.waitForTimeout(400);
    const rowsM = await ev(() => [...document.querySelectorAll('[data-out=main] .sheet .mi')].map(n => n.textContent.trim()));
    check('port P8: its sheet lists the modules', JSON.stringify(rowsM) === JSON.stringify(['Dictée', 'Réglages', 'Applications']), JSON.stringify(rowsM));
    await ev(() => [...document.querySelectorAll('[data-out=main] .sheet .mi')].find(n => n.textContent.includes('Réglages')).click()); await page.waitForTimeout(500);
    check('port P8: a row plays its module (Réglages open)', await ev(() => Object.values(decklab.scene().entities).some(e => e.kind === 'panel' && e.output === 'main')));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(300);
    await ev(() => { decklab.setPref('moduleForm', 'context'); decklab.setPref('cardSize', 72); }); await page.waitForTimeout(500);
    const ctxFew = (await mods()).map(m => m.kind);
    await ev(() => decklab.setPref('ctxShare', 0.3)); await page.waitForTimeout(500);
    const ctxMany = (await mods()).map(m => m.kind);
    check('port P8: « Selon la place »: tokens while the Deck has room, the menu once the hand and the cache crowd it', ctxFew.length === 3 && ctxFew.every(k => k === 'deckmodule') && ctxMany.length === 1 && ctxMany[0] === 'modmenu', JSON.stringify({ ctxFew, ctxMany }));
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(200);
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.deck"]').click()); await page.waitForTimeout(400);
    check('port P8: Réglages › Deck › Modules, in English', await ev(() => { const t = document.querySelector('[data-entity="panel.main.settings"] .setpage').textContent; return /Module form/.test(t) && /By room/.test(t) && /Token size/.test(t) && /Menu threshold/.test(t); }));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(200);
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(200);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(500);
    // P9 · ivory, the v2's light tint as a full theme (Q-34)
    const theme = () => ev(() => { const r = document.documentElement, cs = getComputedStyle(r); return { theme: r.dataset.theme, surface: cs.getPropertyValue('--surface').trim(), ink: cs.getPropertyValue('--ink').trim(), scheme: cs.colorScheme }; });
    const th0 = await theme();
    await ev(() => decklab.setPref('matTint', 'ivory')); await page.waitForTimeout(400);
    const th1 = await theme();
    check('port P9: « Ivoire » switches every token to the light theme, at once', th0.theme === 'dark' && th1.theme === 'ivory' && th1.surface === '#f4efe6' && th1.ink === '#1b1a20' && th1.scheme === 'light', JSON.stringify({ th0, th1 }));
    check('port P9: … and the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    await shot('port-p9-ivory');
    await ev(() => decklab.setPref('matTint', 'graphite')); await page.waitForTimeout(300);
    check('port P9: « Graphite » brings the dark theme back', JSON.stringify(await theme()) === JSON.stringify(th0), JSON.stringify(await theme()));
    // P10 · the keyboard on the shell (Q-35)
    const lw = await ev(() => { const ws = [...document.querySelectorAll('[data-out=main] .win')].map(n => ({ n, r: n.getBoundingClientRect() })).sort((a, b) => a.r.left - b.r.left || b.r.bottom - a.r.bottom)[0]; return { x: ws.r.left + ws.r.width / 2, y: ws.r.top + ws.r.height / 2 }; });
    await page.mouse.click(lw.x, lw.y); await page.waitForTimeout(200);
    const wf = await ev(() => decklab.wm.focus);
    await page.keyboard.press('Alt+ArrowLeft'); await page.waitForTimeout(250);
    const inBar = await ev(() => !!document.activeElement?.closest('.bar') && document.activeElement.matches('.module'));
    check('port P10: Super+← from the leftmost window reaches the Bar', inBar, JSON.stringify(await ev(() => document.activeElement?.dataset?.entity)));
    const ring = await ev(() => getComputedStyle(document.activeElement).boxShadow);
    check('port P10: the shell\'s focus frame is drawn there (on by default)', /inset/.test(ring), ring);
    await ev(() => decklab.setPref('shellRing', false)); await page.waitForTimeout(150);
    const sel = await ev(() => { const cs = getComputedStyle(document.activeElement); return { sh: cs.boxShadow, bg: cs.backgroundImage, c: cs.color }; });
    check('port P10: « Cadre de focus sur le shell » off: no frame, the selection keeps its matter', !/inset/.test(sel.sh) && /gradient/.test(sel.bg), JSON.stringify(sel));
    await ev(() => decklab.setPref('shellRing', true));
    await page.keyboard.press('ArrowRight'); await page.waitForTimeout(200);
    check('port P10: an arrow inwards gives the keys back to the window', await ev(w => !document.activeElement?.closest('.bar') && decklab.wm.focus === w, wf));
    await page.keyboard.press('Alt+ArrowDown'); await page.waitForTimeout(250);
    const inDeck = await ev(() => !!document.activeElement?.closest('.deck'));
    check('port P10: Super+↓ from a window at the bottom reaches the Deck', inDeck, JSON.stringify(await ev(() => document.activeElement?.dataset?.entity)));
    await page.keyboard.press('ArrowUp'); await page.waitForTimeout(200);
    await ev(() => decklab.setPref('shellInGraph', false)); await page.waitForTimeout(100);
    await page.keyboard.press('Alt+ArrowLeft'); await page.waitForTimeout(250);
    check('port P10: « Les flèches atteignent la Bar et le Deck » off: the arrow stays among the windows', await ev(() => !document.activeElement?.closest('.bar')));
    await ev(() => decklab.setPref('shellInGraph', true));
    // the Session cube: hand-drawn (a written exception to Tabler), its lid lifts as the session opens
    const cube = () => ev(() => { const g = document.querySelector('[data-out=main] .bar .gx [data-cube]'); return g && { cube: g.getAttribute('transform') || '', lid: g.querySelector('[data-lid]').getAttribute('transform') || '' }; });
    const cb0 = await cube();
    await ev(() => document.querySelector('[data-entity="mod.main.session"]').click()); await page.waitForTimeout(500);
    const cb1 = await cube();
    check('port P10: the Session cube lifts its lid while the session is open (« Couvercle », the default)', cb0 && /^$|translate\(-?0\.00 -?0\.00\) rotate\(-?0\.00/.test(cb0.lid) && /rotate\(-1[34]/.test(cb1.lid) && !cb1.cube, JSON.stringify({ cb0, cb1 }));
    await ev(() => decklab.setPref('logoAnim', 'spin')); await page.waitForTimeout(400);
    const cb2 = await cube();
    check('port P10: « Rotation » turns it a sixth of a turn', /rotate\(5\d|rotate\(60/.test(cb2.cube) && !cb2.lid, JSON.stringify(cb2));
    await ev(() => decklab.setPref('logoAnim', 'none')); await page.waitForTimeout(300);
    const cb3 = await cube();
    check('port P10: « Aucune » keeps it still', /rotate\(0\.00/.test(cb3.lid) || (!cb3.lid && !cb3.cube) || /translate\(-?0\.00 -?0\.00\) rotate\(-?0\.00/.test(cb3.lid), JSON.stringify(cb3));
    await ev(() => document.querySelector('[data-entity="mod.main.session"]').click()); await page.waitForTimeout(300);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(500);
    // P8 · the tokens lie overlapped at rest, and fan out when approached (the v2's modSpread)
    await page.mouse.move(700, 200); await page.waitForTimeout(600);
    const tokX = () => ev(() => [...document.querySelectorAll('[data-out=main] .deck > .deckmodule')].map(n => n.getBoundingClientRect()).sort((a, b) => a.left - b.left).map(r => [r.left, r.width]));
    const rest = await tokX();
    check('port P8: at rest the tokens overlap (« Jetons serrés au repos »)', rest.length === 3 && rest[1][0] - rest[0][0] < rest[0][1] * 0.8, JSON.stringify(rest));
    await page.mouse.move(rest[1][0] + rest[1][1] / 2, (await ev(() => document.querySelector('[data-out=main] .deck > .deckmodule').getBoundingClientRect().top)) + 8, { steps: 4 }); await page.waitForTimeout(700);
    const fan = await tokX();
    check('port P8: approached, they fan out apart', fan[1][0] - fan[0][0] >= fan[0][1], JSON.stringify(fan));
    // P12 · the name over a hovered card (the v2's tab); the tokens close first, or the cards slide from under the pointer
    await page.mouse.move(700, 200, { steps: 2 }); await page.waitForTimeout(600);
    const c0 = await ev(() => { const n = document.querySelector('[data-out=main] .deck > .card[data-kind=card]'), r = n.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, name: n.querySelector('.nm').textContent }; });
    await page.mouse.move(c0.x, c0.y, { steps: 4 }); await page.waitForTimeout(500);
    const tb = await ev(() => { const t = document.querySelector('[data-out=main] .cardtab'); return t && { shown: !t.hidden, text: t.textContent, hidden: t.getAttribute('aria-hidden') }; });
    check('port P12: a hovered card carries its name above it, hidden from assistive technology', tb?.shown && tb.text === c0.name && tb.hidden === 'true', JSON.stringify({ tb, c0 }));
    check('port P12: … in the Deck\'s matter: the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    await shot('port-p12-tab');
    await page.mouse.move(700, 200, { steps: 3 }); await page.waitForTimeout(400);
    check('port P12: it goes when the pointer leaves', await ev(() => document.querySelector('[data-out=main] .cardtab').hidden));
    // P11 · the tray, its menus, the OSD, the quick settings and the music
    await ev(() => decklab.setPref('barReveal', 'always')); await page.waitForTimeout(400);
    const trays = await ev(() => [...document.querySelectorAll('[data-out=main] .bar .trayitem')].map(n => n.dataset.entity));
    check('port P11: the Bar shows a running tray app\'s icon, before the status module', JSON.stringify(trays) === JSON.stringify(['tray.main.music', 'tray.main.chat']) && await ev(() => { const ns = [...document.querySelectorAll('[data-out=main] .bar > *')].sort((a, b) => +a.style.order - +b.style.order).map(n => n.dataset.entity); return ns.indexOf('tray.main.chat') + 1 === ns.indexOf('mod.main.status'); }), JSON.stringify(trays));
    await ev(() => document.querySelector('[data-entity="tray.main.music"]').click()); await page.waitForTimeout(400);
    const trow = await ev(() => [...document.querySelectorAll('[data-out=main] .envelope .eb')].map(n => n.textContent.trim()));
    check('port P11: its menu shows, plays (the music) and quits', await ev(() => decklab.scene().entities['env.main']?.tab === 'tray:music') && trow.length === 3 && trow[1] === 'Lecture' && /^Quitter \(\d+ fenêtres?\)$/.test(trow[2]), JSON.stringify(trow));
    await ev(() => document.querySelector('[data-entity="env.main.mute"]').click()); await page.waitForTimeout(300);
    check('port P11: « Lecture » plays the music (the clock\'s media row follows)', await ev(() => decklab.scene().entities['mod.main.clock'].state?.playing === true && !decklab.scene().entities['env.main']));
    await ev(() => document.querySelector('[data-entity="tray.main.chat"]').click()); await page.waitForTimeout(300);
    await ev(() => document.querySelector('[data-entity="env.main.quit"]').click()); await page.waitForTimeout(400);
    check('port P11: « Quitter » closes its windows, and its icon leaves the Bar', await ev(() => !Object.values(decklab.wm.windows).some(w => w.app === 'chat') && !document.querySelector('[data-entity="tray.main.chat"]')));
    check('port P11: … the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    const sb2 = await ev(() => { const r = document.querySelector('[data-entity="mod.main.status"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    const vol0 = await ev(() => decklab.scene().entities['mod.main.status'].state.volume);
    await page.mouse.move(sb2.x, sb2.y); await page.mouse.wheel(0, -100); await page.waitForTimeout(350);
    const osd = await ev(() => ({ tab: decklab.scene().entities['env.main']?.tab, vol: decklab.scene().entities['mod.main.status'].state.volume, text: document.querySelector('[data-out=main] .envelope .osd output')?.textContent, live: document.querySelector('[data-out=main] .envelope .osd')?.getAttribute('role') }));
    check('port P11: the wheel over the status module raises the volume; the OSD shows the level', osd.tab === 'osd' && osd.vol === vol0 + 5 && osd.text === `${vol0 + 5} %` && osd.live === 'status', JSON.stringify(osd));
    await shot('port-p11-osd');
    await page.waitForTimeout(1500);
    check('port P11: … for a moment (1.3 s)', await ev(() => !decklab.scene().entities['env.main']));
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(400);
    const qs = await ev(() => [...document.querySelectorAll('[data-out=main] .envelope [data-action]')].map(n => n.dataset.action));
    check('port P11: the quick settings: the radios, « Ne pas déranger », mute, volume, brightness', ['status.wifi', 'status.bt', 'status.dnd', 'status.mute', 'status.voldown', 'status.volup', 'status.bridown', 'status.briup'].every(a => qs.includes(a)), JSON.stringify(qs));
    await ev(() => document.querySelector('[data-entity="env.main.dnd"]').click()); await page.waitForTimeout(200);
    check('port P11: « Ne pas déranger » there is the centre\'s', await ev(() => decklab.prefs.dnd === true && document.querySelector('[data-entity="env.main.dnd"]').getAttribute('aria-checked') === 'true'));
    await ev(() => document.querySelector('[data-entity="env.main.dnd"]').click()); await page.waitForTimeout(200);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(300);
    await page.mouse.move(700, 300); await page.waitForTimeout(200); // (the pointer left on the status module would carry the envelope back there by a dwell)
    await ev(() => document.querySelector('[data-entity="mod.main.clock"]').click()); await page.waitForTimeout(400);
    check('port P11: the clock\'s panel carries the music', await ev(() => /Musique/.test(document.querySelector('[data-out=main] .envelope .media')?.textContent || '') && !!document.querySelector('[data-entity="env.main.media.play"]')));
    await ev(() => document.querySelector('[data-entity="mod.main.clock"]').click()); await page.waitForTimeout(300);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(600);
    // P13 · the cache's other v2 forms (Q-36): a sleeve, spines, a row
    await ev(() => decklab.setPref('barReveal', 'hover')); await page.mouse.move(700, 200);
    const opened13 = [];
    for (const c of ['card.main.1', 'card.main.2', 'card.main.1']) { await page.locator(`[data-entity="${c}"]`).click({ modifiers: ['Shift'] }); await page.waitForTimeout(350); opened13.push(await ev(() => decklab.wm.focus)); }
    for (const id of opened13) { await ev(i => { decklab.wm.focus = i; decklab.act(Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.output === 'main' && e.app === decklab.wm.windows[i].app).id, 'stash'); }, id); await page.waitForTimeout(450); }
    await page.mouse.move(700, 200); await page.waitForTimeout(300);
    const nStash = await ev(() => decklab.wm.stash.length);
    const fanOf = () => ev(() => [...document.querySelectorAll('[data-out=main] .deck > .stash')].map(n => ({ id: n.dataset.entity, fanned: n.classList.contains('fanned'), hid: n.querySelector('.fan')?.getAttribute('aria-hidden'), w: n.offsetWidth, h: n.offsetHeight, fc: [...n.querySelectorAll('.fan .fc')].map(c => [c.offsetLeft, c.offsetWidth]) })));
    await ev(() => decklab.setPref('stashForm', 'sleeve')); await page.waitForTimeout(600);
    const sl = await fanOf(), st13 = sl[0]?.fc || [];
    check('port P13: « Une pochette »: one pile, its windows fanned (half of each shows), hidden from assistive technology', sl.length === 1 && sl[0].fanned && sl[0].hid === 'true' && st13.length === nStash && nStash >= 3 && st13[1][0] - st13[0][0] < st13[0][1] * 0.6, JSON.stringify({ sl, nStash }));
    check('port P13: … the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    const pr13 = await ev(() => { const r = document.querySelector('[data-out=main] .deck > .stash').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await page.mouse.move(pr13.x, pr13.y, { steps: 4 }); await page.waitForTimeout(700);
    const op = (await fanOf())[0].fc;
    check('port P13: « S\'ouvre au survol »: approached, the windows move apart', op[1][0] - op[0][0] >= op[0][1], JSON.stringify(op));
    await shot('port-p13-sleeve-open');
    await page.mouse.move(700, 200, { steps: 3 }); await page.waitForTimeout(600);
    await ev(() => decklab.setPref('stashForm', 'spines')); await page.waitForTimeout(600);
    const sp = await fanOf();
    check('port P13: « Des tranches »: spines 9 px wide at rest; the pile never under the minimum target', sp.length === 1 && sp[0].fc.every(([, w]) => Math.round(w) === 9) && sp[0].w >= 32, JSON.stringify(sp));
    await ev(() => decklab.setPref('stashForm', 'row')); await page.waitForTimeout(600);
    const rw = await fanOf(), apps13 = await ev(() => new Set(decklab.wm.stash.map(i => decklab.wm.windows[i].app)).size);
    check('port P13: « Une rangée »: one pile per app, uncapped, each fanned', rw.length === apps13 && rw.every(p => p.fanned) && (await green()).length === 0, JSON.stringify({ rw, apps13, g: await green() }));
    await ev(() => decklab.setPref('stashForm', 'pile')); await page.waitForTimeout(300);
    // P14 · one panel per module (the v2's A) beside the one envelope (B)
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); decklab.setPref('barPanels', 'perModule'); }); await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="mod.main.clock"]').click()); await page.waitForTimeout(300);
    const stb = await ev(() => { const r = document.querySelector('[data-entity="mod.main.status"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    await page.mouse.move(stb.x, stb.y, { steps: 3 }); await page.waitForTimeout(500);
    check('port P14: « Un par module »: once open, hovering another module does not move the panel (only a click opens another)', await ev(() => decklab.scene().entities['env.main']?.tab === 'clock'));
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(80);
    check('port P14: … a click opens the other afresh: no glide, no strip', await ev(() => decklab.scene().entities['env.main']?.tab === 'status' && !decklab.views.find(x => x.id === 'main').glide && !document.querySelector('[data-out=main] .envelope > .envold')));
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(200);
    await ev(() => decklab.setPref('barPanels', 'envelope')); await page.mouse.move(700, 300); await page.waitForTimeout(200);
    await ev(() => document.querySelector('[data-entity="mod.main.clock"]').click()); await page.waitForTimeout(300);
    await page.mouse.move(stb.x, stb.y, { steps: 3 }); await page.waitForTimeout(500);
    check('port P14: « Une enveloppe » (default): once open, a dwell on another module moves it there, even with panels on a click (the v2\'s B)', await ev(() => decklab.scene().entities['env.main']?.tab === 'status'));
    await ev(() => decklab.scene().entities['env.main'] && document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(200);
    // P15 · the cards' inset from the edge, and the shape kept
    const foot = () => ev(() => { const o = document.querySelector('[data-out=main]').getBoundingClientRect(), c = document.querySelector('[data-out=main] .deck > .card[data-kind=card]').getBoundingClientRect(); return o.bottom - c.bottom; });
    const f0 = await foot();
    await ev(() => decklab.setPref('deckPad', 20)); await page.waitForTimeout(600);
    const f1 = await foot();
    check('port P15: « Retrait des cartes du bord » raises the cards from the edge (screen px: the cards are drawn scaled)', f1 > f0 * 1.3, JSON.stringify({ f0, f1 }));
    await ev(() => decklab.setPref('shapeHole', 30)); await page.waitForTimeout(200);
    check('port P15: the shape\'s radii are settings, kept', await ev(() => decklab.shape.holeRadius === 30 && JSON.parse(localStorage.getItem('decklabv3.prefs')).prefs.shapeHole === 30));
    check('port P15: … the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    // ---- 10 · M2: every surface comes out of its module and goes back into it ----
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); decklab.setPref('tempo', 0.5); }); await page.waitForTimeout(300);
    const exSample = (ms) => ev(ms => new Promise(res => {
      const out = [], v = decklab.views.find(x => x.id === 'main'), t0 = performance.now();
      const tick = () => { const x = v.envX, g = v.envGhosts[0]; out.push({ t: performance.now() - t0, open: x && { w: x.current().mb - x.current().ma, d: x.current().depth }, ghost: g && { d: g.x.current().depth, inert: g.node.inert, hidden: g.node.getAttribute('aria-hidden'), ent: g.node.querySelectorAll('[data-entity]').length } });
        if (performance.now() - t0 < ms) requestAnimationFrame(tick); else res(out); };
      requestAnimationFrame(tick); }), ms);
    const modW = await ev(() => { const r = document.querySelector('[data-entity="mod.main.status"]').getBoundingClientRect(), k = document.querySelector('[data-out=main]').getBoundingClientRect().width / 1920; return Math.max(r.width, r.height) / k; });
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click());
    const opx = await exSample(700);
    const first = opx.find(o => o.open), last = opx.at(-1).open, ds = opx.filter(o => o.open).map(o => o.open.d);
    check('10 · M2: the envelope comes out of its module: its neck starts at the module\'s length, its depth at the edge', first && first.open.d < last.d * 0.35 && first.open.w < modW * 1.6 + 30, JSON.stringify({ first, last, modW }));
    check('10 · M2: … its depth rises through the frames and lands (a motion, not a cut)', new Set(ds.map(Math.round)).size > 6 && Math.abs(ds.at(-1) - last.d) < 0.5 && opx.at(-1).open.w > first.open.w + 40, JSON.stringify(ds.slice(0, 8)));
    check('10 · M2: … landed, the live checks are green', (await green()).length === 0, JSON.stringify(await green()));
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click());
    // tempo 0.5, the default spring (souple, ζ 0.8) needs ≈ 0.9 s to bring 260 px home: watch for 2 s
    const cl = await exSample(2000), gs = cl.filter(o => o.ghost);
    check('10 · M2: closed, its face goes back into the module as a ghost: inert, hidden from assistive technology, no entity left', gs.length > 4 && gs.every(o => o.ghost.inert && o.ghost.hidden === 'true' && o.ghost.ent === 0) && !(await ev(() => decklab.scene().entities['env.main'])), JSON.stringify(gs[0]));
    check('10 · M2: … its depth goes home, and then the ghost is gone', gs.length > 1 && gs.at(-1).ghost.d < gs[0].ghost.d && !cl.at(-1).ghost && (await ev(() => !document.querySelector('[data-out=main] .surfaces > .ghost'))), JSON.stringify(cl.at(-1)));
    // an interruption: reopened while it goes home, it turns where it is
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(700);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(60);
    const mid2 = await ev(() => decklab.views.find(x => x.id === 'main').envGhosts[0]?.x.current().depth);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click());
    const re = await exSample(120);
    check('10 · M2: reopened while it goes home, it turns from where it is (no jump back to the edge)', mid2 > 5 && re[0].open && re[0].open.d > mid2 * 0.5, JSON.stringify({ mid2, re0: re[0] }));
    await page.waitForTimeout(600);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(900);
    // a panel per module: the old one goes home while the next comes out of its own
    await ev(() => decklab.setPref('barPanels', 'perModule'));
    await ev(() => document.querySelector('[data-entity="mod.main.clock"]').click()); await page.waitForTimeout(700);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click());
    const pm = await exSample(200);
    check('10 · M2: « Un par module »: the clock\'s panel goes home while the status panel comes out of its own module (two necks at once)', pm.some(o => o.ghost && o.open), JSON.stringify(pm[3]));
    await page.waitForTimeout(700);
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(900);
    await ev(() => decklab.setPref('barPanels', 'envelope'));
    // reduced motion: at once, no ghost
    await ev(() => decklab.setPref('reducedMotion', 'always'));
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(40);
    const rm = await ev(() => { const v = decklab.views.find(x => x.id === 'main'); return v.envX && Math.abs(v.envX.current().depth - v.envX.dst.depth) < 0.01; });
    await ev(() => document.querySelector('[data-entity="mod.main.status"]').click()); await page.waitForTimeout(40);
    check('10 · M2: reduced motion: the envelope is there at once and gone at once, without a ghost', rm && (await ev(() => !document.querySelector('[data-out=main] .surfaces > .ghost'))));
    await ev(() => decklab.setPref('reducedMotion', 'system'));
    // the Deck: a sheet out of its card
    await ev(() => decklab.openSheet('card.main.1')); await page.waitForTimeout(40);
    const sh0 = await ev(() => { const v = decklab.views.find(x => x.id === 'main'), E = v.ext.get('sheet.card.main.1'), c = v.last.geo[0]; return E && { a: E.x.current().a, b: E.x.current().b, top: E.x.current().top, dst: E.x.dst, cu: c.u, ca: c.a }; });
    const sheetLanded = () => { const E = decklab.views.find(x => x.id === 'main').ext.get('sheet.card.main.1'); return E && E.x.current().top === E.x.dst.top; };
    await page.waitForFunction(sheetLanded, null, { timeout: 2000 }).catch(() => {});
    check('10 · M2: a sheet comes out of its card: narrow and low at first, its place once landed', sh0 && sh0.b - sh0.a < sh0.dst.b - sh0.dst.a && sh0.top < sh0.dst.top && (await ev(() => { const E = decklab.views.find(x => x.id === 'main').ext.get('sheet.card.main.1'); return E && E.x.current().top === E.x.dst.top; })), JSON.stringify(sh0));
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('.sheet') && !decklab.views.find(x => x.id === 'main').ext.size, null, { timeout: 2000 }).catch(() => {});
    check('10 · M2: … and goes back into it: no sheet, no ghost, the live checks green', await ev(() => !document.querySelector('.sheet') && !decklab.views.find(x => x.id === 'main').ext.size) && (await green()).length === 0, JSON.stringify(await green()));
    // every other surface: out of where it comes from, back into it (the panel, the AppStack, the name over a card, the toast, the OSD)
    const extOf = id => ev(id => { const E = decklab.views.find(x => x.id === 'main').ext.get(id); return E ? { ...E.x.current(), src: E.x.src, dst: E.x.dst, closing: E.x.closing } : null; }, id);
    const until = (fn, arg, ms = 2000) => page.waitForFunction(fn, arg, { timeout: ms }).then(() => true, () => false);
    const extLanded = id => until(id => { const E = decklab.views.find(x => x.id === 'main').ext.get(id), c = E && E.x.current(); return c && !E.x.closing && c.a === E.x.dst.a && c.b === E.x.dst.b && c.top === E.x.dst.top; }, id);
    const extGone = id => until(id => !decklab.views.find(x => x.id === 'main').ext.has(id), id);
    const blockSurfaces = [
      ['the settings panel', 'panel.main.settings', true, () => ev(() => decklab.openSettings('card.main.module.settings')), () => ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click())],
      ['the AppStack', 'appstack.main', true, () => ev(() => decklab.toggleAppStack('main')), () => ev(() => decklab.toggleAppStack('main'))],
      ['the name over a card', 'cardtab.main', false, async () => {
        await page.mouse.move(700, 200, { steps: 2 }); await page.waitForTimeout(600);
        const c = await ev(() => { const r = document.querySelector('[data-out=main] .deck > .card[data-kind=card]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
        await page.mouse.move(c.x, c.y, { steps: 2 });
      }, () => page.mouse.move(700, 200, { steps: 2 })],
    ];
    for (const [name, id, narrow, open, close] of blockSurfaces) {
      await open(); await page.waitForTimeout(40);
      const e0 = await extOf(id), landedOk = await extLanded(id);
      // the name over a card is narrower than its card: only its depth starts low, nearer its foot than its place
      check(`10 · M2: ${name} comes out of where it comes from: ${narrow ? 'narrow and ' : ''}low at first, its place once landed`, !!e0 && (!narrow || e0.b - e0.a < e0.dst.b - e0.dst.a) && e0.top < e0.dst.top && e0.top - e0.src.top < (e0.dst.top - e0.src.top) / 2 && landedOk, JSON.stringify(e0));
      const up = await extOf(id);
      await close(); await page.waitForTimeout(60);
      const c0 = await extOf(id), goneOk = await extGone(id);
      check(`10 · M2: … ${name} goes back into it, then is gone, the live checks green`, !!c0 && c0.closing && !!up && c0.top < up.top && goneOk && (await green()).length === 0, JSON.stringify({ c0, up, green: await green() }));
    }
    // the toast: out of the band at its place, back into it when it leaves on its own
    await ev(() => decklab.notify({ app: 'mail', title: 'Courrier', body: 'Un message.' }, { out: 'main' })); await page.waitForTimeout(40);
    const toastOf = () => ev(() => { const v = decklab.views.find(x => x.id === 'main'), x = v.toastX, g = v.toastGhosts[0]?.x; return { live: x && { ...x.current(), dst: x.dst }, ghost: g && { ...g.current(), closing: g.closing } }; });
    const t0x = (await toastOf()).live;
    const tLanded = await until(() => { const x = decklab.views.find(v => v.id === 'main').toastX, c = x && x.current(); return c && c.a === x.dst.a && c.b === x.dst.b && c.depth === x.dst.depth; }, null);
    check('10 · M2: the toast comes out of the band: narrow and low at first, its place once landed', !!t0x && t0x.b - t0x.a < t0x.dst.b - t0x.dst.a && t0x.depth < t0x.dst.depth && tLanded, JSON.stringify(t0x));
    const tLeft = await until(() => !decklab.scene().entities['toast.main'], null, 12000); await page.waitForTimeout(60);
    const tg = (await toastOf()).ghost;
    const tGone = await until(() => { const v = decklab.views.find(x => x.id === 'main'); return !v.toastX && !v.toastGhosts.length; }, null);
    check('10 · M2: … it leaves back into the band, then is gone', tLeft && !!tg && tg.closing && tGone, JSON.stringify(tg));
    // the OSD: the wheel over the status module; the level comes out of the module and goes back into it
    const sm = await ev(() => { const r = document.querySelector('[data-out=main] .bar .module[data-module="status"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
    const envOf = () => ev(() => { const v = decklab.views.find(x => x.id === 'main'), x = v.envX, g = v.envGhosts[0]?.x; return { tab: decklab.scene().entities['env.main']?.tab, live: x && { ...x.current(), dst: x.dst }, ghost: g && { ...g.current(), closing: g.closing } }; });
    await page.mouse.move(sm.x, sm.y);
    // the wheel, then the first frames after it, read in the page
    const firstFrames = ev(() => new Promise(res => { const v = decklab.views.find(x => x.id === 'main'), t0 = performance.now(); const tick = () => { const x = v.envX; if (x || performance.now() - t0 > 1500) requestAnimationFrame(() => res({ tab: decklab.scene().entities['env.main']?.tab, live: x && { ...x.current(), dst: x.dst } })); else requestAnimationFrame(tick); }; requestAnimationFrame(tick); }));
    await page.mouse.wheel(0, -100);
    const o0 = await firstFrames;
    const oLanded = await until(() => { const x = decklab.views.find(v => v.id === 'main').envX; return x && x.current().depth === x.dst.depth; }, null);
    check('10 · M2: the OSD comes out of the status module: its depth low at first, landed', o0.tab === 'osd' && !!o0.live && o0.live.depth < o0.live.dst.depth * 0.35 && oLanded, JSON.stringify(o0));
    await page.mouse.move(700, 200);
    const oLeft = await until(() => !decklab.scene().entities['env.main'], null, 4000); await page.waitForTimeout(60);
    const og = (await envOf()).ghost;
    const oGone = await until(() => { const v = decklab.views.find(x => x.id === 'main'); return !v.envX && !v.envGhosts.length; }, null);
    check('10 · M2: … after its moment it goes back into the module, then is gone', oLeft && !!og && og.closing && oGone && (await green()).length === 0, JSON.stringify({ og, green: await green() }));
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(600);
    check('port: the lab is back as it was, the live checks green', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await green()).length === 0, JSON.stringify(await green()));
  }

  // ---- 10 · M3: the matter in WebGL, painted from the hole's field ----
  {
    const st0 = await ev(() => decklab.labState());
    const green = () => ev(() => decklab.checks().filter(c => c.errors.length).map(c => `${c.name}: ${c.errors[0]}`));
    await page.waitForTimeout(300);
    const glInfo = () => ev(() => { const o = document.querySelector('[data-out=main]'), v = decklab.views.find(x => x.id === 'main'), cs = s => getComputedStyle(o.querySelector(s)).display; return { mode: o.dataset.matter, gl: !!v.matterGL, canvas: cs('.mattergl'), tint: cs('.matter .tint'), edge: cs('.material .edge') }; });
    const g0 = await glInfo();
    check('10 · M3: the matter is painted by WebGL (the SVG tint and edge stand down)', g0.mode === 'webgl' && g0.gl && g0.canvas !== 'none' && g0.tint === 'none' && g0.edge === 'none', JSON.stringify(g0));
    // the paint's edge where the polygon is: 2.5 px into the hole nothing, 2.5 px into the matter its tint
    const edgeAgree = () => ev(() => {
      const v = decklab.views.find(x => x.id === 'main'), P = v.hole, gl = v.matterGL;
      const inside = (x, y) => { let c = false; for (let i = 0, j = P.length - 1; i < P.length; j = i++) { const [xi, yi] = P[i], [xj, yj] = P[j]; if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) c = !c; } return c; };
      let n = 0, bad = 0, aa = 0, worst = null;
      const every = Math.max(1, Math.floor(P.length / 300));
      for (let i = 1; i < P.length - 1; i += every) {
        const [x0, y0] = P[i - 1], [x1, y1] = P[i + 1], len = Math.hypot(x1 - x0, y1 - y0);
        if (len < 0.5) continue;
        const nx = -(y1 - y0) / len, ny = (x1 - x0) / len, [x, y] = P[i];
        const A = [x + 2.5 * nx, y + 2.5 * ny], B = [x - 2.5 * nx, y - 2.5 * ny], inA = inside(...A), inB = inside(...B);
        if (inA === inB) continue;   // a sharp turn of the polygon: no clean side
        const [hole, mat] = inA ? [A, B] : [B, A], h = gl.probe(...hole), m = gl.probe(...mat), e = gl.probe(x, y);
        n++;
        if (h > 0.05 || m < 0.6) { bad++; worst = worst || { at: [x, y], h, m }; }
        if (e > 0.05 && e < 0.95) aa++;
      }
      return { n, bad, aa, worst };
    });
    const e0 = await edgeAgree();
    check('10 · M3: … its edge stands where the polygon is: nothing 2.5 px into the hole, the tint 2.5 px into the matter', e0.n > 100 && e0.bad === 0, JSON.stringify(e0));
    check('10 · M3: … anti-aliased by the field: the pixels on the contour are partly covered', e0.aa > e0.n * 0.3, JSON.stringify(e0));
    // the hole's corners: a circle, or a continuous (Lamé) curve that comes closer to the frame's corner
    const cornerGap = () => ev(() => { const v = decklab.views.find(x => x.id === 'main'), R = v.topo.R; return Math.min(...v.hole.map(([x, y]) => Math.hypot(x - R.x0, y - R.y0))); });
    const gapCircle = await cornerGap();
    await ev(() => decklab.setPref('holeCorner', 'continuous')); await page.waitForTimeout(300);
    const gapLame = await cornerGap(), e1 = await edgeAgree();
    check('10 · M3: continuous corners: the hole comes closer to the frame\'s corner, the paint still on the polygon', gapLame < gapCircle - 1 && e1.n > 100 && e1.bad === 0, JSON.stringify({ gapCircle, gapLame, e1 }));
    check('10 · M3: … the live checks stay green', (await green()).length === 0, JSON.stringify(await green()));
    await shot('m3-webgl-continuous');
    // the fallback: the SVG path paints again, the canvas stands down
    await ev(() => decklab.setPref('matterRender', 'svg')); await page.waitForTimeout(300);
    const g1 = await glInfo();
    check('10 · M3: « SVG »: the path paints the matter again, the canvas stands down, the live checks green', g1.mode === 'svg' && g1.canvas === 'none' && g1.tint !== 'none' && g1.edge !== 'none' && (await green()).length === 0, JSON.stringify(g1));
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    const g2 = await glInfo(), e2 = await edgeAgree();
    check('10 · M3: back to WebGL as it was, the paint on the polygon', g2.mode === 'webgl' && e2.bad === 0 && JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0), JSON.stringify({ g2, e2 }));
  }

  // ---- 10 · M4: the Bar beyond the v2 (Q-40): bumps, direct manipulation, buds, drops ----
  {
    const st0 = await ev(() => decklab.labState());
    const green = () => ev(() => decklab.checks().filter(c => c.errors.length).map(c => `${c.name}: ${c.errors[0]}`));
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); decklab.setPref('cursorScope', 'none'); });
    await page.waitForTimeout(400);
    const B4 = () => ev(() => { const v = decklab.views.find(x => x.id === 'main'); return { ...(v.bar4 || {}), d: v.bandD }; });
    const H = u => ev(u => decklab.views.find(x => x.id === 'main').last.railProf?.H(u) ?? 0, u);
    const centre = async sel => { const b = await page.locator(sel).first().boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
    const clockSel = '[data-out=main] .bar .module[data-module=clock]', statusSel = '[data-out=main] .bar .module[data-module=status]';
    const ids = await ev(() => ({ clock: decklab.scene().entities['module.main.clock'] ? 'module.main.clock' : Object.values(decklab.scene().entities).find(e => e.kind === 'module' && e.module === 'clock' && e.output === 'main')?.id,
      status: Object.values(decklab.scene().entities).find(e => e.kind === 'module' && e.module === 'status' && e.output === 'main')?.id,
      notifs: Object.values(decklab.scene().entities).find(e => e.kind === 'module' && e.module === 'notifs' && e.output === 'main')?.id }));
    // off: the v2's Bar, nothing swells
    await page.mouse.move(...await centre(clockSel)); await page.waitForTimeout(500);
    const off = await B4();
    check('10 · M4: every track off (the default): the module hovered does not swell', !off.bumps || !Object.values(off.bumps).some(b => b.depth > 0.5), JSON.stringify(off.bumps));
    // bumps
    await ev(() => decklab.setPref('barBumps', true)); await page.waitForTimeout(700);
    const b1 = await B4(), cb = b1.bumps?.[ids.clock];
    const atBump = cb ? await H(cb.u) : 0, farU = cb ? (cb.u > 300 ? cb.u - 200 : cb.u + 200) : 0, atFar = await H(farU);
    check('10 · M4 bumps: the module hovered swells the matter under it, the band elsewhere stays', !!cb && Math.abs(cb.depth - 12) < 0.6 && atBump >= b1.d + 11 && Math.abs(atFar - b1.d) < 1, JSON.stringify({ cb, atBump, atFar, d: b1.d }));
    // the panel is born out of the bump: its first frames stand at the bump's depth, not at the band
    const born = await page.evaluate(sel => new Promise(res => {
      const v = decklab.views.find(x => x.id === 'main'); document.querySelector(sel).click();
      const out = []; let k = 0;
      const tick = () => { if (v.envX) out.push(+v.envX.current().depth.toFixed(1)); if (++k < 4) requestAnimationFrame(tick); else res({ src: v.envX?.src.depth, first: out }); };
      requestAnimationFrame(tick);
    }), clockSel);
    check('10 · M4 bumps: the panel is born out of the bump (its extrusion starts at the bump\'s depth)', born.src > 10 && born.first.length && born.first[0] > 10, JSON.stringify(born));
    await page.waitForTimeout(900);
    check('10 · M4 bumps: … the open module keeps its bump; the live checks green', ((await B4()).bumps?.[ids.clock]?.depth ?? 0) > 10 && (await green()).length === 0, JSON.stringify(await green()));
    await page.locator(clockSel).click(); await page.waitForTimeout(900);
    // direct manipulation
    await ev(() => decklab.setPref('barDirect', true));
    const vol0 = await ev(id => decklab.scene().entities[id].state.volume, ids.status), order0 = await ev(id => decklab.scene().entities[id].order, ids.status);
    const rail = await ev(() => decklab.scene().outputs.main.rail), along = rail === 'top' ? [1, 0] : [0, -1];
    const [sx, sy] = await centre(statusSel);
    await page.mouse.move(sx, sy); await page.mouse.down();
    for (let i = 1; i <= 8; i++) await page.mouse.move(sx + along[0] * 5 * i, sy + along[1] * 5 * i);
    const mid = await ev(id => ({ vol: decklab.scene().entities[id].state.volume, clone: !!document.querySelector('.mheld'), env: decklab.scene().entities['env.main']?.tab || null, osd: decklab.views.find(x => x.id === 'main').bar4?.osd, node: (() => { const n = document.querySelector('[data-out=main] .modosd'); return n && { shown: n.style.display !== 'none', role: n.getAttribute('role'), text: n.textContent }; })() }), ids.status);
    await page.mouse.up(); await page.waitForTimeout(500);
    // (the dial counts from where the drag left the slop: 30 of the 40 px, half a point a pixel)
    check('10 · M4 direct: a drag along the status module sets the volume; the module is not carried, no panel opens', mid.vol === Math.min(100, vol0 + 15) && !mid.clone && !mid.env, JSON.stringify({ vol0, mid }));
    const o1 = await B4();
    check('10 · M4 direct: the OSD is the module grown: its bump is deep, the level in it, said by a status region', !!o1.osd && o1.osd.what === 'volume' && o1.osd.depth > 40 && mid.node?.shown && mid.node.role === 'status' && mid.node.text.includes(`${mid.vol} %`) && (await H(o1.osd.u)) >= o1.d + 40, JSON.stringify({ osd: o1.osd, node: mid.node }));
    check('10 · M4 direct: … the click that ends the drag opens nothing, the module keeps its place', !(await ev(() => decklab.scene().entities['env.main'])) && (await ev(id => decklab.scene().entities[id].order, ids.status)) === order0);
    await page.waitForTimeout(1700);
    const o2 = await B4();
    check('10 · M4 direct: the OSD goes back into the module after a moment, its face covered', !o2.osd && !(o2.bumps?.[ids.status]?.depth > 1) && await ev(() => { const n = document.querySelector('[data-out=main] .modosd'); return !n || n.style.display === 'none'; }), JSON.stringify(o2.bumps));
    // Shift: the brightness
    const bri0 = await ev(id => decklab.scene().entities[id].state.brightness ?? 70, ids.status);
    await page.mouse.move(sx, sy); await page.keyboard.down('Shift'); await page.mouse.down();
    for (let i = 1; i <= 6; i++) await page.mouse.move(sx - along[0] * 5 * i, sy - along[1] * 5 * i);
    await page.mouse.up(); await page.keyboard.up('Shift');
    const bri1 = await ev(id => decklab.scene().entities[id].state.brightness, ids.status), ob = await B4();
    check('10 · M4 direct: Shift and a drag the other way lower the brightness, the module grown says it', bri1 < bri0 && bri1 >= Math.max(5, bri0 - 15) && ob.osd?.what === 'brightness', JSON.stringify({ bri0, bri1, osd: ob.osd }));
    // the wheel too
    await page.waitForTimeout(1600);
    await page.mouse.move(sx, sy); await page.mouse.wheel(0, -100); await page.waitForTimeout(250);
    const ow = await B4();
    check('10 · M4 direct: the wheel over the module grows it too, no OSD panel', ow.osd?.what === 'volume' && !(await ev(() => decklab.scene().entities['env.main'])), JSON.stringify(ow.osd));
    // across the rail the module is still carried
    await page.waitForTimeout(1600);
    await page.mouse.move(sx, sy); await page.mouse.down();
    for (let i = 1; i <= 6; i++) await page.mouse.move(sx + (rail === 'top' ? 0 : 6 * i), sy + (rail === 'top' ? 6 * i : 0));
    const carried = await ev(() => !!document.querySelector('.mheld'));
    await page.keyboard.press('Escape'); await page.mouse.up(); await page.waitForTimeout(300);
    check('10 · M4 direct: a drag across the rail still carries the module (Escape puts it back)', carried && (await ev(id => decklab.scene().entities[id]?.order, ids.status)) === order0);
    await page.waitForTimeout(1600);
    // buds
    await ev(() => { decklab.setPref('barDirect', false); decklab.setPref('barBud', true); });
    await page.mouse.move(sx, sy); await page.waitForTimeout(900);
    const u1 = await B4();
    const budsOk = u1.budState === 'out' && u1.buds.length === 4 && u1.buds.every(b => Math.abs(b.depth - 44) < 0.8 && Math.abs(b.a - b.spot.a) < 0.8);
    const dips = [];
    for (let i = 1; i < (u1.buds || []).length; i++) dips.push(await H((u1.buds[i - 1].spot.b + u1.buds[i].spot.a) / 2) - u1.d);
    check('10 · M4 buds: on a hover the status module unfolds into its four parts, each its own round of matter', budsOk && dips.length === 3 && dips.every(x => x < 22), JSON.stringify({ state: u1.budState, buds: u1.buds, dips }));
    const faces = await ev(() => [...document.querySelectorAll('[data-out=main] .bud')].filter(n => n.style.display !== 'none').map(n => ({ part: n.dataset.part, svg: !!n.querySelector('svg'), hidden: n.getAttribute('aria-hidden') })));
    check('10 · M4 buds: … each part shows its face (its icon), out of the reader\'s way: the module stays the one control', faces.length === 4 && faces.every(f => f.svg && f.hidden === 'true'), JSON.stringify(faces));
    await shot('m4-buds');
    // the panel gathers them
    const gather = await page.evaluate(sel => new Promise(res => {
      document.querySelector(sel).click(); const v = decklab.views.find(x => x.id === 'main'); let k = 0; const st = [];
      const tick = () => { st.push(v.bar4?.budState); if (++k < 6) requestAnimationFrame(tick); else res(st); };
      requestAnimationFrame(tick);
    }), statusSel);
    await page.waitForTimeout(1500);
    const g1 = await B4();
    check('10 · M4 buds: the panel gathers them (the buds go into it, then are its matter)', gather.includes('gather') && g1.buds.length === 0 && (await ev(() => decklab.scene().entities['env.main']?.tab)) === 'status', JSON.stringify({ gather, after: g1.budState }));
    check('10 · M4 buds: … the live checks green, the panel at rest', (await green()).length === 0, JSON.stringify(await green()));
    // closing with the pointer on the module: the panel divides into them
    const span = await ev(() => { const t = decklab.views.find(x => x.id === 'main').statusTarget; return t && { a: t.a, b: t.b }; });
    const divide = await page.evaluate(sel => new Promise(res => {
      document.querySelector(sel).click(); const v = decklab.views.find(x => x.id === 'main'); let k = 0; let first = null;
      const tick = () => { if (!first && v.bar4?.buds?.length) first = v.bar4.buds.map(b => ({ a: b.a, b: b.b, depth: b.depth })); if (++k < 8 && !first) requestAnimationFrame(tick); else res(first); };
      requestAnimationFrame(tick);
    }), statusSel);
    check('10 · M4 buds: closing, the panel divides into the buds (they leave from where it stood)', !!divide && !!span && divide.every(b => b.a >= span.a - 30 && b.b <= span.b + 30 && b.depth > 30), JSON.stringify({ span, divide }));
    await page.waitForTimeout(900);
    await page.mouse.move(sx + (rail === 'top' ? 0 : 400), sy + (rail === 'top' ? 400 : 0)); await page.waitForTimeout(1800);
    check('10 · M4 buds: the pointer gone, they go back into the module and leave nothing', (await B4()).buds.length === 0 && await ev(() => !document.querySelector('[data-out=main] .bud')));
    // drops
    await ev(() => { decklab.setPref('barBud', false); decklab.setPref('barDrops', true); decklab.setPref('toastMs', 900); });
    let tray = await ev(() => Object.values(decklab.scene().entities).find(e => e.kind === 'trayitem' && e.output === 'main')?.id);
    if (!tray) { await ev(() => { const c = Object.values(decklab.scene().entities).find(e => e.kind === 'card' && (e.app === 'music' || e.app === 'chat')); if (c) decklab.act(c.id, 'new'); }); await page.waitForTimeout(500); tray = await ev(() => Object.values(decklab.scene().entities).find(e => e.kind === 'trayitem' && e.output === 'main')?.id); }
    await page.waitForTimeout(700);
    const dr = (await B4()).bumps?.[tray];
    check('10 · M4 drops: a tray app hangs as a round drop under its icon', !!tray && !!dr && dr.round && Math.abs(dr.depth - 14) < 0.8 && (await H(dr.u)) >= (await B4()).d + 13, JSON.stringify({ tray, dr }));
    const nu = (await ev(id => { const v = decklab.views.find(x => x.id === 'main'), n = document.querySelector(`[data-entity="${id}"]`), rr = v.root.getBoundingClientRect(), k = rr.width / v.topo.w, r = n.getBoundingClientRect(); return v.topo.rail === 'top' ? (r.left + r.width / 2 - rr.left) / k - v.topo.R.x0 : (r.top + r.height / 2 - rr.top) / k - v.topo.R.y0; }, ids.notifs));
    await page.mouse.move(5, 5);
    await ev(() => decklab.notify({ app: 'mail', title: 'Courrier', body: 'Une goutte.' }, { out: 'main' }));
    const fall = await page.evaluate(([nu, nid]) => new Promise(res => {
      const v = decklab.views.find(x => x.id === 'main'); let near = Infinity, drop = false, round = false, pulse = null; const t0 = performance.now();
      const tick = () => {
        const g = v.toastGhosts?.[0];
        if (g?.drop) { drop = true; const c = g.x.current(); if (g.drop.going) near = Math.min(near, Math.abs((c.a + c.b) / 2 - nu)); }
        if (v.pulse[nid]) pulse = v.bar4?.bumps?.[nid]?.depth ?? pulse;
        if (performance.now() - t0 < 4500 && !(pulse > 1)) requestAnimationFrame(tick); else res({ drop, near, pulse });
      };
      requestAnimationFrame(tick);
    }), [nu, ids.notifs]);
    check('10 · M4 drops: a toast that leaves falls as a drop into the notifications module, which swells as it takes it', fall.drop && fall.near < 12 && fall.pulse > 1, JSON.stringify({ nu, fall }));
    await page.waitForTimeout(800);
    check('10 · M4 drops: … nothing left behind, the live checks green', await ev(() => !(decklab.views.find(x => x.id === 'main').toastGhosts || []).length) && (await green()).length === 0, JSON.stringify(await green()));
    await shot('m4-drops');
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(700);
    const back = await B4();
    check('10 · M4: back as it was: no bump, no bud, the live checks green', !Object.values(back.bumps || {}).some(b => b.depth > 0.5) && back.buds.length === 0 && (await green()).length === 0 && JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0), JSON.stringify({ bumps: back.bumps, green: await green() }));
  }

  // ---- 10 · M5: the material, composed in the canvas (the background and the matter) ----
  {
    const st0 = await ev(() => decklab.labState());
    const green = () => ev(() => decklab.checks().filter(c => c.errors.length).map(c => `${c.name}: ${c.errors[0]}`));
    await page.mouse.move(5, 5); await page.waitForTimeout(400);
    // the canvas's pixels against the law's reference (material-law.js), 6 px into the matter from the contour and in the frame
    // (or at every depth asked: the glass's band, where a few pixels of the sharp wallpaper's dots show a shift)
    const parity = (depths = [6]) => ev(depths => {
      const v = decklab.views.find(x => x.id === 'main'), P = v.hole, gl = v.matterGL, F = v.glFrame;
      const inside = (x, y) => { let c = false; for (let i = 0, j = P.length - 1; i < P.length; j = i++) { const [xi, yi] = P[i], [xj, yj] = P[j]; if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) c = !c; } return c; };
      const pts = [];
      const every = Math.max(1, Math.floor(P.length / 120));
      for (let i = 1; i < P.length - 1; i += every) {
        const [x0, y0] = P[i - 1], [x1, y1] = P[i + 1], len = Math.hypot(x1 - x0, y1 - y0);
        if (len < 0.5) continue;
        const nx = -(y1 - y0) / len, ny = (x1 - x0) / len, [x, y] = P[i];
        for (const d of depths) for (const s of [d, -d]) { const q = [Math.floor(x + s * nx), Math.floor(y + s * ny)]; if (!inside(q[0] + 0.5, q[1] + 0.5) && q[0] >= 0 && q[1] >= 0 && q[0] < F.w && q[1] < F.h) { pts.push(q); break; } }
      }
      for (let y = 40; y < F.h; y += 120) pts.push([3, y]);
      let worst = 0, at = null, n = 0;
      for (const [x, y] of pts) {
        const px = gl.pixel(x, y);
        if (px[3] < 255) continue;   // (a pixel the contour's line or its anti-aliasing touches)
        const ref = v.materialLaw(x + 0.5, y + 0.5, F, F.colors, F.params).map(c => c * 255);
        const d = Math.max(...ref.map((c, j) => Math.abs(c - px[j])));
        n++;
        if (d > worst) { worst = d; at = { x, y, px, ref: ref.map(c => +c.toFixed(1)) }; }
      }
      return { n, worst: +worst.toFixed(2), at };
    }, depths);
    const layers = () => ev(() => { const o = document.querySelector('[data-out=main]'); return { mode: o.dataset.matter, matter: getComputedStyle(o.querySelector('.matter')).display }; });
    const l0 = await layers();
    check('10 · M5: the canvas composes the background and the matter (the blurred wallpaper layer stands down)', l0.mode === 'webgl' && l0.matter === 'none', JSON.stringify(l0));
    const p0 = await parity();
    check('10 · M5: … every pixel of the matter is the law\'s (material-law.js), within 3/255', p0.n > 60 && p0.worst <= 3, JSON.stringify(p0));
    // a few pixels of the rim and of the deep frame, to see what each setting moves
    const rimPx = () => ev(() => { const v = decklab.views.find(x => x.id === 'main'), gl = v.matterGL, R = v.topo.R, y = Math.round((R.y0 + R.y1) / 2); return { rim: gl.pixel(Math.floor(R.x1) + 3, y), deep: gl.pixel(3, y), next: gl.pixel(Math.floor(R.x1) + 3, y + 1) }; });
    const r0 = await rimPx();
    await ev(() => { decklab.setPref('matLight', 1); decklab.setPref('matLightAngle', 270); decklab.setPref('matGrain', 0.06); decklab.setPref('matGlass', 16); });
    await page.waitForTimeout(400);
    const p1 = await parity(), r1 = await rimPx();
    check('10 · M5: light, grain and glass on: the canvas still paints the law, pixel for pixel', p1.n > 60 && p1.worst <= 3, JSON.stringify(p1));
    const diff = (a, b) => Math.max(...a.slice(0, 3).map((c, j) => Math.abs(c - b[j])));
    check('10 · M5: … the rim facing the light changes; the grain is fixed to the pixel, not uniform', diff(r1.rim, r0.rim) > 6 && diff(r1.rim, r1.next) > 0, JSON.stringify({ r0, r1 }));
    await ev(() => decklab.setPref('matGrain', 0)); await page.waitForTimeout(300);
    const r2 = await rimPx();
    check('10 · M5: … deep in the frame, past the rim, light and glass change nothing', diff(r2.deep, r0.deep) <= 1, JSON.stringify({ r0: r0.deep, r2: r2.deep }));
    // the glass bends a sharp wallpaper (no blur: its dots are what a shift shows; the tint at its lowest,
    // or it hides the shift under 2/255), at every depth of its band
    const was = await ev(() => ({ blur: decklab.prefs.matBlur, opacity: decklab.prefs.matOpacity }));
    await ev(() => { decklab.setPref('matBlur', 0); decklab.setPref('matOpacity', 0.3); }); await page.waitForTimeout(300);
    const pg = await parity([2, 4, 6, 8, 10, 12, 14, 16]);
    check('10 · M5: … the glass over a sharp wallpaper: the law, pixel for pixel, across its band', pg.n > 400 && pg.worst <= 3, JSON.stringify(pg));
    await ev(w => { decklab.setPref('matBlur', w.blur); decklab.setPref('matOpacity', w.opacity); }, was); await page.waitForTimeout(300);
    await shot('m5-light-glass');
    // the light theme, with the same law
    await ev(() => decklab.setPref('matTint', 'ivory')); await page.waitForTimeout(400);
    const p2 = await parity();
    check('10 · M5: Ivoire: the law holds with the light theme\'s colours', p2.n > 60 && p2.worst <= 3, JSON.stringify(p2));
    check('10 · M5: … the live checks green', (await green()).length === 0, JSON.stringify(await green()));
    // the fallback: the SVG paint brings the blurred wallpaper layer back
    await ev(() => decklab.setPref('matterRender', 'svg')); await page.waitForTimeout(300);
    const l1 = await layers();
    check('10 · M5: « SVG »: the blurred wallpaper layer and the tint paint again', l1.mode === 'svg' && l1.matter !== 'none', JSON.stringify(l1));
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(500);
    const p3 = await parity();
    check('10 · M5: back as it was: the law at its defaults, the lab state unchanged', p3.worst <= 3 && JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0), JSON.stringify(p3));
  }

  // ---- tranche 9c: no edge stripe (gnosix.ds #1); each meaning has its own sign ----
  {
    const st0 = await ev(() => decklab.labState());
    // a computed scan: an inset shadow from one vertical edge with no blur, or a side border of 2 px or more
    const stripes = () => ev(() => {
      const bad = [];
      const parts = v => v === 'none' ? [] : v.split(/,(?![^(]*\))/).map(x => x.trim());
      for (const n of document.querySelectorAll('#holder *, #side *')) for (const pe of [null, '::before', '::after']) {
        const cs = getComputedStyle(n, pe);
        if (pe && cs.content === 'none') continue;
        for (const sh of parts(cs.boxShadow)) {
          if (!/\binset\b/.test(sh)) continue;
          const [x, y, b] = (sh.replace(/rgba?\([^)]*\)/, '').match(/-?[\d.]+px/g) || []).map(parseFloat);
          if (x && !y && !b) bad.push(`${n.dataset?.entity || n.className}${pe || ''}: ${sh}`);
        }
        for (const side of ['Left', 'Right']) if (parseFloat(cs['border' + side + 'Width']) >= 2 && cs['border' + side + 'Style'] === 'solid' && parseFloat(cs['border' + (side === 'Left' ? 'Right' : 'Left') + 'Width']) < 2) bad.push(`${n.dataset?.entity || n.className}${pe || ''}: border-${side.toLowerCase()}`);
      }
      return bad;
    });
    check('9c E1: no edge stripe anywhere at rest', (await stripes()).length === 0, JSON.stringify(await stripes()).slice(0, 300));
    // E2 · where you are: a page of the nav's last column opens onto its page; one of another column keeps the matter without a bridge
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(350);
    const join = () => ev(() => {
      const n = document.querySelector('[data-entity="panel.main.settings"]'), nav = n.querySelector('.setnav'), pg = n.querySelector('.setpage'), row = nav.querySelector('.nv[aria-current=page]');
      const css = getComputedStyle(n, '::before'), rs = getComputedStyle(row);
      return { page: row.dataset.page, joins: row.classList.contains('joins'), panel: n.hasAttribute('data-join'), bridge: css.content !== 'none' && css.display !== 'none',
        reaches: Math.abs(parseFloat(n.style.getPropertyValue('--jx')) + parseFloat(n.style.getPropertyValue('--jw')) - pg.offsetLeft) < 1,
        level: Math.abs(parseFloat(n.style.getPropertyValue('--jy')) - (row.offsetTop - nav.scrollTop)) < 1,
        last: row.offsetLeft + row.offsetWidth >= nav.offsetLeft + nav.clientWidth - 1,
        same: rs.backgroundColor === getComputedStyle(pg).backgroundColor, cols: getComputedStyle(nav).columnCount };
    });
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.bar"]').click()); await page.waitForTimeout(300);
    let J = await join();
    check('9c E2: the current row is of the page\'s matter', J.same, JSON.stringify(J));
    check('9c E2: in the nav\'s last column it opens onto its page: the bridge reaches the page, level with the row', J.last ? J.joins && J.panel && J.bridge && J.reaches && J.level : !J.joins && !J.panel, JSON.stringify(J));
    await shot('9c-settings-join');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.appearance"]').click()); await page.waitForTimeout(300);
    const J2 = await join();
    check('9c E2: a row in another column: the same matter, no bridge', J2.same && (J2.cols === '1' || J2.cols === 'auto' ? J2.joins && J2.panel : J2.last === J2.joins && J2.panel === J2.joins), JSON.stringify(J2));
    check('9c E1: no edge stripe in the Réglages', (await stripes()).length === 0, JSON.stringify(await stripes()).slice(0, 300));
    const under = await ev(() => { const r = document.querySelector('[data-entity="panel.main.settings"] .seg [role=radio][aria-checked=true]'); return r ? getComputedStyle(r).textDecorationLine : 'none'; });
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.bar"]').click()); await page.waitForTimeout(250);
    const under2 = await ev(() => { const r = document.querySelector('[data-entity="panel.main.settings"] .seg [role=radio][aria-checked=true]'); const cs = getComputedStyle(r); return { line: cs.textDecorationLine, shadow: cs.boxShadow }; });
    check('9c E6: a seg\'s choice is underlined under its text, not across the control', under2.line === 'underline' && !/inset/.test(under2.shadow), JSON.stringify([under, under2]));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]')?.click()); await page.waitForTimeout(250);
    // E4 · in force: the applied preset carries one chip, the others none
    await page.locator('#side [data-preset="gnosix"]').click(); await page.waitForTimeout(300);
    const pip = await ev(() => [...document.querySelectorAll('#side .preset')].map(b => { const c = getComputedStyle(b, '::before'); return [b.dataset.preset, b.getAttribute('aria-pressed'), c.content !== 'none' && c.backgroundColor]; }));
    const prim = await ev(() => { const d = document.createElement('i'); d.style.color = 'var(--primary)'; document.body.append(d); const c = getComputedStyle(d).color; d.remove(); return c; });
    check('9c E4: the preset in force carries one chip in the primary, the others none', pip.filter(x => x[1] === 'true').length === 1 && pip.every(x => x[1] === 'true' ? x[2] === prim : x[2] === false), JSON.stringify(pip));
    // E5 · urgency: a critical notice carries the chip row in the alert colour; a normal one none
    await ev(() => decklab.notify({ title: 'Batterie faible', body: 'Branchez le secteur.', icon: 'power', urgency: 'critical' }, { out: 'main' }));
    await page.waitForTimeout(200);
    await ev(() => decklab.openCentre('main')); await page.waitForTimeout(400);
    const crit = await ev(() => {
      const alert = (() => { const d = document.createElement('i'); d.style.color = 'var(--alert)'; document.body.append(d); const c = getComputedStyle(d).color; d.remove(); return c; })();
      return [...document.querySelectorAll('[data-entity="env.main"] .nn')].map(n => { const c = getComputedStyle(n, '::before'); return { crit: n.classList.contains('crit'), chip: c.content !== 'none' && c.backgroundColor === alert && /M0 0L8 5L0 10Z/.test(c.maskImage || c.webkitMaskImage) && /space/.test(c.maskRepeat || c.webkitMaskRepeat || '') }; });
    });
    check('9c E5: a critical notice: the chip row in the alert colour; the others none', crit.some(x => x.crit) && crit.every(x => x.crit === x.chip), JSON.stringify(crit));
    check('9c E1: no edge stripe in the centre', (await stripes()).length === 0, JSON.stringify(await stripes()).slice(0, 300));
    await shot('9c-centre-critical');
    await page.keyboard.press('Escape'); await page.waitForTimeout(250);
    await ev(st => decklab.applyLabState(st), st0); await page.waitForTimeout(400);
    check('9c: the lab is back as it was', JSON.stringify(await ev(() => decklab.labState())) === JSON.stringify(st0) && (await ev(() => decklab.checks().filter(c => c.errors.length).length)) === 0);
  }
  // ---- tranche 8q: the card's mode (v2 J1) and the cache's forms (Q-15) ----
  {
    const T = () => ev(() => decklab.store.topologyRevision);
    const wins = app => ev(a => Object.values(decklab.wm.windows).filter(w => w.app === a && w.ws !== 'stash').map(w => w.id), app);
    const piles = () => ev(() => Object.values(decklab.scene().entities).filter(e => e.kind === 'stash').sort((a, b) => a.order - b.order).map(e => [e.id, e.state?.count ?? 0]));
    const card = 'card.main.6', app = await ev(c => decklab.scene().entities[c].app, card);
    // a clean start: no window of this app, anywhere
    await ev(a => { for (const w of Object.values(decklab.wm.windows)) if (w.app === a) decklab.closeWindow(w.id); }, app);
    // C3: the sheet of an armed card shows its mode, two radio items, join checked
    await page.locator(`[data-entity="${card}"]`).click({ button: 'right' }); await page.waitForTimeout(350);
    const radios = () => ev(c => [...document.querySelectorAll(`[data-entity="sheet.${c}"] [role=menuitemradio]`)].map(n => n.dataset.action + ':' + n.getAttribute('aria-checked')), card);
    check('8q C3: the sheet shows the mode, two radio items, « rejoint » checked by default', JSON.stringify(await radios()) === '["mode.join:true","mode.launch:false"]', JSON.stringify(await radios()));
    const t0 = await T();
    await page.locator(`[data-entity="sheet.${card}.mode.launch"]`).click(); await page.waitForTimeout(250);
    check('8q C3: choosing a mode keeps the sheet open, the item says it', JSON.stringify(await radios()) === '["mode.join:false","mode.launch:true"]' && await ev(c => !!document.querySelector(`[data-entity="sheet.${c}"]`), card));
    check('8q C2: the mode is a paint (no topology)', (await T()) === t0);
    check('8q C2: a card in launch mode carries its mark', await ev(c => { const m = document.querySelector(`[data-entity="${c}"] .mode`); return !!m && getComputedStyle(m).display !== 'none'; }, card));
    await shot('8q-card-mode-sheet');
    await page.keyboard.press('Escape'); await page.waitForTimeout(250);
    // C1: launch: every click a new window
    await page.locator(`[data-entity="${card}"]`).click(); await page.waitForTimeout(450);
    await page.locator(`[data-entity="${card}"]`).click(); await page.waitForTimeout(450);
    check('8q C1: in launch mode, each click launches a window', (await wins(app)).length === 2, JSON.stringify(await wins(app)));
    // C1: join: a click takes the window already here, no new one
    await page.locator(`[data-entity="${card}"]`).click({ button: 'right' }); await page.waitForTimeout(350);
    await page.locator(`[data-entity="sheet.${card}.mode.join"]`).click(); await page.waitForTimeout(200);
    await page.keyboard.press('Escape'); await page.waitForTimeout(250);
    check('8q C2: back to join, the mark goes', await ev(c => getComputedStyle(document.querySelector(`[data-entity="${c}"] .mode`)).display === 'none', card));
    await ev(() => { const w = Object.values(decklab.wm.windows).find(x => x.app === 'files' && x.ws !== 'stash'); if (w) decklab.wm.focus = w.id; });
    const focus0 = await ev(() => decklab.wm.focus);
    await page.locator(`[data-entity="${card}"]`).click(); await page.waitForTimeout(400);
    const [a1, f1] = await ev(a => [Object.values(decklab.wm.windows).filter(w => w.app === a).length, decklab.wm.focus], app);
    check('8q C1: in join mode, a click joins the window: no new one, it takes the focus', a1 === 2 && f1 !== focus0 && await ev(f => decklab.wm.windows[f].app, f1) === app, JSON.stringify({ a1, f1 }));
    await page.locator(`[data-entity="${card}"]`).click(); await page.waitForTimeout(400);
    const f2 = await ev(() => decklab.wm.focus);
    check('8q C1: again on the joined app: its next window', f2 !== f1 && await ev(f => decklab.wm.windows[f].app, f2) === app, JSON.stringify({ f1, f2 }));
    await page.locator(`[data-entity="${card}"]`).click({ modifiers: ['Shift'] }); await page.waitForTimeout(450);
    check('8q C1: Shift launches, whatever the mode', (await wins(app)).length === 3);
    // C1: join draws a window out of the cache when none runs
    await ev(a => { const ids = Object.values(decklab.wm.windows).filter(w => w.app === a).map(w => w.id); ids.slice(1).forEach(i => decklab.closeWindow(i)); }, app);
    const only = (await wins(app))[0];
    await ev(i => { decklab.wm.focus = i; }, only);
    await ev(c => decklab.act(c, 'stash'), card); await page.waitForTimeout(400);
    check('8q C1: (setup) the app\'s only window is in the cache', (await wins(app)).length === 0 && await ev(i => decklab.wm.stash.includes(i), only));
    await page.locator(`[data-entity="${card}"]`).click(); await page.waitForTimeout(450);
    check('8q C1: join with nothing running draws it out of the cache, here', await ev(([i, ws]) => decklab.wm.windows[i].ws === ws && !decklab.wm.stash.includes(i), [only, await ev(() => decklab.scene().outputs.main.ws.active)]));
    await live('8q: card modes');

    // S1–S7: the cache's forms. Two apps in the cache, then the form changes.
    for (const w of Object.values(await ev(() => decklab.wm.windows))) if (w.ws === 'stash') await ev(i => decklab.closeWindow(i), w.id);
    const ws = await ev(() => decklab.scene().outputs.main.ws.active);
    await ev(() => decklab.setPref('stashForm', 'pile'));
    const opened = [];
    for (const c of ['card.main.1', 'card.main.2', 'card.main.1', 'card.main.3']) {
      await page.locator(`[data-entity="${c}"]`).click({ modifiers: ['Shift'] }); await page.waitForTimeout(350);
      opened.push(await ev(() => decklab.wm.focus));
    }
    for (const id of opened) { await ev(i => { decklab.wm.focus = i; }, id); await ev(i => decklab.act(Object.values(decklab.scene().entities).find(e => e.kind === 'card' && e.output === 'main' && e.app === decklab.wm.windows[i].app).id, 'stash'), id); await page.waitForTimeout(250); }
    check('8q S2: « Un paquet »: one pile holds the four', JSON.stringify(await piles()) === '[["stash.main",4]]', JSON.stringify(await piles()));
    // the setting, in Réglages › Deck
    await ev(() => decklab.openSettings('card.main.module.settings')); await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.deck"]').click()); await page.waitForTimeout(200);
    check('8q S6: Réglages › Deck: « Forme de la cache », « Piles au plus » off for one pack', await ev(() => document.querySelector('[data-entity="panel.main.settings.stashForm.pile"]')?.getAttribute('aria-checked') === 'true'
      && document.querySelector('[data-entity="panel.main.settings.stashCap"]')?.disabled === true));
    const t1 = await T();
    await ev(() => document.querySelector('[data-entity="panel.main.settings.stashForm.perApp"]').click()); await page.waitForTimeout(350);
    check('8q S3: « Une pile par app »: a pile per app, in the order of first fold', JSON.stringify(await piles()) === '[["stash.main.files",2],["stash.main.terminal",1],["stash.main.code",1]]', JSON.stringify(await piles()));
    check('8q S4: a change of piles is a topology', (await T()) > t1);
    check('8q S6: « Piles au plus » is live for piles per app', await ev(() => document.querySelector('[data-entity="panel.main.settings.stashCap"]')?.disabled === false));
    await shot('8q-settings-perapp');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click()); await page.waitForTimeout(250);
    await live('8q: piles per app');
    await shot('8q-piles');
    check('8q S7: a pile is named by its app', await ev(() => document.querySelector('[data-entity="stash.main.terminal"]').getAttribute('aria-label') === 'Cache, Terminal'), await ev(() => document.querySelector('[data-entity="stash.main.terminal"]').getAttribute('aria-label')));
    // S5: each pile has its sheet, its own windows
    await page.locator('[data-entity="stash.main.files"]').click(); await page.waitForTimeout(350);
    const items = await ev(() => [...document.querySelectorAll('[data-entity="sheet.stash.main.files"] .mi')].map(n => n.textContent.trim()));
    check('8q S5: a pile\'s sheet lists its own windows', JSON.stringify(items) === '["Ressortir Fichiers","Ressortir Fichiers"]', JSON.stringify(items));
    await shot('8q-pile-sheet');
    await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    // S4: a fold into an existing pile is a paint
    await page.locator('[data-entity="card.main.2"]').click({ modifiers: ['Shift'] }); await page.waitForTimeout(350);
    const t2 = await T();
    // (the flights are recorded from the fold on, frame by frame: a 320 ms flight
    // need not still be in the air when the checks below get to it)
    await ev(() => { const seen = window.__foldFlights = new Set(), t0 = performance.now(); decklab.act('card.main.2', 'stash'); const k = () => { for (const f of decklab.flights()) seen.add(f.output); if (performance.now() - t0 < 600) requestAnimationFrame(k); }; k(); }); await page.waitForTimeout(250);
    check('8q S4: a fold into an existing pile is a paint, the count follows', (await T()) === t2 && JSON.stringify(await piles()) === '[["stash.main.files",2],["stash.main.terminal",2],["stash.main.code",1]]', JSON.stringify(await piles()));
    check('8q S4: the fold flies to its own pile', await ev(() => window.__foldFlights.has('main')), await ev(() => [...window.__foldFlights].join()));
    // S3: the cap: past it, « + » holds the rest
    await ev(() => decklab.setPref('stashCap', 2)); await page.waitForTimeout(250);
    check('8q S3: past the cap, the last pile is « + »', JSON.stringify(await piles()) === '[["stash.main.files",2],["stash.main.more",3]]', JSON.stringify(await piles()));
    check('8q S7: « + » is named « Autres »', await ev(() => document.querySelector('[data-entity="stash.main.more"]').getAttribute('aria-label') === 'Cache, Autres'));
    await page.locator('[data-entity="stash.main.more"]').click(); await page.waitForTimeout(350);
    const more = await ev(() => [...document.querySelectorAll('[data-entity="sheet.stash.main.more"] .mi')].map(n => n.textContent.trim()).sort());
    check('8q S5: « + »\'s sheet lists the apps no other pile holds', JSON.stringify(more) === '["Ressortir Code","Ressortir Terminal","Ressortir Terminal"]', JSON.stringify(more));
    // drawing the last of a pile takes the pile away (a topology), its sheet with it
    await ev(() => decklab.setPref('stashCap', 4)); await page.waitForTimeout(250);
    check('8q S4: a changed cap is a change of piles; the open sheet of a pile that went closes', !(await ev(() => !!decklab.scene().entities['sheet.stash.main.more'])));
    await page.locator('[data-entity="stash.main.code"]').click(); await page.waitForTimeout(350);
    await page.locator('[data-entity^="sheet.stash.main.code.draw."]').first().click(); await page.waitForTimeout(450);
    check('8q S4: the last window drawn, its pile goes', JSON.stringify(await piles()) === '[["stash.main.files",2],["stash.main.terminal",2]]', JSON.stringify(await piles()));
    check('8q S4: … and the window is back here', await ev(ws => Object.values(decklab.wm.windows).some(w => w.app === 'code' && w.ws === ws), ws));
    await live('8q: draw from a pile');
    // back to one pack: one card, every window; the setting is kept as asked
    await ev(() => decklab.setPref('stashForm', 'pile')); await page.waitForTimeout(250);
    check('8q S2: back to « Un paquet »: one pile, the four', JSON.stringify(await piles()) === '[["stash.main",4]]', JSON.stringify(await piles()));
    await live('8q: one pack again');
    // the cache is emptied for what follows
    for (const w of Object.values(await ev(() => decklab.wm.windows))) if (w.ws === 'stash') await ev(i => { decklab.closeWindow(i); }, w.id);
    check('8q: the cache is empty again', JSON.stringify(await piles()) === '[["stash.main",0]]', JSON.stringify(await piles()));
  }

  // ---- tranche 8p: rules per application, urgency, actions, groups (the shell's, P1–P9) ----
  {
    const toast = () => ev(() => decklab.scene().entities['toast.main']?.notice ?? null);
    const has = title => ev(t => decklab.notices().list.some(n => n.title === t), title);
    const send = n => ev(n => decklab.notify(n, { out: 'main' }), n);
    await ev(() => decklab.setPref('toastMs', 6000));
    // P1: a rule per application, set in Réglages › Notifications
    await ev(() => decklab.openSettings('card.main.module.settings'));
    await page.waitForTimeout(400);
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nav.notifications"]').click());
    await page.waitForTimeout(150);
    const rows = await ev(() => [...document.querySelectorAll('[data-nrule]')].filter(n => n.getAttribute('aria-checked') === 'true').map(n => n.dataset.value));
    check('8p P1: every application has a rule, « Afficher » by default', rows.length === 10 && rows.every(v => v === 'show'), JSON.stringify(rows));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nr-mail.silent"]').click());
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nr-chat.off"]').click());
    await page.waitForTimeout(150);
    check('8p P1: the rules are set from the page (radio groups)', await ev(() => decklab.prefs.notifRules.mail === 'silent' && decklab.prefs.notifRules.chat === 'off'
      && document.querySelector('[data-entity="panel.main.settings.nr-mail.silent"]').getAttribute('aria-checked') === 'true'));
    await ev(() => document.querySelector('[data-entity="panel.main.settings.nr-music.show"]').focus());
    await page.keyboard.press('ArrowRight'); await page.waitForTimeout(100);
    check('8p P1: the arrows change a rule (the radio pattern)', await ev(() => decklab.prefs.notifRules.music === 'silent'));
    await page.keyboard.press('ArrowLeft'); await page.waitForTimeout(100);
    await shot('8p-rules');
    await ev(() => document.querySelector('[data-entity="panel.main.settings.close"]').click());
    await page.waitForTimeout(200);
    await ev(() => decklab.store.dispatch({ type: 'entity.remove', id: 'toast.main' }));
    const n0 = await ev(() => decklab.notices().list.length);
    await send({ app: 'mail', title: 'Courrier silencieux', body: 'x' }); await page.waitForTimeout(200);
    check('8p P1: a silent application: kept in the centre, no toast', (await has('Courrier silencieux')) && (await toast()) === null);
    await send({ app: 'chat', title: 'Discussion coupée', body: 'x', urgency: 'critical' }); await page.waitForTimeout(200);
    check('8p P1: an application turned off: nothing kept, even critical', !(await has('Discussion coupée')) && (await toast()) === null && (await ev(() => decklab.notices().list.length)) === n0 + 1);
    await send({ app: 'files', title: 'Fichiers montrés', body: 'x' }); await page.waitForTimeout(250);
    check('8p P1: an application with no rule shows its toast', (await toast()) === await ev(() => decklab.notices().list[0].id));
    // P2: « Ne pas déranger » lets a critical through, unless that is off
    await ev(() => decklab.setPref('dnd', true)); await page.waitForTimeout(150);
    check('8p P2: « Ne pas déranger » takes a normal toast away', (await toast()) === null);
    await send({ title: 'Batterie faible', body: 'Branchez le secteur.', icon: 'power', urgency: 'critical' }); await page.waitForTimeout(250);
    check('8p P2: a critical shows its toast through « Ne pas déranger »', (await toast()) === await ev(() => decklab.notices().list[0].id));
    await live('8p: critical through');
    await ev(() => decklab.setPref('critThroughDnd', false)); await page.waitForTimeout(150);
    check('8p P2: « Les alertes critiques passent » off: the critical toast leaves', (await toast()) === null);
    await send({ title: 'Batterie très faible', urgency: 'critical' }); await page.waitForTimeout(200);
    check('8p P2: … and the next critical has none', (await toast()) === null && (await has('Batterie très faible')));
    await ev(() => { decklab.setPref('critThroughDnd', true); decklab.setPref('dnd', false); });
    // P3 + P5: actions on the toast; « open » brings the application, the notice closes
    await send({ app: 'notes', title: 'Note partagée', body: 'Lisez-la.', actions: [['open', 'Ouvrir'], ['later', 'Plus tard'], ['open', 'Doublon']] });
    await page.waitForTimeout(300);
    const acts = await ev(() => [...document.querySelectorAll('[data-entity="toast.main"] [data-nact]')].map(n => n.textContent));
    check('8p P5/P3: the toast shows the actions, a repeated key dropped', JSON.stringify(acts) === '["Ouvrir","Plus tard"]', JSON.stringify(acts));
    await shot('8p-toast-actions');
    const w0 = await ev(() => Object.keys(decklab.wm.windows));
    await page.locator('[data-entity="toast.main"] [data-nact$=":open"]').click(); await page.waitForTimeout(400);
    check('8p P3: « Ouvrir » brings its application; the notice closes, the toast with it', await ev(() => decklab.wm.windows[decklab.wm.focus]?.app === 'notes') && !(await has('Note partagée')) && (await toast()) === null);
    await send({ app: 'music', title: 'Lecture', body: 'Morceau 1', actions: [['next', 'Suivant']], resident: true }); await page.waitForTimeout(300);
    await page.locator('[data-entity="toast.main"] [data-nact$=":next"]').click(); await page.waitForTimeout(300);
    check('8p P3: a resident notice stays after its action', await has('Lecture'));
    await ev(ids => { for (const id of Object.keys(decklab.wm.windows)) if (!ids.includes(id)) decklab.closeWindow(id); }, w0);
    // P4: the centre, grouped by application
    await ev(() => { for (let i = 1; i <= 5; i++) decklab.notify({ app: 'browser', title: 'Téléchargement ' + i, body: 'fini', actions: [['open', 'Ouvrir']] }, { toast: false }); });
    await ev(() => decklab.openCentre('main')); await page.waitForTimeout(400);
    const groups = await ev(() => [...document.querySelectorAll('[data-entity="env.main"] .ngroup')].map(g => [g.querySelector('.gt span').textContent, g.querySelectorAll('.nn').length, g.querySelector('.gt').getAttribute('aria-expanded'), g.querySelectorAll('[data-nact]').length]));
    check('8p P4: groups by application, newest first; a folded one previews three, without actions', groups[0][0] === 'Navigateur' && groups[0][1] === 3 && groups[0][2] === 'false' && groups[0][3] === 0 && groups.every(g => g[1] <= 3), JSON.stringify(groups));
    check('8p P4: one group per application', new Set(groups.map(g => g[0])).size === groups.length && groups.some(g => g[0] === 'Système'));
    await ev(() => document.querySelector('[data-entity="env.main.group.browser"]').click()); await page.waitForTimeout(400);
    const open = await ev(() => { const g = document.querySelector('[data-entity="env.main"] .ngroup'); return [g.querySelectorAll('.nn').length, g.querySelector('.gt').getAttribute('aria-expanded'), g.querySelectorAll('[data-nact]').length]; });
    check('8p P4: unfolded, the group lists every notice with its actions', open[0] === 5 && open[1] === 'true' && open[2] === 5, JSON.stringify(open));
    check('8p P7: unfolding is measured again: the centre holds its content', await ev(() => { const e = document.querySelector('[data-entity="env.main"]').getBoundingClientRect(), p = document.querySelector('[data-entity="env.main"] .epanel').getBoundingClientRect(); return p.bottom <= e.bottom + 0.5; }) && (await focused()) === 'env.main.group.browser', String(await focused()));
    await live('8p: centre unfolded');
    await shot('8p-centre');
    await ev(() => document.querySelector('[data-entity="env.main"] [data-nact$=":open"]').click()); await page.waitForTimeout(400);
    check('8p P3: an action in the centre closes its notice', (await ev(() => decklab.notices().list.filter(n => n.app === 'browser').length)) === 4);
    await ev(ids => { for (const id of Object.keys(decklab.wm.windows)) if (!ids.includes(id)) decklab.closeWindow(id); }, w0);
    if (!(await ev(() => decklab.scene().entities['env.main']?.tab === 'notifs'))) { await ev(() => decklab.openCentre('main')); await page.waitForTimeout(300); }
    await ev(() => document.querySelector('[data-entity="env.main.gclose.browser"]').click()); await page.waitForTimeout(300);
    check('8p P4: a group closes at once', (await ev(() => decklab.notices().list.filter(n => n.app === 'browser').length)) === 0 && (await ev(() => !document.querySelector('[data-entity="env.main.group.browser"]'))));
    await live('8p: group closed');
    await ev(() => decklab.setLang('en')); await page.waitForTimeout(300);
    if (!(await ev(() => decklab.scene().entities['env.main']?.tab === 'notifs'))) { await ev(() => decklab.openCentre('main')); await page.waitForTimeout(300); }
    check('8p P9: the centre’s groups are English', await ev(() => [...document.querySelectorAll('[data-entity="env.main"] .gt span:first-of-type')].map(n => n.textContent).includes('System')));
    await ev(() => decklab.setLang('fr')); await page.waitForTimeout(300);
    await page.keyboard.press('Escape');
    await ev(() => { decklab.setPref('notifRules', {}); decklab.setPref('toastMs', 4200); });
    await page.waitForTimeout(200);
  }

  // ---- tranche 8g: the shortcut table, its drift and the signed block ----
  {
    await ev(() => document.querySelector('[data-entity="card.main.module.settings"]').click());
    await page.waitForTimeout(400);
    const P = 'panel.main.settings', q = s => `[data-entity="${P}.${s}"]`;
    const click = async s => { await ev(x => document.querySelector(x).click(), q(s)); await page.waitForTimeout(200); };
    const key = (code, mods = {}) => ev(([code, mods]) => document.dispatchEvent(new KeyboardEvent('keydown', { key: /^Key/.test(code) ? code.slice(3).toLowerCase() : code, code, bubbles: true, cancelable: true, ...mods })), [code, mods]);
    const C = () => ev(() => { const c = decklab.controls(); return { rev: c.reg.rev, binds: c.reg.binds.length, conf: c.conf, rec: !!c.rec }; });
    const idx = a => ev(a => decklab.controls().reg.binds.findIndex(b => b.action === a), a);
    const block = () => ev(() => document.querySelector('.panel .conf.blk')?.textContent || '');
    await click('nav.controls');
    const c0 = await C();
    check('Contrôles shows the signed block, the drift and the table', await ev(() => !!document.querySelector('.panel .blkst') && document.querySelectorAll('.panel .drift').length === 3 && document.querySelectorAll('.panel .chord').length > 60)
      && /^# gnosix:begin rev=\d+ sha256=[0-9a-f]{64}/.test(await block()) && (await block()).includes('general:gaps_in = '));
    check('the drift: one conflict (Super+Return: foot) and two lines of the user file', await ev(() => [...document.querySelectorAll('.panel .drift .st')].map(n => n.textContent).sort().join() === 'conflit,externe,externe'));
    await shot('85-controls');
    // the table drives the lab's keys: Alt+V floats the focused window
    const w0 = await ev(() => { const w = Object.values(decklab.wm.windows).find(w => String(w.ws) === String(decklab.scene().outputs.main.ws.active) && !w.floating); decklab.wm.focus = w.id; return w.id; });
    await key('KeyV', { altKey: true });
    check('Alt+V (Super+V in the table) floats the focused window', await ev(id => decklab.wm.windows[id].floating, w0));
    await key('KeyV', { altKey: true });
    // record a new chord for it: Alt+Shift+F
    const iv = await idx('wm.togglefloating');
    await click(`k${iv}`);
    check('a click on a shortcut records the next chord', (await C()).rec && await ev(s => document.querySelector(s).getAttribute('aria-pressed') === 'true', q(`k${iv}`)));
    await key('KeyQ', { altKey: true });
    await page.waitForTimeout(150);
    check('a chord the table holds is refused, and said', (await C()).rec && await ev(() => /déjà pris par Fermer la fenêtre/.test(document.querySelector('.panel .recnote')?.textContent || '')));
    await key('KeyF', { altKey: true, shiftKey: true });
    await page.waitForTimeout(250);
    const c1 = await C();
    check('a free chord is taken: the bind, the block line and the revision follow', !c1.rec && c1.conf.includes('bind = SUPER SHIFT, F, togglefloating,') && !c1.conf.includes('bind = SUPER, V, togglefloating,') && c1.rev === c0.rev + 1);
    check('after recording, the keyboard is back on the shortcut', (await focused()) === `${P}.k${iv}`, String(await focused()));
    await ev(id => { decklab.wm.focus = id; }, w0);
    await key('KeyV', { altKey: true });
    const notV = await ev(id => !decklab.wm.windows[id].floating, w0);
    await key('KeyF', { altKey: true, shiftKey: true });
    check('the old chord does nothing, the new one acts', notV && await ev(id => decklab.wm.windows[id].floating, w0));
    await key('KeyF', { altKey: true, shiftKey: true });
    // Escape gives up a recording
    await click(`k${iv}`);
    await key('Escape');
    await page.waitForTimeout(150);
    check('Escape gives up a recording, the chord unchanged', !(await C()).rec && (await C()).conf.includes('bind = SUPER SHIFT, F, togglefloating,'));
    await live('raccourci enregistré');
    // the drift: release the conflict (the user's foot stays theirs), adopt a line of the user file
    await click('d0.release');
    const rel = await C();
    check('Libérer: Gnosix drops its Super+Return, the user line is left to them', !rel.conf.includes('gnosix-ctl action launch.terminal') && await ev(() => [...document.querySelectorAll('.panel .drift .st')].map(n => n.textContent).sort().join() === 'externe,externe,externe'));
    const ext = await ev(() => [...document.querySelectorAll('.panel .drift')].findIndex(n => n.textContent.includes('wlogout')));
    await click(`d${ext}.adopt`);
    const ad = await C();
    check('Adopter: the user line enters the table and the block, signed', /bind = SUPER, P, exec, wlogout\n[\s\S]*# gnosix:end/.test(ad.conf) && await ev(() => document.querySelectorAll('.panel .drift').length === 2 && /Adoptés de hyprland\.conf/.test(document.querySelector('.panel .setpage').textContent)));
    await live('écart résolu');
    // a hand edit: shown, never written over; imported, it enters the table
    const gaps = await ev(() => decklab.wm.cfg.gapsIn);
    await click('blk.hand');
    const hand = await C();
    check('a hand edit breaks the signature and is shown line by line', await ev(() => document.querySelector('.panel .blkst.bad') && document.querySelectorAll('.panel .edits li').length === 3));
    await ev(() => decklab.setPref('resizeOnBorder', false));
    check('nothing is written over a hand edit', (await C()).conf === hand.conf);
    await ev(() => decklab.setPref('resizeOnBorder', true));
    await shot('86-controls-hand-edit');
    await click('blk.import');
    const imp = await C();
    check('Importer: the option goes to the wm, the bind to the table, the block is signed again', await ev(g => decklab.wm.cfg.gapsIn === g + 2, gaps)
      && imp.conf.includes('bind = SUPER, H, exec, htop') && /rev=(\d+)/.exec(imp.conf)[1] > /rev=(\d+)/.exec(hand.conf)[1] && await ev(() => !document.querySelector('.panel .blkst.bad')));
    check('after an import, the keyboard is on « Simuler une retouche »', (await focused()) === `${P}.blk.hand`, String(await focused()));
    await click('blk.hand');
    await click('blk.rewrite');
    check('Réécrire: the table wins, the gap is back', await ev(g => decklab.wm.cfg.gapsIn === g + 2, gaps) && (await C()).conf.includes(`general:gaps_in = ${gaps + 2}`) && await ev(() => !document.querySelector('.panel .blkst.bad')));
    check('the table and the file are remembered', await ev(() => { const m = JSON.parse(localStorage.getItem('decklabv3.controls')); return m.reg.binds.some(b => b.key === 'F' && b.action === 'wm.togglefloating') && m.conf.includes('htop'); }));
    // remove a shortcut, add one back through « Enregistrer »
    const ip = await idx('wm.pin');
    await click(`k${ip}.remove`);
    check('a shortcut can be removed, its line leaves the block', !(await C()).conf.includes('bind = SUPER, Y, pin,') && (await focused()) === `${P}.k${ip}`);
    await ev(s => { document.querySelector(s).value = 'wm.pin'; }, q('bindact'));
    await click('bindadd');
    await key('KeyY', { altKey: true, ctrlKey: true });
    await page.waitForTimeout(250);
    check('« Enregistrer » records a chord for an unbound action', (await C()).conf.includes('bind = SUPER CTRL, Y, pin,') && (await focused()) === `${P}.k${(await C()).binds - 1}`, String(await focused()));
    await live('table modifiée');
    await ev(g => { decklab.wm.cfg.gapsIn = g; }, gaps);
    await click('ctlreset');
    check('Rétablir: the original table, its drift back', (await C()).conf.includes('bind = SUPER, V, togglefloating,') && await ev(() => document.querySelectorAll('.panel .drift').length === 3) && await ev(() => decklab.modelChecks().every(c => !c.errors.length)));
    await click('close');
  }

  // ---- tranche 8e: the fuzz — 400 random user steps, invariants after each ----
  {
    await ev(() => { decklab.setPref('barReveal', 'always'); decklab.setPref('barPanelOpen', 'click'); });
    const res = await ev(async SEED => {
      let seed = SEED; const r = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 2 ** 32, pick = a => a[Math.floor(r() * a.length)];
      const frame = () => new Promise(f => requestAnimationFrame(() => requestAnimationFrame(f)));
      const key = (k, mods = {}) => {
        const code = { g: 'KeyG', '`': 'Backquote', ' ': 'Space' }[k] || k;
        document.dispatchEvent(new KeyboardEvent('keydown', { key: k, code, bubbles: true, cancelable: true, ...mods }));
      };
      const visible = sel => [...document.querySelectorAll(sel)].filter(n => n.offsetWidth && n.offsetHeight && !n.closest('[inert]') && !n.disabled && n.getAttribute('aria-disabled') !== 'true');
      // everything a pointer can press, except the session (the lock and the
      // simulated power actions are tested on their own) and the language
      const CLICK = '#holder .deck [data-entity], #holder .bar .module, #holder .sheet .mi, #holder .envelope [data-entity], #holder .panel [data-entity], #holder .appstack [data-entity], #holder .gtab';
      const here = () => Object.values(decklab.wm.windows).filter(w => String(w.ws) === String(decklab.scene().outputs.main.ws.active)).length;
      const log = [], fails = [];
      const ops = [
        ['click', () => { const n = pick(visible(CLICK).filter(n => !/^session\.|^lang/.test(n.dataset.action || '') && !n.closest('[data-entity$=".lang"]') && !/\.lang\./.test(n.dataset.entity || ''))); if (!n) return 'none'; if (here() > 8 && n.closest('.deck')) return 'skip'; n.click(); return n.dataset.entity || n.className; }],
        ['menu', () => { const n = pick(visible('#holder .deck [data-kind=card], #holder .deck .stash')); if (!n) return 'none'; n.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })); return n.dataset.entity; }],
        ['key', () => { const k = pick(['Tab', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'Escape', 'Escape']); key(k, { shiftKey: k === 'Tab' && r() < 0.4 }); return k; }],
        ['group', () => { const w = pick(Object.keys(decklab.wm.windows).filter(id => decklab.wm.windows[id].ws !== 'stash')); if (w) decklab.wm.focus = w; const k = pick(['g', 'g', '`']); key(k, { altKey: true, shiftKey: r() < 0.3 }); return `${w} Alt+${k}`; }],
        ['resize', () => { const k = pick(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown']); key(k, { altKey: true, ctrlKey: true }); return k; }],
        ['appstack', () => { key(' ', { ctrlKey: true }); return 'Ctrl+Space'; }],
        ['notify', () => { const out = pick(['main', 'side']); decklab.notify({ app: pick(['mail', 'chat', null]), title: 'Fuzz', body: 'pas ' + log.length }, { out }); return out; }],
        ['centre', () => { decklab.openCentre(pick(['main', 'side'])); return 'centre'; }],
        ['chord', () => { const b = pick(decklab.controls().reg.binds); const code = /^[A-Z]$/.test(b.key) ? 'Key' + b.key : /^\d$/.test(b.key) ? 'Digit' + b.key : { Left: 'ArrowLeft', Right: 'ArrowRight', Up: 'ArrowUp', Down: 'ArrowDown', grave: 'Backquote', Return: 'Enter', BackSpace: 'Backspace', Page_Up: 'PageUp', Page_Down: 'PageDown', comma: 'Comma', period: 'Period', equal: 'Equal', minus: 'Minus' }[b.key] || b.key; if (here() > 8 && b.action.startsWith('launch.')) return 'skip'; key(b.key, { code, altKey: true, ctrlKey: b.mods.includes('CTRL'), shiftKey: b.mods.includes('SHIFT') }); return `${b.action}`; }],
        ['act', () => { const c = pick(Object.values(decklab.scene().entities).filter(e => e.kind === 'card')); if (!c) return 'none'; const a = here() > 8 ? 'stash' : pick(['open', 'new', 'stash', 'stash']); decklab.act(c.id, a); return `${c.id} ${a}`; }],
        ['pref', () => { const [k, v] = pick([['barReveal', 'hover'], ['barReveal', 'always'], ['deckGroups', 'groove'], ['deckGroups', 'space'], ['barPanelOpen', 'click'], ['cursorScope', 'all'], ['dnd', true], ['dnd', false], ['dnd', false]]); decklab.setPref(k, v); return `${k}=${v}`; }],
      ];
      for (let i = 0; i < 400; i++) {
        const [name, fn] = pick(ops);
        let what;
        try { what = fn(); } catch (e) { fails.push(`${i} ${name} ${log.slice(-2).join(" › ")}: threw ${e.message} @ ${(e.stack || "").split("\n").slice(1, 3).join(" ")}`); break; }
        log.push(`${name} ${what}`);
        if (i % 20 === 19) await frame();
        const bad = (i % 40 === 39 ? decklab.checks() : decklab.modelChecks()).filter(x => x.errors.length);
        if (bad.length) { fails.push(`${i} after ${log.slice(-3).join(' › ')}: ${bad.map(b => `${b.name}: ${b.errors[0]}`).join(' | ')}`); break; }
      }
      // close what the fuzz left open, back to the QA's settings
      for (let i = 0; i < 6; i++) key('Escape');
      await frame();
      decklab.setPref('barReveal', 'always'); decklab.setPref('deckGroups', 'space'); decklab.setPref('barPanelOpen', 'click'); decklab.setPref('dnd', false);
      return { fails, steps: log.length, kinds: [...new Set(log.map(l => l.split(' ')[0]))].join(',') };
    }, +(process.env.QA_FUZZ_SEED || 2026));
    check('400 random user steps keep the scene, the wm, the hand and the focus valid', !res.fails.length, res.fails[0] || `${res.steps} steps: ${res.kinds}`);
    await page.waitForTimeout(400);
    await shot('83-after-fuzz');
    await live('après le fuzz');
  }

  check('no page errors', errors.length === 0, errors.slice(0, 3).join(' | '));
  await browser.close();
  const failed = results.filter(r => !r.ok).length;
  console.log(`\n${results.length - failed} / ${results.length} passed`);
  process.exit(failed ? 1 : 0);
})();
