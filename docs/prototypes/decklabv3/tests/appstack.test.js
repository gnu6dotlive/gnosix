import test from 'node:test';
import assert from 'node:assert/strict';
import { parseQuery, fieldIntent, propose, withMode, fuzzyScore, stackContent, MODES } from '../src/appstack/search.js';

// the shell's own cases (product_application_search.rs, stack_modes.rs)
test('8n N6: a mode prefix alone selects the mode; @cx is a name', () => {
  assert.deepEqual(parseQuery('@c '), { mode: 'c', text: '' });
  assert.deepEqual(parseQuery('@c graphics'), { mode: 'c', text: 'graphics' });
  assert.equal(parseQuery('@cx').mode, 'n');
  for (const [raw, text] of [['@n ', ''], ['@n fire', 'fire'], ['fire', 'fire']]) assert.deepEqual(parseQuery(raw), { mode: 'n', text });
});

test('8n N6: the field is browse, proposing, search or an unknown mode', () => {
  assert.equal(fieldIntent('').kind, 'browse');
  assert.equal(fieldIntent('   ').kind, 'browse');
  assert.deepEqual(fieldIntent('@co'), { kind: 'proposing', token: 'co' });
  assert.equal(fieldIntent('@c term').kind, 'search');
  assert.equal(fieldIntent('@zz term').kind, 'unknown');
  assert.equal(fieldIntent('@q term').kind, 'unknown');
});

test('8n N6: @ proposes the nine modes; a letter names its mode first; a choice writes its prefix', () => {
  assert.equal(propose('').length, 9);
  assert.equal(propose('c')[0], 'c');
  assert.ok(propose('co').includes('e'), 'Commande begins with co');
  assert.deepEqual(propose('xyz'), []);
  assert.equal(withMode('@co', 'e'), '@e ');
  assert.equal(withMode('@k files', 'c'), '@c files');
  assert.equal(withMode('files', 'n'), 'files');
  assert.equal(MODES.length, 9);
});

test('8n N6: the fuzzy score orders exact > prefix > substring > letters in order', () => {
  const s = q => fuzzyScore('Terminal', q);
  assert.ok(s('terminal') > s('term') && s('term') > s('min') && s('min') > s('tml'));
  assert.equal(fuzzyScore('Terminal', 'zz'), null);
  assert.ok(fuzzyScore('Fichiers', 'fic hi') != null, 'every term must match');
});

const CAT = [
  { id: 'files', name: 'Fichiers', cat: 'system', exec: 'nautilus', keywords: ['dossier'] },
  { id: 'terminal', name: 'Terminal', cat: 'dev', terminal: true, exec: 'foot' },
  { id: 'code', name: 'Code', cat: 'dev', exec: 'code' },
  { id: 'browser', name: 'Navigateur', cat: 'internet', exec: 'firefox' },
  { id: 'calc', name: 'Calculatrice', cat: 'system', exec: 'gnome-calculator' },
  { id: 'chat', name: 'Discussion', cat: 'internet', exec: 'discord' },
];
const CATS = ['internet', 'dev', 'media', 'system'];

test('8n N5/N7: browsing shows the frequent row, then A–Z under grouped letters; no empty category', () => {
  const c = stackContent(CAT, { cats: CATS, cols: 3, frequency: { terminal: 3, code: 1 } });
  assert.equal(c.intent, 'browse');
  // (8u K1: « ★ Jokers » is always last, marked empty when the table has no macro)
  assert.deepEqual(c.rail.map(r => r.cat), ['all', 'internet', 'dev', 'system', 'jokers'], 'media holds nothing: not offered');
  assert.equal(c.rail.at(-1).empty, true);
  assert.ok(c.rail.every(r => r.count === null), 'no counts while browsing');
  assert.deepEqual(c.sections[0], { heading: 'Fréquentes', ids: ['terminal', 'code'], frequent: true });
  const letters = c.sections.slice(1);
  assert.deepEqual(letters.flatMap(s => s.ids), ['calc', 'code', 'chat', 'files', 'browser', 'terminal'].sort((a, b) => CAT.find(x => x.id === a).name.localeCompare(CAT.find(x => x.id === b).name)));
  assert.ok(letters.every(s => s.ids.length <= 3), 'a group never passes a row');
  assert.ok(letters.some(s => /–/.test(s.heading)), 'consecutive letters share a heading');
});

