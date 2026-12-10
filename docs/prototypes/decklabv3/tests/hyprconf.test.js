import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WM_OPTIONS, OPTION_LABELS, optionValue, ruleErrors, rulesErrors, optionLines, ruleLines } from '../src/wm/hyprconf.js';
import { WM_DEFAULTS, createWM, openWindow } from '../src/wm/wm.js';

test('every option is an engine key with a label, listed once', () => {
  const keys = WM_OPTIONS.map(o => o[0]);
  assert.equal(new Set(keys).size, keys.length);
  for (const k of keys) { assert.ok(k in WM_DEFAULTS, k); assert.ok(OPTION_LABELS[k], k); }
});

test('a control value comes back in the option’s type', () => {
  assert.equal(optionValue('gapsIn', '7', WM_DEFAULTS), 7);
  assert.equal(optionValue('preserveSplit', 'true', WM_DEFAULTS), true);
  assert.equal(optionValue('forceSplit', '2', WM_DEFAULTS), 2);
  assert.equal(optionValue('layout', 'master', WM_DEFAULTS), 'master');
});

test('rules are checked: app, size, workspace, pin needs float, one rule per app', () => {
  assert.deepEqual(ruleErrors({ app: 'calc', float: true, w: 360, h: 520 }), []);
  assert.equal(ruleErrors({ app: 'calc', float: true, w: 50 }).length, 1);
  assert.equal(ruleErrors({ app: 'calc', ws: 11 }).length, 1);
  assert.deepEqual(ruleErrors({ app: 'calc', ws: 'special' }), []);
  assert.equal(ruleErrors({ app: 'calc', pin: true }).length, 1);
  assert.equal(ruleErrors({ app: 'x' }, ['calc']).length, 1);
  assert.equal(rulesErrors([{ app: 'calc' }, { app: 'calc' }]).length, 1);
});

test('the lines for hyprland.conf', () => {
  assert.ok(optionLines(WM_DEFAULTS).includes('dwindle:preserve_split = false'));
  assert.deepEqual(ruleLines([{ app: 'calc', float: true, w: 360, h: 520, pin: true }, { app: 'mail', ws: 3, silent: true }]), [
    'windowrulev2 = float, class:^(calc)$', 'windowrulev2 = size 360 520, class:^(calc)$', 'windowrulev2 = pin, class:^(calc)$',
    'windowrulev2 = workspace 3 silent, class:^(mail)$',
  ]);
});

test('the engine applies a rule when the app opens', () => {
  const wm = createWM();
  wm.rules = [{ app: 'calc', float: true, w: 360, h: 520 }, { app: 'mail', ws: 3, silent: true }];
  const c = openWindow(wm, 'calc'), m = openWindow(wm, 'mail');
  assert.ok(wm.windows[c].floating && wm.windows[c].float.w === 360 && wm.windows[c].float.h === 520);
  assert.equal(wm.windows[m].ws, 3);
  assert.equal(wm.active, 1, 'silent: the workspace does not follow');
});
