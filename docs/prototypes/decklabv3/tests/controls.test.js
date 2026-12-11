import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { sha256 } from '../src/controls/sha256.js';
import * as C from '../src/controls/controls.js';
import { configLines } from '../src/wm/hyprconf.js';
import { WM_DEFAULTS } from '../src/wm/wm.js';

test('sha256 matches node', () => {
  for (const s of ['', 'abc', 'é'.repeat(100), 'x'.repeat(55), 'x'.repeat(56), 'x'.repeat(64), 'bind = SUPER, Q, killactive,'])
    assert.equal(sha256(s), createHash('sha256').update(s).digest('hex'));
});

test('the default registry checks, and every action has a label and a group', () => {
  const reg = C.defaultRegistry();
  assert.deepEqual(C.registryErrors(reg), []);
  const groups = new Set(C.GROUPS.map(g => g[0]));
  for (const [id, a] of Object.entries(reg.actions)) {
    assert.ok(groups.has(a.group), id);
    assert.notEqual(C.actionLabel(reg, id), id, `${id} has no label`);
  }
  assert.equal(C.actionLabel(reg, 'wm.ws.3'), 'Aller à l’espace 3');
  assert.equal(C.actionLabel(reg, 'wm.resize.l'), 'Bord à gauche');
  assert.equal(C.actionLabel(reg, 'launch.files', a => a === 'files' ? 'Fichiers' : a), 'Lancer Fichiers');
});

test('the registry check refuses two binds on one chord and an unknown action', () => {
  const reg = C.defaultRegistry();
  reg.binds.push({ mods: ['SUPER'], key: 'q', action: 'wm.pin', origin: 'owned' });
  assert.match(C.registryErrors(reg).join(), /two binds/);
  const r2 = C.defaultRegistry();
  r2.binds[0].action = 'nope';
  assert.match(C.registryErrors(r2).join(), /unknown action/);
  assert.match(C.registryErrors({ rev: 0, actions: {}, binds: [] }).join(), /rev/);
});