test('8n N5/N7: searching: no headings, counts per category, an empty one marked; the category scopes', () => {
  const c = stackContent(CAT, { cats: CATS, cols: 6, text: 'te' });
  assert.equal(c.sections.length, 1);
  assert.equal(c.sections[0].heading, null);
  assert.equal(c.sections[0].ids[0], 'terminal', 'the prefix ranks first');
  const internet = c.rail.find(r => r.cat === 'internet'), dev = c.rail.find(r => r.cat === 'dev');
  assert.ok(dev.count >= 1 && !dev.empty);
  assert.equal(typeof internet.count, 'number');
  const z = stackContent(CAT, { cats: CATS, text: 'zzz' });
  assert.deepEqual(z.order, []);
  assert.ok(z.rail.every(r => r.empty));
  const scoped = stackContent(CAT, { cats: CATS, text: 'te', cat: 'system' });
  assert.ok(scoped.order.every(id => CAT.find(a => a.id === id).cat === 'system'));
});

test('8n N6: modes search their field; terminal mode keeps terminal apps; an unknown mode finds nothing', () => {
  assert.deepEqual(stackContent(CAT, { cats: CATS, text: '@e foot' }).order, ['terminal']);
  assert.deepEqual(stackContent(CAT, { cats: CATS, text: '@k doss' }).order, ['files']);
  assert.deepEqual(stackContent(CAT, { cats: CATS, text: '@t ' }).order, ['terminal']);
  const u = stackContent(CAT, { cats: CATS, text: '@zz x' });
  assert.equal(u.intent, 'unknown');
  assert.deepEqual(u.order, []);
  const p = stackContent(CAT, { cats: CATS, text: '@' });
  assert.equal(p.intent, 'proposing');
  assert.equal(p.proposals.length, 9);
  assert.equal(p.sections.length > 0, true, 'while proposing, the grid still browses');
});

test('8n N11: a hidden app is not offered, nor counted', () => {
  const c = stackContent(CAT, { cats: CATS, hidden: new Set(['code', 'terminal']), text: 'co' });
  assert.ok(!c.order.includes('code'));
  const b = stackContent(CAT, { cats: CATS, hidden: new Set(['code', 'terminal']) });
  assert.ok(!b.rail.some(r => r.cat === 'dev'), 'a category left empty by hiding is not offered');
});

const JK = [{ id: 'joker:macro.focus-mode', name: 'Mode focus' }, { id: 'joker:macro.morning', name: 'Matin' }];

test('8u K1/K2: « ★ Jokers » last, always; its tiles in table order; never in « Tout »', () => {
  const all = stackContent(CAT, { cats: CATS, jokers: JK });
  assert.equal(all.rail.at(-1).cat, 'jokers');
  assert.equal(all.rail.at(-1).empty, false);
  assert.ok(!all.order.some(id => id.startsWith('joker:')), 'Tout lists the apps only');
  const j = stackContent(CAT, { cats: CATS, jokers: JK, cat: 'jokers' });
  assert.equal(j.scope, 'jokers');
  assert.deepEqual(j.sections, [{ heading: null, ids: ['joker:macro.focus-mode', 'joker:macro.morning'] }]);
  const none = stackContent(CAT, { cats: CATS, jokers: [], cat: 'jokers' });
  assert.equal(none.scope, 'jokers', 'the rubric stays, even empty');
  assert.deepEqual(none.order, []);
});

test('8u K3: searched by name with the shell score, counted on the rail; another mode finds none', () => {
  const s = stackContent(CAT, { cats: CATS, jokers: JK, text: 'mat' });
  assert.equal(s.rail.at(-1).count, 1);
  assert.equal(stackContent(CAT, { cats: CATS, jokers: JK, text: 'mat', cat: 'jokers' }).order[0], 'joker:macro.morning');
  const e = stackContent(CAT, { cats: CATS, jokers: JK, text: '@e mat', cat: 'jokers' });
  assert.deepEqual(e.order, []);
  assert.equal(e.rail.at(-1).empty, true);
  assert.deepEqual(stackContent(CAT, { cats: CATS, jokers: JK, text: '@zz x', cat: 'jokers' }).order, []);
});
