import test from 'node:test';
import assert from 'node:assert/strict';
import { defaultRegistry, writeBlock, receiptOf, addReceipt, RECEIPTS_KEPT, USER_CONF, readBlock } from '../src/controls/controls.js';

// 9b, the v2's receipts (04-panels.js applyControls, 11-main.js seedDesktop)
test('9b R1: a receipt reads the block back: its revision, the table\'s shortcuts, the conflicts, the reason', () => {
  const reg = defaultRegistry(), conf = writeBlock(reg, USER_CONF, []);
  const r = receiptOf(reg, conf, 'démarrage', '12:00:00');
  assert.deepEqual(Object.keys(r), ['at', 'rev', 'n', 'bad', 'why']);
  assert.equal(r.rev, readBlock(conf).rev);
  assert.equal(r.n, reg.binds.length);
  assert.equal(r.why, 'démarrage');
  assert.equal(r.at, '12:00:00');
  // the user's file binding a chord of the table elsewhere is a conflict
  const b = reg.binds[0];
  const theirs = conf + `\nbind = ${b.mods.join(' ')}, ${b.key}, exec, htop\n`;
  assert.equal(receiptOf(reg, theirs, 'x', '').bad, r.bad + 1);
});

test('9b R2: the newest first, six kept', () => {
  assert.equal(RECEIPTS_KEPT, 6);
  let list = [];
  for (let i = 0; i < 9; i++) list = addReceipt(list, { why: String(i) });
  assert.deepEqual(list.map(r => r.why), ['8', '7', '6', '5', '4', '3']);
});
