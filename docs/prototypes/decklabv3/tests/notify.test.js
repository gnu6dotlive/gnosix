import test from 'node:test';
import assert from 'node:assert/strict';
import { createNotices, addNotice, dismissNotice, clearNotices, toastShows, noticeErrors, MAX_NOTICES } from '../src/notify/notify.js';
import { railContributors, TOAST_END, TOAST_GAP } from '../src/render/bar.js';

test('notices: newest first, dismissed, cleared, capped, checked', () => {
  const N = createNotices();
  const a = addNotice(N, { title: 'A', at: 1 }), b = addNotice(N, { app: 'mail', title: 'B', body: 'x', at: 2 });
  assert.deepEqual(N.list.map(n => n.title), ['B', 'A']);
  assert.deepEqual(noticeErrors(N), []);
  assert.ok(dismissNotice(N, a.id));
  assert.equal(dismissNotice(N, a.id), false);
  assert.deepEqual(N.list.map(n => n.id), [b.id]);
  for (let i = 0; i < MAX_NOTICES + 10; i++) addNotice(N, { title: 'n' + i });
  assert.equal(N.list.length, MAX_NOTICES);
  assert.equal(N.list[0].title, 'n' + (MAX_NOTICES + 9));
  assert.deepEqual(noticeErrors(N), []);
  clearNotices(N);
  assert.equal(N.list.length, 0);
  // a broken list is caught
  N.list.push({ id: 1, title: '' }, { id: 1, title: 'x' });
  assert.ok(noticeErrors(N).length >= 2);
});

test('a toast shows unless « Ne pas déranger » or the toasts are off', () => {
  assert.ok(toastShows({ dnd: false, toasts: true }));
  assert.ok(!toastShows({ dnd: true, toasts: true }));
  assert.ok(!toastShows({ dnd: false, toasts: false }));
});

test('the toast is a block toward the far end of the rail, after the envelope when they would meet', () => {
  const len = 1000, toast = { along: 200, across: 60 };
  const alone = railContributors({ len, d: 0, toast });
  assert.equal(alone.list.length, 1);
  assert.equal(alone.toastBox.b + 12, len - TOAST_END);
  // an envelope from the corner: the toast keeps its place while they do not meet
  const small = railContributors({ len, d: 0, envelope: { along: 300, across: 200 }, toast });
  assert.deepEqual(small.toastBox, alone.toastBox);
  // a long envelope pushes it after itself, a gap apart
  const long = railContributors({ len, d: 0, envelope: { along: 700, across: 200 }, toast });
  assert.equal(long.toastBox.a - 12, 700 + 24 + TOAST_GAP);
  // no room left: no block (the centre keeps the notice)
  const full = railContributors({ len, d: 0, envelope: { along: 900, across: 200 }, toast });
  assert.equal(full.toastBox, null);
  assert.equal(full.list.length, 1);
  // the revealed band lifts it with the rest of the rail
  assert.equal(railContributors({ len, d: 30, toast }).toastBox.bottom, alone.toastBox.bottom + 30);
});
