import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { sha256 } from '../src/sha256.js';
import * as C from '../src/controls.js';

test('sha256 matches node', () => {
  for (const s of ['', 'abc', 'é'.repeat(100), 'x'.repeat(55), 'x'.repeat(56), 'x'.repeat(64), 'bind = SUPER, Q, killactive,'])
    assert.equal(sha256(s), createHash('sha256').update(s).digest('hex'));
});

test('the signed block round-trips and detects hand edits', () => {
  const reg = C.defaultRegistry();
  const conf = C.writeBlock(reg, C.USER_CONF);
  const blk = C.readBlock(conf);
  assert.ok(blk.found && blk.intact && blk.rev === 1);
  const edited = conf.replace('bind = SUPER, Q, killactive,', 'bind = SUPER, Q, exec, kitty');
  assert.equal(C.readBlock(edited).intact, false);
  const edits = C.handEdits(reg, edited);
  assert.deepEqual(edits.map(e => e.change).sort(), ['added', 'removed']);
  assert.equal(C.readBlock(C.writeBlock(reg, edited)).intact, true);
});

test('launch binds carry the id and a fallback', () => {
  const reg = C.defaultRegistry();
  const line = C.bindLine(reg, reg.binds.find(b => b.action === 'launch.browser'));
  assert.equal(line, 'bind = SUPER, B, exec, gnosix-ctl action launch.browser || firefox');
});

test('read-back classification', () => {
  const reg = C.defaultRegistry();
  const conf = C.writeBlock(reg, C.USER_CONF);
  const live = C.parseBinds(conf);
  const rows = C.classify(reg, live);
  const by = s => rows.filter(r => r.state === s);
  // SUPER+Return is in both the user's conf and the block: the user's line comes first.
  assert.equal(by('conflict').length, 1);
  assert.equal(by('conflict')[0].live.arg, 'foot');
  assert.equal(by('external').length, 2);
  assert.equal(by('missing').length, 0);
  // Adopting the user's terminal keeps foot and stops the conflict.
  C.adopt(reg, by('conflict')[0]);
  const rows2 = C.classify(reg, C.parseBinds(C.writeBlock(reg, C.USER_CONF)));
  assert.equal(rows2.filter(r => r.state === 'conflict').length, 0);
  assert.ok(rows2.some(r => r.state === 'adopted'));
});

test('conflicts while recording', () => {
  const reg = C.defaultRegistry();
  const live = C.parseBinds(C.USER_CONF);
  assert.equal(C.conflictsFor(reg, live, ['SUPER'], 'Q')[0].by, 'gnosix');
  assert.equal(C.conflictsFor(reg, live, ['SUPER'], 'P')[0].by, 'hyprland');
  assert.equal(C.conflictsFor(reg, live, ['SUPER', 'CTRL'], 'K').length, 0);
});

test('options and rules live in the signed block, before the binds; a hand edit of one is seen', () => {
  const reg = C.defaultRegistry();
  reg.config = [...C.optionLines({ 'general:gaps_in': 5, 'dwindle:preserve_split': true }), ...C.ruleLines([{ app: 'calc', float: true, w: 400, h: 300 }, { app: 'chat', ws: 3, silent: true }])];
  const conf = C.writeBlock(reg, C.USER_CONF);
  const blk = C.readBlock(conf);
  assert.ok(blk.intact);
  const lines = blk.body.split('\n');
  assert.deepEqual(lines.slice(0, 5), ['general:gaps_in = 5', 'dwindle:preserve_split = true', 'windowrulev2 = float, class:^(calc)$', 'windowrulev2 = size 400 300, class:^(calc)$', 'windowrulev2 = workspace 3 silent, class:^(chat)$']);
  const edited = conf.replace('general:gaps_in = 5', 'general:gaps_in = 8');
  assert.deepEqual(C.handEdits(reg, edited).map(e => e.change).sort(), ['added', 'removed']);
});
