// Q9 v2 web capture: serve the Agnosix mockup build, load a frozen scene state
// through decklab.loadSceneState, and screenshot #holder at the state's output
// size so it can be compared with the native capture of the same state.
//
//   node tools/q9_web_capture.cjs <desk-dir> <state.json> <out.png> <width> <height>
//
// Playwright and Chromium come from the desk QA environment, overridable via
// Q9_PLAYWRIGHT and Q9_CHROME.
const fs = require('fs');
const path = require('path');
const desk = process.argv[2];
const statePath = process.argv[3];
const outPath = process.argv[4];
const width = Number(process.argv[5]);
const height = Number(process.argv[6]);
const action = process.argv[7] || '';
const pw = process.env.Q9_PLAYWRIGHT || '/usr/lib/node_modules/@playwright/cli/node_modules/playwright-core';
const chrome = process.env.Q9_CHROME || path.join(process.env.HOME, '.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell');
const { serveDist } = require(path.join(desk, 'qa/serve.cjs'));
const { chromium } = require(pw);

(async () => {
  const state = JSON.parse(fs.readFileSync(statePath, 'utf8'));
  const server = await serveDist();
  const port = server.address().port;
  const browser = await chromium.launch({ executablePath: chrome, args: ['--no-sandbox'] });
  try {
    // fit() scales outputs to (stage - 32): a viewport of W+32 x H+32 with
    // the lab chrome hidden gives an exact 1:1 #holder of W x H.
    const ctx = await browser.newContext({ viewport: { width: width + 32, height: height + 32 }, reducedMotion: 'reduce' });
    const page = await ctx.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(`http://127.0.0.1:${port}/agnosix/maquette/`);
    await page.waitForFunction(() => window.decklab && typeof window.decklab.loadSceneState === 'function', { timeout: 15000 });
    await page.addStyleTag({ content: `
      .top, #maquetteBanner, #side { display: none !important; }
      .app { display: block !important; height: 100vh !important; }
      .work { display: block !important; grid-template-columns: none !important; min-height: 0 !important; }
      #stage { position: fixed !important; inset: 0 !important; width: 100vw !important; height: 100vh !important; padding: 16px !important; display: block !important; overflow: hidden !important; }
    `});
    await page.waitForTimeout(900);
    const res = await page.evaluate(s => window.decklab.loadSceneState(s), state);
    if (!res.ok) {
      console.error('STATE_REFUSED ' + JSON.stringify(res.errors));
      process.exitCode = 2;
      return;
    }
    await page.evaluate(() => window.dispatchEvent(new Event('resize')));
    await page.waitForTimeout(900);
    await page.mouse.move(2, 2);
    await page.waitForTimeout(300);
    if (action === 'utilities') {
      // Same observed state as the native capture: the mockup's quick-settings
      // module carries simulated values, so the pair would compare different
      // data (volume, brightness, SSID) instead of rendering.
      if (process.env.Q9_QUICK_STATE) {
        const patch = JSON.parse(process.env.Q9_QUICK_STATE);
        await page.evaluate(patch => {
          const entities = window.decklab.store.scene.entities;
          const entity = Object.values(entities).find(e => e.module === 'quick-settings'
            && e.state && Object.prototype.hasOwnProperty.call(e.state, 'volume'));
          if (!entity) throw new Error('utilities: quick-settings entity not found');
          window.decklab.store.dispatch({ type: 'entity.set', id: entity.id, patch: { state: { ...entity.state, ...patch } } });
        }, patch);
        await page.waitForTimeout(150);
      }
      const quick = page.locator('.bar .module[data-module=quick-settings]');
      const box = await quick.boundingBox();
      if (!box) throw new Error('utilities: quick-settings module not found');
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await page.waitForTimeout(400);
      await page.mouse.move(16 + 700, 16 + 500);
      await page.waitForTimeout(500);
      if (await page.locator('.envelope').count() === 0) {
        throw new Error('utilities: quick-settings envelope did not open');
      }
    }
    if (action === 'reglages' || action === 'reglages-deck' || action === 'reglages-mouvements' || action === 'reglages-controles' || action === 'reglages-bar' || action === 'reglages-advanced') {
      const pageName = action === 'reglages-deck' ? 'deck' : action === 'reglages-mouvements' ? 'motion' : action === 'reglages-controles' ? 'controls' : action === 'reglages-bar' ? 'bar' : action === 'reglages-advanced' ? 'advanced' : 'appearance';
      const gear = page.locator('.deck [data-entity="card.main.module.settings"]').first();
      const box = await gear.boundingBox();
      if (!box) throw new Error('reglages: settings deck module not found');
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await page.waitForTimeout(700);
      if (await page.locator('.panel.settings').count() === 0) {
        throw new Error('reglages: settings panel did not open');
      }
      const nav = page.locator(`.panel.settings [data-page="${pageName}"]`).first();
      if (await nav.count() === 0) throw new Error(`reglages: ${pageName} nav not found`);
      await nav.click();
      await page.waitForTimeout(600);
      await page.mouse.move(16 + 700, 16 + 500);
      await page.waitForTimeout(500);
      if (await page.locator(`.panel.settings .setpage[data-page="${pageName}"]`).count() === 0) {
        throw new Error(`reglages: ${pageName} page not shown`);
      }
      if (action === 'reglages-mouvements' || action === 'reglages-controles') {
        // ADR-025: Mouvements and Contrôles are product Settings pages in
        // gnosix. The mockup still prints its former lab-only notes and lab
        // badges over LAB_PAGES entries; hide that stale chrome so the pair
        // compares the product pages both sides actually own.
        const pageId = action === 'reglages-mouvements' ? 'motion' : 'controls';
        await page.addStyleTag({ content: `
          .panel.settings .setpage[data-page="${pageId}"] > p.note { display: none !important; }
          .panel.settings .nv .lab { display: none !important; }
          .panel.settings .setpage[data-page="${pageId}"] .lab { display: none !important; }
        `});
        await page.waitForTimeout(150);
      }
    }
    if (action === 'applications' || action === 'applications-modes') {
      const apps = page.locator('.deck [data-entity="card.main.module.apps"]').first();
      const box = await apps.boundingBox();
      if (!box) throw new Error('applications: appstack deck module not found');
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await page.waitForTimeout(700);
      if (await page.locator('.appstack').count() === 0) {
        throw new Error('applications: appstack did not open');
      }
      if (action === 'applications-modes') {
        const input = page.locator('.appstack .asfield input').first();
        await input.click();
        await page.keyboard.type('@');
        await page.waitForTimeout(650);
        const shown = await page.locator('.appstack .asprop:not([hidden])').count();
        if (shown === 0) throw new Error('applications-modes: proposal not shown');
      }
      await page.mouse.move(16 + 700, 16 + 500);
      await page.waitForTimeout(500);
    }
    if (action === 'deck-hover') {
      const card = page.locator('.deck .card[data-kind=card]').first();
      const box = await card.boundingBox();
      if (!box) throw new Error('deck-hover: deck card not found');
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.waitForTimeout(950);
      if (await page.locator('.deck .tab').count() === 0 && await page.locator('.deck .name').count() === 0) {
        // The wave/hover still paints even if the tab uses another class.
        await page.waitForTimeout(200);
      }
    }
    if (action === 'bar-menu' || action === 'bar-edition') {
      const clock = page.locator('.bar .module[data-module=clock]');
      const box = await clock.boundingBox();
      if (!box) throw new Error(`${action}: clock module not found`);
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2, { button: 'right' });
      await page.waitForTimeout(200);
      if (await page.locator('.envelope').count() === 0) {
        throw new Error(`${action}: menu envelope did not open`);
      }
      if (action === 'bar-edition') {
        await page.locator('.envelope .eb[data-action="barmenu.bar"]').click();
        await page.waitForTimeout(200);
        await page.locator('.envelope .eb[data-action="barmenu.edit"]').click();
        await page.waitForTimeout(400);
        if (await page.locator('.bar.editing').count() !== 1) {
          throw new Error('bar-edition: Bar did not enter edit mode');
        }
      }
      await page.mouse.move(16 + 700, 16 + 500);
      await page.waitForTimeout(500);
    }
    if (errors.length) console.error('PAGEERRORS ' + JSON.stringify(errors));
    await page.locator('#holder').screenshot({ path: outPath });
    console.log(`WEB_OK ${width}x${height} ${outPath}`);
  } finally {
    await browser.close();
    server.close();
  }
})().catch(e => { console.error(e); process.exit(1); });
