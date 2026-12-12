import test from 'node:test';
import assert from 'node:assert/strict';
import { PRESETS, KEPT_PREFS, presetState, matchPreset, tunables, cleanPrefs, cleanRails, CHOICES, RANGES } from '../src/lab/presets.js';

const D = {
  prefs: { barReveal: 'hover', barPanelOpen: 'hover', barPanels: 'envelope', cornerSnap: true, cornerSnapPx: 40, envGlide: true, barBumps: false, barDirect: false, barBud: false, barDrops: false, extrudeStyle: 'pousse', extrudeContent: 'porte', matterSpring: 'souple', matterK: 380, matterC: 31.2, matterM: 1, holeCorner: 'circle', matterRender: 'webgl', matTint: 'graphite', matOpacity: 0.84, matBlur: 22, edgeLight: 0.36, matLight: 0, matLightAngle: 315, matGrain: 0, matGlass: 0, barThick: 60, frame: 10, deckPad: 10, shapeFillet: 24, shapeRound: 8, shapeMargin: 6, shapeHole: 18, deckHides: false, moduleForm: 'tokens', tokScale: 0.66, ctxShare: 0.55, tokStack: true, cardTab: true, tabH: 26, polTab: 'leave', shellRing: true, shellInGraph: true, logoAnim: 'lid', deckEdge: 'auto', reserveDeck: false, stashBadge: true, reach: 2.5, tempo: 1, holdMs: 180, slop: 6, breakout: 60, winHoldMs: 480, tilt: 0.6, flightMs: 320, flip: true, motion: {}, polAppstack: 'outside', polPanel: 'outside', polSheet: 'outside', polIdleMs: 3000, borderA: '#ff6a00', borderB: '#ff6a00', borderAngle: 45, borderInactive: '#30373e', stashForm: 'pile', stashCap: 4, stashSpreadHover: true, cardForm: 'playing', cardFace: 'ivory', cardSize: 48, magnify: 1.5, composition: 'row', fanArc: 0.6, fanRot: 9, fanLift: 12, dictBubble: 'companion', dictGap: 20, dictPublisher: true, screen2: 'off', screen2Side: 'right', labMod: 'ALT', guides: false, heat: false, graph: false, hiddenApps: [], notifRules: {}, dnd: false, reducedMotion: 'system', lang: 'fr' },
  wm: { layout: 'dwindle', gapsIn: 6, orientation: 'left' },
  rails: { main: 'left', side: 'right' },
};
const cur = s => ({ prefs: s.prefs, wm: s.wm, rails: s.rails });

test('8s H3: the presets of Q-17, the v2\'s first (Gnosix, Master, Bar en haut), then the v3\'s', () => {
  assert.deepEqual(PRESETS.map(p => p.id), ['gnosix', 'master', 'topbar', 'barAlways', 'stashPerApp', 'clickPanels', 'tiles', 'fan', 'tarot']);
  // (8z: the second screen is the outputs, which a preset keeps)
  // (9a: the lab's Super and its drawings, the lab's own instruments)
  assert.deepEqual(KEPT_PREFS, ['lang', 'dnd', 'notifRules', 'hiddenApps', 'reducedMotion', 'screen2', 'screen2Side', 'labMod', 'guides', 'heat', 'graph']);
});

test('8s H3: a preset is the defaults plus its values; it never carries a kept pref', () => {
  const m = presetState('master', D);
  // (8y, Y6: the v2's Master, follow_mouse 2 and the veil included)
  assert.deepEqual(m.wm, { layout: 'master', gapsIn: 6, orientation: 'center', followMouse: 2, dimInactive: true });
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

test('8v V7: the v2\'s card presets (Tuiles, Éventail, Tarot); « Bar en haut » takes the dark faces', () => {
  assert.equal(presetState('tiles', D).prefs.cardForm, 'tile');
  const f = presetState('fan', D).prefs;
  assert.deepEqual([f.composition, f.fanArc, f.fanRot, f.fanLift, f.cardForm], ['fan', 0.7, 10, 14, 'playing']);
  const t = presetState('tarot', D).prefs;
  assert.deepEqual([t.cardForm, t.cardSize, t.composition, t.fanArc, t.fanRot, t.magnify], ['tarot', 44, 'fan', 0.5, 6, 1.35]);
  assert.equal(presetState('topbar', D).prefs.cardFace, 'dark');
  assert.equal(presetState('gnosix', D).prefs.composition, 'row', 'a row by default (Q-20)');
});

test('8v V8: a stored card setting outside its values is dropped', () => {
  assert.deepEqual(cleanPrefs({ cardForm: 'hexagon', cardFace: 'dark', composition: 'spiral', cardSize: 200, magnify: 1.8, fanRot: -3 }, D.prefs), { cardFace: 'dark', magnify: 1.8 });
  for (const [k, vals] of Object.entries(CHOICES)) for (const v of vals) assert.deepEqual(cleanPrefs({ [k]: v }, D.prefs), { [k]: v }, k + ' ' + v);
  for (const [k, ends] of Object.entries(RANGES)) for (const v of ends) assert.deepEqual(cleanPrefs({ [k]: v }, D.prefs), { [k]: v }, k + ' ' + v);
});

test('8x X10: the bubble\'s form and distance are kept; an unknown form or a distance out of range is dropped', () => {
  assert.deepEqual(cleanPrefs({ dictBubble: 'balloon', dictGap: 4, dictPublisher: 'yes' }, D.prefs), {});
  assert.deepEqual(cleanPrefs({ dictBubble: 'corner', dictGap: 32, dictPublisher: false }, D.prefs), { dictBubble: 'corner', dictGap: 32, dictPublisher: false });
});

test('8z Z5: the second screen\'s form and side are kept when they check; a preset never carries them', () => {
  assert.deepEqual(cleanPrefs({ screen2: 'qhd', screen2Side: 'left' }, D.prefs), { screen2: 'qhd', screen2Side: 'left' });
  assert.deepEqual(cleanPrefs({ screen2: 'ultrawide', screen2Side: 'up' }, D.prefs), {});
  for (const p of PRESETS) assert.ok(!('screen2' in presetState(p.id, D).prefs) && !('screen2Side' in presetState(p.id, D).prefs), p.id);
});

test('9a A6: the lab\'s Super is kept when it is one of the v2\'s three; a preset never carries it nor the drawings', () => {
  for (const m of ['ALT', 'CTRL+ALT', 'LATCH']) assert.deepEqual(cleanPrefs({ labMod: m }, D.prefs), { labMod: m });
  assert.deepEqual(cleanPrefs({ labMod: 'SUPER', guides: 'yes', heat: true }, D.prefs), { heat: true });
  for (const p of PRESETS) for (const k of ['labMod', 'guides', 'heat', 'graph']) assert.ok(!(k in presetState(p.id, D).prefs), p.id + ' ' + k);
});
