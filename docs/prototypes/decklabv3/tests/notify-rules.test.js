// 8p: the shell's rules, urgency, actions and groups (gnos-notifications).
import test from 'node:test';
import assert from 'node:assert/strict';
import { createNotices, addNotice, admit, toastable, ruleOf, pairActions, invokeAction, dismissGroup, groupNotices, noticeErrors, PREVIEW } from '../src/notify/notify.js';

test('a rule per application: show by default, silent keeps without a toast, off keeps nothing (P1)', () => {
  const prefs = { dnd: false, toasts: true, notifRules: { mail: 'silent', chat: 'off', music: 'nonsense' } };
  assert.equal(ruleOf(prefs, 'files'), 'show');
  assert.equal(ruleOf(prefs, 'music'), 'show');
  assert.equal(ruleOf(prefs, null), 'show');
  assert.deepEqual(admit(prefs, { app: 'files', urgency: 'normal' }), { keep: true, toast: true, rule: 'show' });
  assert.deepEqual(admit(prefs, { app: 'mail', urgency: 'critical' }), { keep: true, toast: false, rule: 'silent' });
  assert.deepEqual(admit(prefs, { app: 'chat', urgency: 'critical' }), { keep: false, toast: false, rule: 'off' });
});

test('« Ne pas déranger » lets a critical through, unless that is turned off (P2, the shell’s test)', () => {
  const p = { dnd: false, toasts: true, critThroughDnd: true, notifRules: {} };
  assert.ok(toastable(p, { app: 'mail', urgency: 'normal' }));
  p.dnd = true;
  assert.ok(!toastable(p, { app: 'mail', urgency: 'normal' }));
  assert.ok(toastable(p, { app: 'mail', urgency: 'critical' }));
  p.critThroughDnd = false;
  assert.ok(!toastable(p, { app: 'mail', urgency: 'critical' }));
  p.critThroughDnd = true; p.notifRules.mail = 'silent';
  assert.ok(!toastable({ ...p, dnd: false }, { app: 'mail', urgency: 'critical' }));
  // the lab's own switch « Afficher les toasts » stops them all
  assert.ok(!toastable({ dnd: false, toasts: false }, { app: 'files', urgency: 'critical' }));
});

test('actions are paired; an empty, unlabelled or repeated key is dropped (P3)', () => {
  assert.deepEqual(pairActions([['open', 'Ouvrir'], ['', 'x'], ['open', 'Again'], ['later'], { key: 'later', label: 'Plus tard' }]),
    [{ key: 'open', label: 'Ouvrir' }, { key: 'later', label: 'Plus tard' }]);
});

test('an invoked action closes the notice unless it is resident (P3, N06)', () => {
  const N = createNotices();
  const a = addNotice(N, { app: 'mail', title: 'A', actions: [['open', 'Ouvrir']] });
  const r = addNotice(N, { app: 'music', title: 'R', actions: [['next', 'Suivante']], resident: true });
  assert.equal(invokeAction(N, a.id, 'nope'), null);
  assert.deepEqual(invokeAction(N, r.id, 'next'), { id: r.id, key: 'next', app: 'music', closed: false });
  assert.deepEqual(invokeAction(N, a.id, 'open'), { id: a.id, key: 'open', app: 'mail', closed: true });
  assert.deepEqual(N.list.map(n => n.id), [r.id]);
  assert.deepEqual(noticeErrors(N), []);
});

test('the centre groups by application, newest first, and a group closes at once (P4)', () => {
  const N = createNotices();
  addNotice(N, { app: 'mail', title: 'm1' });
  addNotice(N, { app: 'chat', title: 'c1', urgency: 'low' });
  addNotice(N, { title: 'lab' });
  addNotice(N, { app: 'mail', title: 'm2', urgency: 'critical' });
  const g = groupNotices(N.list);
  assert.deepEqual(g.map(x => x.app), ['mail', null, 'chat']);
  assert.deepEqual(g[0].entries.map(n => n.title), ['m2', 'm1']);
  assert.equal(g[0].urgency, 'critical');
  assert.equal(g[2].urgency, 'low');
  assert.equal(PREVIEW, 3);
  assert.equal(dismissGroup(N, 'mail'), 2);
  assert.deepEqual(N.list.map(n => n.title), ['lab', 'c1']);
  assert.equal(dismissGroup(N, null), 1);
});

test('a bad urgency or repeated action keys are caught', () => {
  const N = createNotices();
  addNotice(N, { title: 'x', urgency: 'weird' });
  assert.equal(N.list[0].urgency, 'normal');
  N.list[0].actions = [{ key: 'a', label: 'A' }, { key: 'a', label: 'B' }];
  N.list[0].urgency = 'loud';
  assert.equal(noticeErrors(N).length, 2);
});
