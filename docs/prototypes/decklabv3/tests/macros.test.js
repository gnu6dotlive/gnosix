import test from 'node:test';
import assert from 'node:assert/strict';
import { defaultRegistry, registryErrors, bindLine, blockBody, actionLabel, oneLine } from '../src/controls/controls.js';
import { seed, addOutput } from '../src/render/seed.js';
import { createStore, handErrors, sceneErrors } from '../src/tx/tx.js';
import { createWM } from '../src/wm/wm.js';

const bindOf = (reg, id) => reg.binds.find(b => b.action === id);

test('8o O1: two macros of the v2 in the table, « Mode focus » on Super+F1', () => {
  const reg = defaultRegistry();
  assert.deepEqual(reg.actions['macro.focus-mode'].steps, ['wm.ws.3', 'launch.terminal', 'launch.browser', 'notifications.dnd']);
  assert.deepEqual(reg.actions['macro.morning'].steps, ['wm.ws.1', 'launch.browser', 'launch.files']);
  assert.deepEqual(bindOf(reg, 'macro.focus-mode'), { mods: ['SUPER'], key: 'F1', action: 'macro.focus-mode', origin: 'owned' });
  assert.deepEqual(registryErrors(reg), []);
  assert.equal(actionLabel(reg, 'macro.focus-mode'), '★ Mode focus');
  assert.equal(actionLabel(reg, 'cmd.screenshot'), 'Capture de zone');
});

test('8o O2: a macro is one exec line without a fallback; a command keeps its fallback on one line', () => {
  const reg = defaultRegistry();
  assert.equal(bindLine(reg, bindOf(reg, 'macro.focus-mode')), 'bind = SUPER, F1, exec, gnosix-ctl action macro.focus-mode');
  reg.actions['cmd.colorpick'].cmd = 'hyprpicker\n-a';
  assert.equal(bindLine(reg, bindOf(reg, 'cmd.colorpick')), 'bind = SUPER SHIFT, C, exec, gnosix-ctl action cmd.colorpick || hyprpicker -a');
  assert.ok(blockBody(reg).split('\n').every(l => l.startsWith('bind = ')), 'every line of the block is a bind');
  assert.equal(oneLine(' a\r\nb '), 'a b');
});

test('8o O2: the table refuses an unknown step, a macro in a macro, a malformed macro or command', () => {
  const reg = defaultRegistry();
  reg.actions['macro.morning'].steps.push('nope', 'macro.focus-mode');
  reg.actions['macro.bad'] = { kind: 'macro', name: 'x' };
  reg.actions['cmd.bad'] = { kind: 'command' };
  const e = registryErrors(reg).join('\n');
  assert.match(e, /macro\.morning: unknown step nope/);
  assert.match(e, /macro\.morning: a macro in a macro \(macro\.focus-mode\)/);
  assert.match(e, /macro\.bad: a malformed macro/);
  assert.match(e, /cmd\.bad: a command without its line/);
});

test('8o O7: the joker is a common card of every hand, keyed joker:<macro>; J10 holds', () => {
  const st = createStore(), wm = createWM();
  seed(st, wm, { outputs: ['main'] });
  const j = st.scene.entities['card.main.macro.focus-mode'];
  assert.equal(j.app, 'joker:macro.focus-mode');
  assert.equal(j.macro, 'macro.focus-mode');
  assert.equal(j.scope, 'common');
  assert.equal(j.label, 'Mode focus');
  addOutput(st, 'side');
  assert.equal(st.scene.entities['card.side.macro.focus-mode']?.macro, 'macro.focus-mode', 'an output switched on later gets the joker');
  assert.deepEqual(handErrors(st.scene), []);
  assert.deepEqual(sceneErrors(st.scene), []);
  // armed again (another macro): it carries its macro, its id has no colon
  st.dispatch({ type: 'hand.arm', app: 'joker:macro.morning', label: 'Matin', scope: 'common', output: 'main' });
  const m = Object.values(st.scene.entities).filter(e => e.macro === 'macro.morning');
  assert.equal(m.length, 2);
  assert.ok(m.every(e => !e.id.includes(':')), m.map(e => e.id).join());
  assert.deepEqual(handErrors(st.scene), []);
});
