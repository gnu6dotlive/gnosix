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

test('an option line edited by hand is read back only when its value is one the control offers', async () => {
  const { optionFromLine } = await import('../src/wm/hyprconf.js');
  assert.deepEqual(optionFromLine('general:gaps_in = 8'), ['gapsIn', 8]);
  assert.deepEqual(optionFromLine('dwindle:preserve_split = false'), ['preserveSplit', false]);
  assert.deepEqual(optionFromLine('dwindle:force_split = 2'), ['forceSplit', 2]);
  assert.deepEqual(optionFromLine('general:layout = master'), ['layout', 'master']);
  assert.equal(optionFromLine('general:gaps_in = 99'), null);
  assert.equal(optionFromLine('general:layout = scroller'), null);
  assert.equal(optionFromLine('misc:vfr = true'), null);
  assert.equal(optionFromLine('bind = SUPER, H, exec, htop'), null);
});

test('8y Y1/Y4/Y7: follow_mouse and the veil are written to hyprland.conf and read back; a value outside their choices is refused', async () => {
  const { WM_DEFAULTS } = await import('../src/wm/wm.js');
  const { configLines, optionFromLine, FOLLOW_HINTS, WM_OPTIONS } = await import('../src/wm/hyprconf.js');
  assert.equal(WM_DEFAULTS.followMouse, 1); assert.equal(WM_DEFAULTS.dimInactive, false); assert.equal(WM_DEFAULTS.dimStrength, 0.2);
  const lines = configLines({ ...WM_DEFAULTS, followMouse: 2, dimInactive: true, dimStrength: 0.4 }, []);
  for (const l of ['input:follow_mouse = 2', 'decoration:dim_inactive = true', 'decoration:dim_strength = 0.4']) assert.ok(lines.includes(l), l + ' in ' + lines.join(' | '));
  assert.deepEqual(optionFromLine('input:follow_mouse = 3'), ['followMouse', 3]);
  assert.deepEqual(optionFromLine('decoration:dim_inactive = true'), ['dimInactive', true]);
  assert.deepEqual(optionFromLine('decoration:dim_strength = 0.3'), ['dimStrength', 0.3]);
  assert.equal(optionFromLine('input:follow_mouse = 4'), null);
  assert.equal(optionFromLine('decoration:dim_strength = 0.95'), null);
  const { optionOk } = await import('../src/wm/hyprconf.js');
  assert.ok(optionOk('followMouse', 2) && !optionOk('followMouse', 7) && !optionOk('followMouse', '2'));
  assert.ok(optionOk('dimStrength', 0.8) && !optionOk('dimStrength', 0.9) && optionOk('dimInactive', false) && !optionOk('dimInactive', 1));
  // each mode says what it does
  assert.equal(FOLLOW_HINTS.length, WM_OPTIONS.find(o => o[0] === 'followMouse')[2][1].length);
});
