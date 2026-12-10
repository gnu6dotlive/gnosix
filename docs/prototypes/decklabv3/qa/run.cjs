// decklabv3 — asserting QA in a headless browser. Exit code 1 on any failure.
//   node qa/run.cjs <out-dir> [playwright-core path] [chromium path]
const path = require('path');
const fs = require('fs');
const PW = process.argv[3] || '/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core';
const CHROME = process.argv[4] || process.env.HOME + '/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell';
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
  const shot = n => page.screenshot({ path: `${OUT}/${n}.png` });
  const live = async label => {
    for (const row of await ev(() => decklab.checks())) check(`${label}: ${row.name}`, !row.errors.length, row.errors.slice(0, 2).join('; '));
  };

  check('two outputs are drawn', (await page.locator('.out').count()) === 2);
  check('every Bar module and card carries the role of its kind', await ev(() =>
    [...document.querySelectorAll('[data-kind=module],[data-kind=card]')].every(n => n.getAttribute('role') === 'button' && n.getAttribute('aria-label'))));
  check('the Bar and the Deck are toolbars', await ev(() =>
    [...document.querySelectorAll('[data-kind=bar],[data-kind=deck]')].every(n => n.getAttribute('role') === 'toolbar')));
  check('the Bar modules keep their order', await ev(() => [...document.querySelectorAll('[data-out=main] [data-kind=module]')].map(n => n.dataset.module).join() === 'session,workspaces,clock,status'));
  const nameCut = () => ev(() => [...document.querySelectorAll('.card .nm')].filter(n => n.style.display !== 'none' && n.getBoundingClientRect().width > n.parentElement.getBoundingClientRect().width + 0.5).length);
  check('no card name pokes out of its card', (await nameCut()) === 0);
  await live('at rest');
  await shot('01-rest');

  // the hover wave: the shape follows the animated cards, with no topology revision
  const before = await ev(() => decklab.store.topologyRevision);
  const card = page.locator('[data-entity="card.main.2"]');
  const b = await card.boundingBox();
  await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 6 });
  await page.waitForTimeout(500);
  await live('hover on the second card');
  check('no card name pokes out of its card while hovering', (await nameCut()) === 0);
  check('the hovered card shows its name whole', await ev(() => document.querySelector('[data-entity="card.main.2"] .nm').style.display !== 'none'));
  check('the hover wave is a motion: no topology revision', (await ev(() => decklab.store.topologyRevision)) === before);
  await shot('02-hover-second-card');
  for (const i of [1, 4, 7]) {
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

  check('no page errors', errors.length === 0, errors.slice(0, 3).join(' | '));
  await browser.close();
  const failed = results.filter(r => !r.ok).length;
  console.log(`\n${results.length - failed} / ${results.length} passed`);
  process.exit(failed ? 1 : 0);
})();
