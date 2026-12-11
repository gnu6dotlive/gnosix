import test from 'node:test';
import assert from 'node:assert/strict';
import { PRESETS, KEPT_PREFS, presetState, matchPreset, tunables, cleanPrefs, cleanRails } from '../src/lab/presets.js';

const D = {
  prefs: { barReveal: 'hover', barPanelOpen: 'hover', stashForm: 'pile', stashCap: 4, hiddenApps: [], notifRules: {}, dnd: false, reducedMotion: 'system', lang: 'fr' },
  wm: { layout: 'dwindle', gapsIn: 6, orientation: 'left' },
  rails: { main: 'left', side: 'right' },
};
const cur = s => ({ prefs: s.prefs, wm: s.wm, rails: s.rails });

test('8s H3: the presets of Q-17, the v2\'s first (Gnosix, Master, Bar en haut), then the v3\'s', () => {
  assert.deepEqual(PRESETS.map(p => p.id), ['gnosix', 'master', 'topbar', 'barAlways', 'stashPerApp', 'clickPanels']);
  assert.deepEqual(KEPT_PREFS, ['lang', 'dnd', 'notifRules', 'hiddenApps', 'reducedMotion']);
});

test('8s H3: a preset is the defaults plus its values; it never carries a kept pref', () => {
  const m = presetState('master', D);
  assert.deepEqual(m.wm, { layout: 'master', gapsIn: 6, orientation: 'center' });
  assert.deepEqual(m.rails, D.rails);
  assert.equal(m.prefs.barReveal, 'hover');
  for (const k of KEPT_PREFS) assert.ok(!(k in m.prefs), k);
  assert.deepEqual(presetState('topbar', D).rails, { main: 'top', side: 'top' }, 'the Bar on the top edge of every output');
  assert.equal(presetState('barAlways', D).prefs.barReveal, 'always');
  assert.equal(presetState('stashPerApp', D).prefs.stashForm, 'perApp');
  assert.equal(presetState('clickPanels', D).prefs.barPanelOpen, 'click');
  assert.equal(presetState('nope', D), null);
  assert.deepEqual(tunables({ a: 1, lang: 'en', dnd: true }), { a: 1 });
});

test('8s H4: the state names its preset, or none; only the outputs switched on count', () => {
  assert.equal(matchPreset(cur({ prefs: tunables(D.prefs), wm: D.wm, rails: { main: 'left' } }), D), 'gnosix');
  for (const p of PRESETS) assert.equal(matchPreset(cur(presetState(p.id, D)), D), p.id, p.id);
  const s = presetState('master', D);
  assert.equal(matchPreset({ ...s, wm: { ...s.wm, gapsIn: 9 } }, D), null);
  assert.equal(matchPreset({ ...presetState('gnosix', D), rails: { main: 'right' } }, D), null);
});

test('8s H5: a stored set is cleaned: unknown keys, other types, the language and a bad reduced motion are dropped', () => {
  const got = cleanPrefs({ barReveal: 'always', stashCap: '7', nope: 1, lang: 'en', hiddenApps: ['mail', 3], notifRules: { mail: 'silent' }, reducedMotion: 'sometimes', dnd: true }, D.prefs);
  assert.deepEqual(got, { barReveal: 'always', notifRules: { mail: 'silent' }, dnd: true });
  assert.deepEqual(cleanPrefs({ reducedMotion: 'always', stashCap: 6 }, D.prefs), { reducedMotion: 'always', stashCap: 6 });
  assert.deepEqual(cleanPrefs(null, D.prefs), {});
  assert.deepEqual(cleanPrefs([1], D.prefs), {});
  assert.deepEqual(cleanRails({ main: 'top', side: 'down', moon: 'left' }, ['main', 'side']), { main: 'top' });
});