test('a key event gives the chord Hyprland names; Alt stands for Super', () => {
  assert.deepEqual(C.chordOfEvent({ code: 'KeyG', altKey: true }), { mods: ['SUPER'], key: 'G' });
  assert.deepEqual(C.chordOfEvent({ code: 'Backquote', altKey: true, shiftKey: true }), { mods: ['SUPER', 'SHIFT'], key: 'grave' });
  assert.deepEqual(C.chordOfEvent({ code: 'ArrowLeft', altKey: true, ctrlKey: true }), { mods: ['SUPER', 'CTRL'], key: 'Left' });
  assert.deepEqual(C.chordOfEvent({ code: 'Digit0', metaKey: true }), { mods: ['SUPER'], key: '0' });
  assert.equal(C.chordOfEvent({ code: 'AltLeft', altKey: true }), null);
  assert.equal(C.keyName('F13'), null);
  assert.equal(C.keyName('PageDown'), 'Page_Down');
  // every key the table binds is one a key event can give
  const names = new Set([...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map(c => 'Key' + c).concat([...'0123456789'].map(d => 'Digit' + d),
    ['Space', 'Escape', 'Enter', 'Backspace', 'Tab', 'Backquote', 'Comma', 'Period', 'Equal', 'Minus', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'PageUp', 'PageDown'], Array.from({ length: 12 }, (_, i) => 'F' + (i + 1))).map(C.keyName));
  for (const b of C.defaultRegistry().binds) assert.ok(names.has(b.key), b.key);
});

test('the signed block round-trips, holds the wm config first, and sees a hand edit', () => {
  const reg = C.defaultRegistry(), config = configLines(WM_DEFAULTS, [{ app: 'calc', float: true, w: 360, h: 520 }]);
  const conf = C.writeBlock(reg, C.USER_CONF, config);
  const blk = C.readBlock(conf);
  assert.ok(blk.found && blk.intact && blk.rev === 1);
  assert.deepEqual(blk.body.split('\n').slice(0, config.length), config);
  const edited = conf.replace('bind = SUPER, Q, killactive,', 'bind = SUPER, Q, exec, kitty');
  assert.equal(C.readBlock(edited).intact, false);
  assert.deepEqual(C.handEdits(reg, edited, config).map(e => e.change).sort(), ['added', 'removed']);
  assert.equal(C.readBlock(C.writeBlock(reg, edited, config)).intact, true);
  // the rest of the user's file is kept, the block written once
  assert.ok(conf.startsWith(C.USER_CONF.trimEnd()));
  assert.equal(C.writeBlock(reg, conf, config).match(/gnosix:begin/g).length, 1);
});

test('syncBlock writes only on a change, moves the rev, and never over a hand edit', () => {
  const reg = C.defaultRegistry(), cfg = configLines(WM_DEFAULTS, []);
  let { conf, written } = C.syncBlock(reg, C.USER_CONF, cfg);
  assert.ok(written);
  assert.equal(C.syncBlock(reg, conf, cfg).written, false);
  const more = configLines({ ...WM_DEFAULTS, gapsIn: 9 }, []);
  const r = C.syncBlock(reg, conf, more);
  assert.ok(r.written && C.readBlock(r.conf).rev === 2 && C.readBlock(r.conf).intact);
  const edited = r.conf.replace('general:gaps_in = 9', 'general:gaps_in = 3');
  const b = C.syncBlock(reg, edited, cfg);
  assert.ok(b.blocked && b.conf === edited);
  // re-signed as it is, the hand edit becomes the reference
  assert.ok(C.readBlock(C.resign(edited)).intact);
});

test('launch binds carry the id and a fallback; wm binds stay native', () => {
  const reg = C.defaultRegistry();
  assert.equal(C.bindLine(reg, reg.binds.find(b => b.action === 'launch.browser')), 'bind = SUPER, B, exec, gnosix-ctl action launch.browser || firefox');
  assert.equal(C.bindLine(reg, reg.binds.find(b => b.action === 'wm.killactive')), 'bind = SUPER, Q, killactive,');
  assert.equal(C.bindLine(reg, reg.binds.find(b => b.action === 'wm.resize.l')), 'bind = SUPER CTRL, Left, resizeactive, -40 0');
});

test('read-back: one conflict, two external; adopt and release resolve them', () => {
  const reg = C.defaultRegistry();
  const rows = C.classify(reg, C.parseBinds(C.writeBlock(reg, C.USER_CONF)));
  const by = (rs, s) => rs.filter(r => r.state === s);
  // Super+Return is in the user's file and in the block: the user's line is read first
  assert.equal(by(rows, 'conflict').length, 1);
  assert.equal(by(rows, 'conflict')[0].live.arg, 'foot');
  assert.equal(by(rows, 'external').length, 2);
  assert.equal(by(rows, 'missing').length, 0);
  // adopting the user's terminal keeps foot and ends the conflict
  const id = C.adopt(reg, by(rows, 'conflict')[0]);
  assert.equal(id, 'adopted.super-return');
  assert.deepEqual(C.registryErrors(reg), []);
  const rows2 = C.classify(reg, C.parseBinds(C.writeBlock(reg, C.USER_CONF)));
  assert.equal(by(rows2, 'conflict').length, 0);
  assert.ok(by(rows2, 'adopted').length);
  // releasing it drops the bind and the adopted action with it
  C.release(reg, by(rows2, 'adopted')[0]);
  assert.ok(!reg.actions[id]);
  assert.deepEqual(C.registryErrors(reg), []);
  // an external line adopted becomes a bind of the table
  const ext = by(rows, 'external').find(r => r.live.arg === 'wlogout');
  C.adopt(reg, ext);
  assert.equal(C.bindLine(reg, reg.binds.at(-1)), 'bind = SUPER, P, exec, wlogout');
});

test('conflicts while recording: the table, then the user file, never the bind itself', () => {
  const reg = C.defaultRegistry();
  const live = C.parseBinds(C.writeBlock(reg, C.USER_CONF));
  assert.equal(C.conflictsFor(reg, live, ['SUPER'], 'Q')[0].by, 'gnosix');
  const q = reg.binds.find(b => b.action === 'wm.killactive');
  assert.deepEqual(C.conflictsFor(reg, live, ['SUPER'], 'Q', q), []);
  assert.deepEqual(C.conflictsFor(reg, live, ['SUPER'], 'P').map(c => c.by), ['hyprland']);
  assert.equal(C.conflictsFor(reg, live, ['SUPER', 'CTRL'], 'K').length, 0);
});

test('importing a hand edit: an added bind is adopted, a removed one released, an option returned', () => {
  const reg = C.defaultRegistry(), config = configLines(WM_DEFAULTS, []);
  const conf = C.writeBlock(reg, C.USER_CONF, config);
  const edited = conf.replace('bind = SUPER, Q, killactive,', 'bind = SUPER, Q, exec, hyprctl kill')
    .replace('bind = SUPER, Y, pin,\n', '')
    .replace('general:gaps_in = 5', 'general:gaps_in = 8')
    .replace('# gnosix:end', 'bind = SUPER, H, exec, htop\n# gnosix:end');
  assert.equal(C.readBlock(edited).intact, false);
  const r = C.importEdits(reg, edited, config);
  assert.deepEqual(r, { options: ['general:gaps_in = 8'], adopted: 2, released: 1, ignored: 0 });
  assert.deepEqual(C.registryErrors(reg), []);
  assert.ok(!reg.binds.some(b => b.action === 'wm.pin'));
  assert.equal(C.bindLine(reg, C.bindFor(reg, ['SUPER'], 'Q')), 'bind = SUPER, Q, exec, hyprctl kill');
  assert.ok(C.bindFor(reg, ['SUPER'], 'H'));
  // written again, the block holds what was imported, signed
  const again = C.writeBlock(reg, edited, config);
  assert.ok(C.readBlock(again).intact && again.includes('bind = SUPER, H, exec, htop'));
});

test('driftRows: what the user is asked about', () => {
  const reg = C.defaultRegistry();
  const rows = C.driftRows(reg, C.writeBlock(reg, C.USER_CONF));
  assert.deepEqual(rows.map(r => r.state).sort(), ['conflict', 'external', 'external']);
});
