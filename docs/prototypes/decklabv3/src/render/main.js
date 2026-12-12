// decklabv3's page: one store (the scene), one wm (the windows), one view per
// output. The loop draws; it never decides. Everything a test needs is on
// window.decklab.
import { createStore, sceneErrors, handErrors, moduleErrors, moduleEntity, moduleLayout, restoreModules, DECKMODULE_ORDER } from '../tx/tx.js';
import { createWM, exportLayout, importLayout, openWindow, focusWindow, stashWindow, drawWindow, stashList, moveToWorkspace, moveWindowTo, snapshotLayout, restoreLayout, dropHint, WM_DEFAULTS, toggleGroup, changeGroupActive, moveOutOfGroup, moveIntoGroup, resizeTiled, checkInvariants, closeWindow, toggleFloating, togglePin, togglePseudo, centerWindow, toggleSplit, swapSplit, swapWindows, windowInDirection, focusLast } from '../wm/wm.js';
import { defaultContracts, flightContracts } from '../motion/motion.js';
import { APPS, APP_META, appName, appIcon, appColor, isJoker, TRAY_APPS } from './seed.js';
import { seed, addOutput, OUTPUT_SPECS } from './seed.js';
import { icon } from '../icons.js';
import { PRESETS, presetState, matchPreset, cleanPrefs, cleanRails, tunables } from '../lab/presets.js';
import { createView, SHAPE } from './view.js';
import { filterTable, labJSON as labJSONOf } from './settings.js';
import { WM_OPTIONS, optionOk, optionValue, rulesErrors, configLines, optionFromLine } from '../wm/hyprconf.js';
import { defaultRegistry, registryErrors, readBlock, writeBlock, syncBlock, driftRows, adopt, release, importEdits, conflictsFor, parseBinds, chordOfEvent, superHeld, receiptOf, addReceipt, chordKey, chordLabel, bindFor, actionLabel, USER_CONF, oneLine } from '../controls/controls.js';
import { key as a11yKey, surfaceStack, regions, lightDismiss, openersOf } from '../a11y/a11y.js';
import { applyTokens, TOKENS } from './tokens.js';
import { press, step, slotAt } from '../gesture/drag.js';
import { withMode, fieldIntent } from '../appstack/search.js';
import { borderAt, edgeCursor, resizeFloat } from '../gesture/resize.js';
import { toSide } from '../topology/material.js';
import { RAIL_WIDTH, BORDER_THICKNESS, isHorizontal } from '../topology/rail.js';
import { dialLevel, dragAxis } from './barmatter.js';
import { secondRect, SCREEN2_DESC } from '../topology/outputs.js';
import { ARROWS } from '../lab/overlays.js';
import { cardDims, DECK, deckOptions, moduleForm } from './deck-layout.js';
import { dictFace, activation, nextState, scriptText } from './dictation.js';
import { stashPiles, pileId, pileFor, STASH_CAP } from '../scene/stash.js';
import { setLang, getLang, tr } from './i18n.js';
import { createNotices, addNotice, dismissNotice, clearNotices, noticeErrors, admit, toastable, invokeAction, dismissGroup, noticeById } from '../notify/notify.js';

// the lab remembers its language, as it remembers its layout
const SAVED_LANG = (() => { try { return localStorage.getItem('decklabv3.lang') === 'en' ? 'en' : 'fr'; } catch (e) { return 'fr'; } })();
setLang(SAVED_LANG);
document.documentElement.lang = SAVED_LANG;

applyTokens(document.documentElement);
document.documentElement.dataset.theme = 'dark';

const store = createStore();
const wm = createWM({ layout: 'dwindle', gapsIn: 6, gapsOut: 12 });
// the lab's settings are remembered (8s H5, the v2's): the prefs and the
// side of each output's Bar; a stored value that does not check is dropped
const PREFS_KEY = 'decklabv3.prefs';
const SAVED_PREFS = (() => { try { const v = JSON.parse(localStorage.getItem(PREFS_KEY) || 'null'); return v && typeof v === 'object' ? v : {}; } catch (e) { return {}; } })();
// the second screen (Q-05 A: none by default; 8z: its form and side are
// prefs); a lab that remembered the portrait switched on by the old key keeps it
const SCREEN0 = { screen2: 'off', screen2Side: 'right', ...cleanPrefs(SAVED_PREFS.prefs, { screen2: 'off', screen2Side: 'right' }) };
try { if (!SAVED_PREFS.prefs?.screen2 && localStorage.getItem('decklabv3.outputs') === 'main,side') SCREEN0.screen2 = 'portrait'; } catch (e) {}
const screenSpec = (form, side) => ({ rect: secondRect(form, side, OUTPUT_SPECS.main.rect), desc: SCREEN2_DESC[form] });
seed(store, wm, SCREEN0.screen2 === 'off' ? { outputs: ['main'] } : { outputs: ['main', 'side'], specs: { side: screenSpec(SCREEN0.screen2, SCREEN0.screen2Side) } });
const railsKept = cleanRails(SAVED_PREFS.rails, Object.keys(OUTPUT_SPECS));
const keepRail = id => { const r = railsKept[id]; if (r && store.scene.outputs[id] && store.scene.outputs[id].rail !== r) store.dispatch({ type: 'output.set', id, patch: { rail: r } }); };
for (const id of Object.keys(store.scene.outputs)) keepRail(id);
// the modules' place, per output (8j): kept when a module is moved, put back
// on the seed at start and when an output comes back; a bad record is ignored
const MOD_KEY = 'decklabv3.modules';
const keptModules = () => { try { const v = JSON.parse(localStorage.getItem(MOD_KEY) || '{}'); return v && typeof v === 'object' ? v : {}; } catch (e) { return {}; } };
const placeModules = out => { for (const i of restoreModules(store.scene, out, keptModules()[out])) store.dispatch(i); };
function saveModules() {
  const all = keptModules();
  for (const o of Object.keys(store.scene.outputs)) all[o] = moduleLayout(store.scene, o);
  try { localStorage.setItem(MOD_KEY, JSON.stringify(all)); } catch (e) {}
}
for (const o of Object.keys(store.scene.outputs)) placeModules(o);
store.dispatch({ type: 'lang.set', lang: SAVED_LANG });
// the lab remembers its layout, as the shell does: a stored snapshot is data,
// checked whole before it is applied; a bad one is dropped and the seed stays
const LAYOUT_KEY = 'decklabv3.layout';
try {
  const raw = localStorage.getItem(LAYOUT_KEY);
  if (raw && !importLayout(wm, JSON.parse(raw))) localStorage.removeItem(LAYOUT_KEY);
} catch (e) { localStorage.removeItem(LAYOUT_KEY); }
// the wm's options and the rules per app (Réglages › Fenêtres), remembered
// apart from the layout; a stored set that does not check is dropped whole
const WM_KEY = 'decklabv3.wm', WM_CFG0 = WM_DEFAULTS;
// the lab's own defaults for the wm's options (a preset starts from them)
const WM_LAB0 = Object.fromEntries(WM_OPTIONS.map(([k]) => [k, wm.cfg[k]]));
const DEFAULT_RULES = [{ app: 'calc', float: true, w: 360, h: 520 }, { app: 'mail', ws: 3, silent: true }];
wm.rules = JSON.parse(JSON.stringify(DEFAULT_RULES));
try {
  const raw = JSON.parse(localStorage.getItem(WM_KEY) || 'null');
  const appIds = APPS.map(a => a[0]);
  if (raw && Array.isArray(raw.rules) && !rulesErrors(raw.rules, appIds).length && raw.cfg && typeof raw.cfg === 'object') {
    wm.rules = raw.rules;
    for (const [k] of WM_OPTIONS) if (k in raw.cfg && typeof raw.cfg[k] === typeof wm.cfg[k] && optionOk(k, raw.cfg[k])) wm.cfg[k] = raw.cfg[k];
  } else if (raw) localStorage.removeItem(WM_KEY);
} catch (e) { localStorage.removeItem(WM_KEY); }
const saveWm = () => { try { localStorage.setItem(WM_KEY, JSON.stringify({ cfg: Object.fromEntries(WM_OPTIONS.map(([k]) => [k, wm.cfg[k]])), rules: wm.rules })); } catch (e) {} syncCtl('options de fenêtres'); markPreset(); };

const holder = document.getElementById('holder');
// the session: lock is real, the other four are simulated (as v2)
let locked = false;
const noticeEl = document.getElementById('notice');
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const motion = defaultContracts();
// the lab's settings (the Réglages edit them)
const prefs = {
  barReveal: 'hover', barRevealReserves: false, barHideMs: 450,
  // the v2's material (Apparence): its tint, its opacity over the blurred
  // wallpaper, the blur, the light on its edge (v3's look by default)
  matTint: 'graphite', matOpacity: 0.84, matBlur: 22, edgeLight: 0.36,
  // 10 · M5: the material composed in the canvas: the rim's light (and where
  // it comes from), the grain, the glass; off by default (the v3's look)
  matLight: 0, matLightAngle: 315, matGrain: 0, matGlass: 0,
  // the v2's Bar thickness, and the Deck's edge (auto is the bottom; never
  // the Bar's: it then takes the opposite one) and whether it reserves its
  // band from the windows (v2:src/ui/00-core.js:84, 01-windows.js:6)
  barThick: RAIL_WIDTH, deckEdge: 'auto', reserveDeck: false,
  // the v2's frame thickness (Avancé), the shell's BORDER_THICKNESS by default
  frame: BORDER_THICKNESS,
  // the v2's « Retrait des cartes du bord » (Avancé)
  deckPad: DECK.pad,
  // the shape's radii and margin (Avancé), kept like every setting (the v2's
  // shoulder, smoothing and margin, within the v3's checked ranges)
  shapeFillet: SHAPE.fillet, shapeRound: SHAPE.round, shapeMargin: SHAPE.margin, shapeHole: SHAPE.holeRadius,
  // 10 · M3: the hole's corners (a circle or a Lamé curve) and the matter's paint
  holeCorner: 'circle', matterRender: 'webgl',
  // the v2's « Masqué jusqu'au bord »: the Deck rises when the pointer reaches its edge
  deckHides: false,
  // the lock's style (LOCK-01): the same lock, three paints (veil, panel, filter)
  lockStyle: 'veil',
  // the modules' form (Q-33, the v2's four): tokens by default; a token's size
  // (v2 0.66 of the card's smaller side) and « selon la place »'s threshold
  moduleForm: 'tokens', tokScale: 0.66, ctxShare: 0.55, tokStack: true,
  // the name over a hovered card (the v2's 'tab', its height v2 26)
  cardTab: true, tabH: 26, polTab: 'leave',
  // the v2's keyboard on the shell (Q-35): the focus frame on the Bar and the
  // Deck (off, the selection keeps its matter), Super+arrows from a window at
  // the edge reach them, and the Session cube's animation
  shellRing: true, shellInGraph: true, logoAnim: 'lid',
  // the v2's Deck tunables: the count on a pile, the wave's reach (in cards),
  // the tempo of the wave and the Bar's reveal (1: as declared)
  stashBadge: true, reach: 2.5, tempo: 1,
  // the v2's gesture (Comportement): the press that lifts a card, the move
  // that is still a click, the distance out of the Deck that grabs, the hold
  // that takes a window as a card
  holdMs: 180, slop: 6, breakout: 60, winHoldMs: 480,
  // a carried card's lean, the flights' tempo (320 ms: as declared) and
  // whether a card turns over into its window on landing (the v2's)
  tilt: 0.6, flightMs: 320, flip: true,
  // the v2's Mouvements: per contract, the operator's duration, path, turn
  motion: {},
  // the v2's Surfaces page: how each held surface closes. « outside » is
  // Q-02 A (a press outside it); « persist » only by Escape or its own
  // button; « leave » once the pointer has left it; « idle » after idleMs
  // with the pointer away. The Bar's envelope has its own (Bar page).
  polAppstack: 'outside', polPanel: 'outside', polSheet: 'outside', polIdleMs: 3000,
  barPanelOpen: 'hover', barPanelDwellMs: 180,
  // the v2's A beside Q-04 B: one envelope whose content follows the module
  // (the default), or one panel per module, each coming out afresh
  barPanels: 'envelope',
  // 9d, the v2's: the envelope stands at its module; near a corner (its edge
  // within cornerSnapPx of it) it fuses with that corner (Q-29)
  cornerSnap: true, cornerSnapPx: 40,
  // Q-32: the envelope glides from one module to the next (0: a cut)
  envGlide: true,
  // 10 · M4 (Q-40), the Bar beyond the v2, each track a setting (off: the v2's
  // Bar): modules in bumps, direct manipulation, buds, drops
  barBumps: false, barDirect: false, barBud: false, barDrops: false,
  extrudeStyle: 'pousse', extrudeContent: 'porte', matterSpring: 'souple', matterK: 380, matterC: 31.2, matterM: 1,
  // the v2's focus model: the cursor gives the keyboard (scope), a key pins it,
  // and the cursor takes it back after retakePx when mouseRefocus is on
  cursorScope: 'all', mouseRefocus: true, retakePx: 8,
  // a window's border resizes it (Hyprland's resize_on_border)
  resizeOnBorder: true,
  // the v2's focus frame: the active border's two colours and their angle,
  // the inactive border (v3's tokens by default: one colour, as before)
  borderA: TOKENS.primary, borderB: TOKENS.primary, borderAngle: 45, borderInactive: TOKENS['well-edge'],
  // notifications: « Ne pas déranger » silences the toasts, never the centre
  dnd: false, toasts: true, toastMs: 4200,
  // 8p, the shell's: a rule per application (show, silent, off; none is
  // show), and a critical passes « Ne pas déranger » unless this is off
  notifRules: {}, critThroughDnd: true,
  // 8q, the v2's: the cache's form (one pack, or one pile per app capped at
  // stashCap piles, the rest in « + »), Q-15
  stashForm: 'pile', stashCap: STASH_CAP.def,
  // a fanned cache opens (its windows apart) when the pointer comes near (v2)
  stashSpreadHover: true,
  // a launch's retile: the windows already there slide to their new tiles,
  // in place before the card lands (Q-09 A); 0 is a jump
  retileMs: 140,
  // between the Deck's groups (hand, modules, cache): a named space, or a
  // groove in the matter (Q-10 C); never a drawn line
  deckGroups: 'space',
  // 8v, the v2's: the cards' form and face, their size, the wave's
  // magnification; a row by default, the fan a setting (Q-20, the hand only)
  cardForm: 'playing', cardFace: 'ivory', cardSize: 48, magnify: 1.5,
  composition: 'row', fanArc: 0.6, fanRot: 9, fanLift: 12,
  // the AppStack (8n, v2's): a launch closes it; « armée » is the only mark
  // unless « ouverte » is asked for (Q-13); hidden apps are not listed (N11);
  // a field with text in it keeps the keyboard from the cursor (fieldHold)
  asCloseOnLaunch: true, asShowOpen: false, hiddenApps: [], fieldHold: true,
  // a press on the hand keeps the AppStack open, so a card can be carried
  // into it to disarm it (v2's gesture; Q-14: a setting, on by default)
  asKeepOnHand: true,
  // 8w, the v2's: a card grabbed closes the other surfaces (Q-02); off, its
  // output's surfaces stay open while it is carried, its sheets aside
  closeOnGrab: true,
  // 8x, the shell's (DICTATION-UX-02): the bubble's form, the companion's
  // distance from the pointer; the lab's own: a simulated publisher is there
  dictBubble: 'companion', dictGap: 20, dictPublisher: true,
  // 8z, the v2's: the second screen, none (Q-05 A) or a monitor's form, and
  // its side of the main one; a preset keeps them (the outputs, Q-17)
  screen2: SCREEN0.screen2, screen2Side: SCREEN0.screen2Side,
  // 9a, the v2's: the lab's Super (Alt, Ctrl+Alt, or the header's button
  // only) and its three drawings over every output (geometry guides, the
  // margin's heat, the focus graph); the lab's own, kept by a preset
  labMod: 'ALT', guides: false, heat: false, graph: false,
  // 8s: the lab's reduced motion, the system's or always (v2's toggle)
  reducedMotion: 'system',
  lang: SAVED_LANG,
};
const PREF0 = { ...JSON.parse(JSON.stringify(prefs)), screen2: 'off', screen2Side: 'right' };
// ---- the lab's Super (9a, the v2's): the setting's keys, the Meta key, or
// the latch, which the header's button holds for one chord or one press ----
const MOD_KEYS = ['Alt', 'Control', 'Shift', 'Meta', 'AltGraph'];
const MOD_NOTE = {
  ALT: 'Un raccourci du labo commence par Alt (le Super du labo).',
  'CTRL+ALT': 'Un raccourci du labo commence par Ctrl+Alt (le Super du labo).',
  LATCH: 'Un raccourci du labo commence par le bouton Super (le Super du labo).',
};
let latch = false;
const isSuper = ev => superHeld(ev, prefs.labMod, latch);
const superBtn = document.getElementById('superBtn');
function setLatch(on) { latch = !!on; superBtn.setAttribute('aria-pressed', String(latch)); }
const superText = () => tr(prefs.labMod === 'LATCH' ? 'Super' : `Super = ${prefs.labMod === 'ALT' ? 'Alt' : 'Ctrl+Alt'}`);
function paintSuper() { superBtn.innerHTML = `${icon('command')}<span>${superText()}</span>`; superBtn.title = tr('Tient Super pour un raccourci ou un appui'); }
superBtn.addEventListener('click', () => setLatch(!latch));
let checksHTML = '';
Object.assign(prefs, cleanPrefs(SAVED_PREFS.prefs, PREF0));
function savePrefs() {
  for (const [id, o] of Object.entries(store.scene.outputs)) railsKept[id] = o.rail;
  try { localStorage.setItem(PREFS_KEY, JSON.stringify({ prefs: Object.fromEntries(Object.entries(prefs).filter(([k]) => k !== 'lang')), rails: railsKept })); } catch (e) {}
  markPreset();
}
// the system's reduced motion, or the lab's « toujours » (8s H7)
const motionReduced = () => prefs.reducedMotion === 'always' || reduced.matches;
// ---- the shortcuts: one table (controls.js) drives the lab's keys,
// Réglages › Contrôles and the signed block in hyprland.conf, after the wm's
// options and rules; remembered, and a stored set that does not check is dropped
const CTL_KEY = 'decklabv3.controls';
const borderOf = () => ({ a: prefs.borderA, b: prefs.borderB, angle: prefs.borderAngle, inactive: prefs.borderInactive });
const wmConfig = () => configLines(wm.cfg, wm.rules, { resizeOnBorder: prefs.resizeOnBorder, border: borderOf() });
const ctl = { reg: defaultRegistry(), conf: '', rec: null, receipts: [] };
try {
  const raw = JSON.parse(localStorage.getItem(CTL_KEY) || 'null');
  if (raw && raw.reg && !registryErrors(raw.reg).length && typeof raw.conf === 'string' && readBlock(raw.conf).found) { ctl.reg = raw.reg; ctl.conf = raw.conf; }
  else if (raw) localStorage.removeItem(CTL_KEY);
} catch (e) { localStorage.removeItem(CTL_KEY); }
if (!ctl.conf) ctl.conf = writeBlock(ctl.reg, USER_CONF, wmConfig());
function saveCtl() { try { localStorage.setItem(CTL_KEY, JSON.stringify({ reg: ctl.reg, conf: ctl.conf })); } catch (e) {} }
// the block follows the table and the wm, and is never written over a hand edit
// (9b) each write of the block leaves a receipt, read back from the file,
// with its reason; a change to the table that leaves its lines as they are
// (a macro's name) leaves one too when `table` says the table changed
const stamp = () => new Date().toTimeString().slice(0, 8);
function receipt(why) { ctl.receipts = addReceipt(ctl.receipts, receiptOf(ctl.reg, ctl.conf, why, stamp())); }
function syncCtl(why, table = false) {
  const r = syncBlock(ctl.reg, ctl.conf, wmConfig());
  if (r.written) { ctl.conf = r.conf; saveCtl(); }
  if (why && (r.written || table)) receipt(why);
}
syncCtl();
receipt('démarrage');
// a joker whose macro the stored table lacks leaves the hand (8o)
for (const e of Object.values(store.scene.entities)) if (e.kind === 'card' && e.macro && !ctl.reg.actions[e.macro] && store.scene.entities[e.id]) store.dispatch({ type: 'hand.disarm', id: e.id });
const emit = intents => apply(intents);
const notices = createNotices();
// the window being carried, if any: read by every view (the one it is in draws it)
let winDrag = null, winHold = null, winCard = null, winResize = null;
// the card's gesture, from the settings (v2's Comportement)
const dragOpts = () => ({ holdMs: prefs.holdMs, slop: prefs.slop, breakout: prefs.breakout });
const makeView = id => createView(store, wm, id, holder, { motion, overrides: () => prefs.motion, reduced: motionReduced, prefs, emit, windowDrag: () => winDrag, controls: () => ({ ...ctl, labMod: prefs.labMod, config: wmConfig(), lab: labActions(), hand: new Set(Object.values(store.scene.entities).filter(e => e.kind === 'card').map(e => e.app)) }), notices: () => notices, dictation: () => dictNow(), focusBy: () => focusBy, busy: gesture, moduleCarried: () => !!mdrag || (!!drag && store.scene.entities[drag.id]?.kind === 'deckmodule'), stackFreq: () => stackFreq,
  drawings: () => prefs.guides || prefs.heat || prefs.graph ? { guides: prefs.guides, heat: prefs.heat, graph: prefs.graph, focus: prefs.graph ? focusGraph(id) : null } : null });
// one view per output switched on; an output switched on or off adds or drops its view
const views = Object.keys(store.scene.outputs).map(makeView);
// a gesture is under way: a card held or carried, a window moved or resized
function gesture() { return !!(drag || mdrag || winDrag || winCard || winHold || winResize); }
// a setting that changes a reservation is a topology transaction on the bars
const SHAPE_PREFS = { shapeFillet: 'fillet', shapeRound: 'round', shapeMargin: 'margin', shapeHole: 'holeRadius' };
const applyShape = () => { for (const [k, s] of Object.entries(SHAPE_PREFS)) SHAPE[s] = prefs[k]; };
function applyPrefs() {
  applyShape();
  paintMatter();
  syncFrames();
  for (const v of views) {
    const id = `bar.${v.id}`, reserves = prefs.barReveal === 'always' || prefs.barRevealReserves;
    if (store.scene.entities[id] && store.scene.entities[id].reserves !== reserves) store.dispatch({ type: 'entity.set', id, patch: { reserves } });
  }
  // an open envelope shows what a setting changed (« Ne pas déranger »)
  for (const e of Object.values(store.scene.entities)) if (e.kind === 'envelope') viewOf(e.output)?.renderEnvelope(e);
  // an open AppStack shows what a setting changed (a mark, a hidden app)
  for (const v of views) v.renderStacks();
  afterTopology();
  repaintPanels();
}
// the Bar's thickness and the Deck's edge and reservation, per output: a
// topology transaction, only when something changes
const OPP = { left: 'right', right: 'left', top: 'bottom', bottom: 'top' };
const deckEdgeFor = rail => { const e = prefs.deckEdge === 'auto' ? 'bottom' : prefs.deckEdge; return e === rail ? OPP[rail] : e; };
// the band a Deck reserves: its cards across the side and its pads (a card
// stands upright on a left or right edge: its width is then across)
const deckDepth = edge => 2 * prefs.deckPad + cardDims(prefs.cardForm, prefs.cardSize)[edge === 'left' || edge === 'right' ? 0 : 1];
function syncFrames() {
  const txs = [];
  for (const [id, o] of Object.entries(store.scene.outputs)) {
    if (o.metrics.thickness !== prefs.barThick || (o.metrics.border ?? BORDER_THICKNESS) !== prefs.frame) txs.push({ type: 'output.set', id, patch: { metrics: { ...o.metrics, thickness: prefs.barThick, border: prefs.frame } } });
    const d = store.scene.entities[`deck.${id}`];
    if (!d) continue;
    const edge = deckEdgeFor(o.rail), reserves = prefs.reserveDeck ? { edge, thickness: deckDepth(edge) } : false;
    if (d.edge !== edge || JSON.stringify(d.reserves || false) !== JSON.stringify(reserves)) txs.push({ type: 'entity.set', id: d.id, patch: { edge, reserves } });
  }
  if (txs.length) apply(txs);
}
const MATTER_PREFS = ['matOpacity', 'matBlur', 'edgeLight', 'borderAngle'];
// the material's look (Apparence), on every output at once
function paintMatter() {
  const r = document.documentElement.style;
  // ivory is the v2's light tint as a full theme (Q-34): every token switches, at once
  const theme = prefs.matTint === 'ivory' ? 'ivory' : 'dark', root = document.documentElement;
  if (root.dataset.theme !== theme) { applyTokens(root, theme); root.dataset.theme = theme; }
  root.dataset.shellRing = prefs.shellRing ? 'on' : 'off';
  r.setProperty('--mat-tint', prefs.matTint === 'slate' ? 'var(--surface-slate)' : 'var(--surface)');
  r.setProperty('--mat-mix', Math.round(prefs.matOpacity * 100) + '%');
  r.setProperty('--mat-blur', prefs.matBlur + 'px');
  r.setProperty('--edge-mix', (prefs.edgeLight * 22).toFixed(1) + '%');
  r.setProperty('--border-a', prefs.borderA); r.setProperty('--border-b', prefs.borderB);
  r.setProperty('--border-angle', prefs.borderAngle + 'deg'); r.setProperty('--border-in', prefs.borderInactive);
}
// a page shows the live values: after a change it is drawn again, and the
// keyboard stays on the control it was on
function repaintPanels() {
  for (const e of Object.values(store.scene.entities)) {
    if (e.kind !== 'panel') continue;
    const had = document.activeElement?.dataset?.entity;
    viewOf(e.output)?.renderPage(e);
    if (had && document.querySelector(`#holder [data-entity="${CSS.escape(had)}"]`)) focusEntity(had);
  }
}
function setPref(k, val) {
  prefs[k] = val; applyPrefs();
  if (k === 'resizeOnBorder' || k.startsWith('border')) syncCtl('options de fenêtres');
  if (k === 'stashForm' || k === 'stashCap') syncStash();
  if (k === 'dictPublisher' && !val) dictSet('idle');
  if (k === 'labMod') { setLatch(false); paintSuper(); }
  if (k === 'dnd' || k === 'toasts' || k === 'notifRules' || k === 'critThroughDnd') toastsFollow();
  if (k === 'lockStyle' && locked) paintLock();
  savePrefs();
}
// a toast that may no longer show leaves (a critical may stay through « Ne pas déranger »)
function toastsFollow() {
  for (const t of Object.values(store.scene.entities)) if (t.kind === 'toast') { const n = noticeById(notices, t.notice); if (!n || !toastable(prefs, n)) dropToast(t.output); }
  syncNotifs();
}
// the language is semantics: every surface is re-rendered and re-measured
function applyLang(value) {
  const l = value === 'en' ? 'en' : 'fr';
  setLang(l); prefs.lang = l;
  document.documentElement.lang = l;
  try { localStorage.setItem('decklabv3.lang', l); } catch (e) {}
  store.dispatch({ type: 'lang.set', lang: l });
  for (const e of Object.values(store.scene.entities)) {
    if ((e.kind === 'sheet' || e.kind === 'envelope' || e.kind === 'panel' || e.kind === 'appstack' || e.kind === 'toast') && e.size)
      store.dispatch({ type: 'entity.set', id: e.id, patch: { size: null } });
  }
  for (const v of views) v.langAt = null;
  noticeEl.textContent = '';
  afterTopology();
  readout();
  renderSide();
  paintSuper();
}
const viewOf = out => views.find(v => v.id === out);

// ---- an output switched on or off (Q-05 A), as a monitor plugged or not ----
// On: the output, its Bar, its Deck and its hand (main's common hand, in its
// order) come in one go, and get their view. Off: what is open on it closes,
// the output and its entities go (one transaction), its view goes; its
// workspace's windows stay in the wm, reachable from the other output.
function setOutput(id, on) {
  if (id === 'main' || !!store.scene.outputs[id] === !!on || gesture()) return false;
  // the pref is the one truth of the second screen (8z): on is its form, or
  // the portrait when it said none; off is none
  prefs.screen2 = on ? (prefs.screen2 === 'off' ? 'portrait' : prefs.screen2) : 'off';
  if (on) {
    if (!addOutput(store, id, screenSpec(prefs.screen2, prefs.screen2Side))) return false;
    keepRail(id);
    placeModules(id);
    const v = makeView(id); views.push(v); wireView(v);
    if (locked) paintLock();   // a lock is already on: the new output gets its surface too
  } else {
    dropToast(id);
    // the view goes first: no frame may draw an output that is gone
    const i = views.findIndex(v => v.id === id), lost = views[i]?.root.contains(document.activeElement);
    views[i].root.remove(); views.splice(i, 1); delete kb[id];
    apply([{ type: 'output.remove', id }]);
    if (kbOut === id) kbOut = 'main';
    if (lost) focusEntity(moduleEntity(store.scene, 'main', 'session')?.id);
  }
  try { localStorage.removeItem('decklabv3.outputs'); } catch (e) {}
  savePrefs();
  fit(); afterTopology(); syncNotifs(); repaintPanels(); readout();
  // an output switched on has its clock measured now, not at the next tick
  if (on) clock();
  return true;
}
// the second screen's form or side changed (8z, Q-23): none switches it off;
// a form switches it on, or resizes it in place (one output.set): its Bar,
// its Deck, its hand and its windows stay and reflow, as a mode change does
function setScreen2(form, side) {
  if (gesture()) return false;
  const on = form !== 'off', o = store.scene.outputs.side;
  prefs.screen2Side = side;
  if (!on) return o ? setOutput('side', false) : (prefs.screen2 = 'off', savePrefs(), repaintPanels(), true);
  prefs.screen2 = form;
  if (!o) return setOutput('side', true);
  const spec = screenSpec(form, side);
  if (JSON.stringify(spec.rect) !== JSON.stringify(o.rect) || spec.desc !== o.desc) apply([{ type: 'output.set', id: 'side', patch: spec }]);
  savePrefs();
  fit(); afterTopology(); repaintPanels(); readout();
  return true;
}

// place the outputs as they are arranged, scaled to the stage
function fit() {
  const outs = Object.values(store.scene.outputs);
  const x0 = Math.min(...outs.map(o => o.rect.x)), y0 = Math.min(...outs.map(o => o.rect.y));
  const x1 = Math.max(...outs.map(o => o.rect.x + o.rect.w)), y1 = Math.max(...outs.map(o => o.rect.y + o.rect.h));
  const st = document.getElementById('stage').getBoundingClientRect();
  const k = Math.min((st.width - 32) / (x1 - x0), (st.height - 32) / (y1 - y0));
  holder.style.width = (x1 - x0) * k + 'px'; holder.style.height = (y1 - y0) * k + 'px';
  for (const v of views) {
    const o = store.scene.outputs[v.id];
    Object.assign(v.root.style, { left: (o.rect.x - x0) * k + 'px', top: (o.rect.y - y0) * k + 'px', transform: `scale(${k})` });
  }
}
addEventListener('resize', fit);

// the clock: its text is a paint; its measured size is topology, and only
// when it changes (a narrower or wider time), never on every tick
function clock() {
  const now = new Date(), text = now.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  for (const v of views) {
    const id = `mod.${v.id}.clock`, e = store.scene.entities[id];
    if (!e) continue;
    if (e.title !== text) store.dispatch({ type: 'entity.set', id, patch: { title: text } });
    const n = v.root.querySelector(`[data-entity="${id}"]`);
    if (!n) continue;
    n.textContent = text;
    const size = { w: Math.ceil(n.scrollWidth), h: Math.ceil(n.scrollHeight) };
    if (!e.size || e.size.w !== size.w || e.size.h !== size.h) store.dispatch({ type: 'entity.set', id, patch: { size } });
  }
}

// ---- the keyboard: one model (a11y.js), applied here ----
// The output the keyboard works on: the last one the pointer entered.
let kbOut = 'main';
const kb = {};  // output → keyboard state
const wireView = v => { kb[v.id] = { region: null, index: 0 }; v.root.addEventListener('pointerenter', () => { if (!surfaceFocus()) kbOut = v.id; }); };
views.forEach(wireView);
// the output of the open surface that has the focus, if one has it: while it
// does, the keyboard stays on that output, the pointer may wander (C4)
function surfaceFocus() {
  const n = document.activeElement?.closest?.('#holder .sheet, #holder .envelope, #holder .panel, #holder .appstack');
  const e = n && store.scene.entities[n.dataset.entity];
  return e ? e.output : null;
}
function focusEntity(id) {
  for (const n of document.querySelectorAll('#holder [data-entity]')) if (n.tabIndex === 0 && n.dataset.entity !== id) n.tabIndex = -1;
  const n = id && document.querySelector(`#holder [data-entity="${CSS.escape(id)}"]`);
  if (n) { n.closest('[inert]')?.removeAttribute('inert'); n.tabIndex = 0; n.focus(); }
}
function apply(intents) { for (const i of intents) store.dispatch(i); afterTopology(); }
// the lock (LOCK-01): one surface per output, the same identity everywhere
// (the daemon cannot know which output holds the keyboard); the style changes
// only what the surface paints, never the lock's authority
function paintLock() {
  const d = new Date(), loc = getLang() === 'en' ? 'en-GB' : 'fr-FR';
  const time = d.toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' });
  const date = d.toLocaleDateString(loc, { weekday: 'long', day: 'numeric', month: 'long' });
  for (const v of views) {
    const n = v.lock, isKb = v.id === kbOut;
    n.hidden = !locked;
    n.className = `lock lock--${prefs.lockStyle}`;
    if (!locked) { n.innerHTML = ''; n.removeAttribute('aria-label'); n.removeAttribute('aria-hidden'); continue; }
    n.setAttribute('aria-label', tr('Session verrouillée'));
    // the duplicate surfaces are the same picture, not a second dialog
    n.setAttribute('aria-hidden', isKb ? 'false' : 'true');
    n.innerHTML = `<div class="lk"><div class="big">${time}</div><div>${date}</div>${isKb ? `<button type="button" id="unlock">${tr('Déverrouiller')}</button>` : ''}</div>`;
    n.querySelector('#unlock')?.addEventListener('click', () => setLocked(false));
  }
}
function setLocked(on) {
  locked = on;
  // the desk under the lock is inert; the lock itself lives in the output, so it stays live
  for (const v of views) { v.locked = on; for (const n of v.root.children) if (!n.classList.contains('lock')) n.inert = on; }
  paintLock();
  if (!on) { focusEntity(moduleEntity(store.scene, kbOut, 'session')?.id); return; }
  views.find(v => v.id === kbOut)?.lock.querySelector('#unlock')?.focus();
}
// ---- notifications: one list (notify.js), the centre in the Bar's envelope,
// a toast out of the rail of the output the keyboard is on ----
// A notice's text is the French text: it is translated where it is drawn, so
// a language change reaches the notices already kept.
const frName = app => APPS.find(a => a[0] === app)?.[1] || app;
const toastTimers = {};
let liveTimer = 0;
function notify(n, { toast = true, out = kbOut } = {}) {
  // the application's rule first: off keeps nothing, silent keeps no toast
  const how = admit(prefs, { app: n.app ?? null, urgency: n.urgency || 'normal' });
  if (!how.keep) return null;
  const notice = addNotice(notices, n);
  syncNotifs();
  if (toast && how.toast) {
    showToast(out, notice);
    // one live region says it; the toast's face is not read twice
    // said once, then emptied (the region is no place to keep text)
    noticeEl.textContent = tr(notice.body ? `${notice.title} — ${notice.body}` : notice.title);
    clearTimeout(liveTimer);
    liveTimer = setTimeout(() => { noticeEl.textContent = ''; }, 3000);
  }
  return notice;
}
function showToast(out, notice) {
  const id = `toast.${out}`;
  if (store.scene.entities[id]) apply([{ type: 'entity.set', id, patch: { notice: notice.id, label: notice.title, size: null } }]);
  else apply([{ type: 'entity.add', entity: { id, kind: 'toast', output: out, attachedTo: `bar.${out}`, notice: notice.id, label: notice.title, openedAt: store.revision } }]);
  armToast(out);
}
// a toast leaves after toastMs; the pointer over it holds it
function armToast(out, ms = prefs.toastMs) {
  clearTimeout(toastTimers[out]);
  toastTimers[out] = setTimeout(() => dropToast(out), ms);
}
function dropToast(out) {
  clearTimeout(toastTimers[out]);
  if (store.scene.entities[`toast.${out}`]) apply([{ type: 'entity.remove', id: `toast.${out}` }]);
}
const dropToasts = () => Object.keys(store.scene.outputs).forEach(dropToast);
// the list changed: the modules' count (a paint), the centre drawn and measured again
function syncNotifs() {
  for (const m of Object.values(store.scene.entities)) {
    if ((m.kind !== 'module' && m.kind !== 'deckmodule') || m.module !== 'notifs') continue;
    const st = { count: notices.list.length, dnd: !!prefs.dnd };
    if (m.state?.count !== st.count || m.state?.dnd !== st.dnd) store.dispatch({ type: 'entity.set', id: m.id, patch: { state: st } });
  }
  for (const e of Object.values(store.scene.entities)) {
    if (e.kind !== 'envelope' || e.tab !== 'notifs') continue;
    viewOf(e.output)?.renderEnvelope(e);
    apply([{ type: 'entity.set', id: e.id, patch: { size: null } }]);
  }
  // a toast whose notice left the list leaves with it
  for (const t of Object.values(store.scene.entities)) if (t.kind === 'toast' && !notices.list.some(x => x.id === t.notice)) dropToast(t.output);
}
document.getElementById('holder').addEventListener('pointerover', ev => { const t = ev.target.closest('.toast'); if (t) clearTimeout(toastTimers[store.scene.entities[t.dataset.entity]?.output]); });
document.getElementById('holder').addEventListener('pointerout', ev => {
  const t = ev.target.closest('.toast');
  if (t && !t.contains(ev.relatedTarget)) { const e = store.scene.entities[t.dataset.entity]; if (e) armToast(e.output, 1500); }
});
function sessionAct(k) {
  const env = Object.values(store.scene.entities).find(e => e.kind === 'envelope' && e.output === kbOut);
  if (env) apply([{ type: 'entity.remove', id: env.id }]);
  if (k === 'lock') { setLocked(true); return; }
  const label = { sleep: 'Veille', logout: 'Fermer la session', reboot: 'Redémarrer', off: 'Éteindre' }[k] || k;
  notify({ icon: 'power', title: label, body: 'Simulé dans le labo' });
}

let shellFocus = null;
const KEYS = new Set(['Tab', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'Escape']);
document.addEventListener('keydown', ev => {
  // the lock screen: Enter or Escape unlocks, nothing else reaches the shell
  if (locked) { if (ev.key === 'Enter' || ev.key === 'Escape') { ev.preventDefault(); setLocked(false); } return; }
  // a shortcut being recorded takes the next chord (Escape gives up)
  if (ctl.rec) { recordKey(ev); return; }
  // a carried card or window returns home before Escape means anything else
  if (ev.key === 'Escape' && winHold) { ev.preventDefault(); cancelWindowHold(); return; }
  if (ev.key === 'Escape' && winCard) { ev.preventDefault(); const d = winCard; winCard = null; returnWindowCard(d); return; }
  if (ev.key === 'Escape' && winDrag) { ev.preventDefault(); cancelWindowDrag(); return; }
  if (ev.key === 'Escape' && drag) { ev.preventDefault(); finishDrag(null, true); return; }
  if (ev.key === 'Escape' && mdrag) { ev.preventDefault(); finishModuleDrag(null, true); return; }
  // the shell's Super+Space: the AppStack of the output the keyboard is on
  if (ev.ctrlKey && ev.code === 'Space' && !ev.repeat) {
    ev.preventDefault();
    const id = toggleAppStack(kbOut);
    if (id) focusField(id);
    return;
  }
  // the keyboard's context menu (Shift+F10 or the ContextMenu key), as a right click
  if (ev.key === 'ContextMenu' || (ev.shiftKey && ev.key === 'F10')) {
    const id = document.activeElement?.dataset?.entity, e = store.scene.entities[id];
    if (e && (e.kind === 'card' || e.kind === 'stash')) {
      ev.preventDefault();
      openSheet(e.id);
      const first = viewOf(e.output).items()[`sheet.${e.id}`]?.[0];
      if (first) focusEntity(first);
      return;
    }
  }
  // groups (Hyprland's togglegroup, moveoutofgroup, changegroupactive), on
  // the focused window; Alt is the lab's Super
  if (ev.key === 'Escape' && winResize) { ev.preventDefault(); cancelWindowResize(); return; }
  // the table's shortcuts (Alt is the lab's Super): a chord the table binds
  // runs its action when this lab has it; a held key repeats only a resize
  // (9a: the lab's Super is a setting; the latch holds it for one chord)
  const ch = isSuper(ev) && !MOD_KEYS.includes(ev.key) ? chordOfEvent(ev, prefs.labMod, latch) : null, bound = ch && bindFor(ctl.reg, ch.mods, ch.key);
  if (ch && latch) setLatch(false);
  if (bound && labActions().has(bound.action) && (!ev.repeat || bound.action.startsWith('wm.resize.'))) {
    ev.preventDefault();
    runAction(bound.action);
    return;
  }
  // F6 goes from the shell to the lab's sidebar and back (8s H9); in the
  // sidebar the page's own keys hold, Escape gives the shell back
  const inSide = document.activeElement?.closest?.('#side');
  if (ev.key === 'F6' || (inSide && ev.key === 'Escape')) {
    ev.preventDefault();
    if (inSide) focusEntity(shellFocus && document.querySelector(`#holder [data-entity="${CSS.escape(shellFocus)}"]`) ? shellFocus : moduleEntity(store.scene, kbOut, 'session')?.id);
    else { shellFocus = document.activeElement?.dataset?.entity || null; document.querySelector('#side summary')?.focus(); }
    return;
  }
  if (inSide) return;
  if (stackKey(ev)) return;
  if (!KEYS.has(ev.key)) return;
  const ae = document.activeElement;
  // a range keeps its own keys along its axis; a radio group moves its
  // selection with them (the ARIA radio pattern)
  if (ae?.type === 'range' && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(ev.key)) return;
  // a text field (a macro's or a command's) keeps its caret keys
  if ((ae?.type === 'text' || ae?.type === 'search') && ae.closest('.panel') && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(ev.key)) return;
  // a list keeps its own up and down (the app of a new rule)
  if (ae?.tagName === 'SELECT' && (ev.key === 'ArrowUp' || ev.key === 'ArrowDown')) return;
  if (ae?.getAttribute('role') === 'radio' && (ev.key === 'ArrowLeft' || ev.key === 'ArrowRight')) {
    ev.preventDefault();
    const radios = [...ae.parentElement.querySelectorAll('[role=radio]')], i = radios.indexOf(ae);
    const next = radios[(i + (ev.key === 'ArrowRight' ? 1 : -1) + radios.length) % radios.length];
    if (next.getAttribute('aria-disabled') !== 'true') { panelAct(next); focusEntity(next.dataset.entity); }
    return;
  }
  const sf = surfaceFocus();
  if (sf) kbOut = sf;
  const v = views.find(x => x.id === kbOut);
  // the keyboard state follows the element that really has the focus (a click
  // may have moved it): its region and index come from the same model
  const cur = document.activeElement?.dataset?.entity;
  if (cur) {
    const reg = regions(store.scene, v.id, { items: v.items(), axes: axesOf(v.id) }).find(r => r.items.includes(cur));
    if (reg) kb[v.id] = { ...kb[v.id], region: reg.region, index: reg.items.indexOf(cur) };
  }
  const k = ev.key === 'Tab' && ev.shiftKey ? 'Shift+Tab' : ev.key;
  // an arrow inwards from the Bar or the Deck goes back to the window (Q-35)
  if (shellBack(v.id, k)) { ev.preventDefault(); return; }
  const r = a11yKey(store.scene, v.id, kb[v.id], k, { items: v.items(), axes: axesOf(v.id) });
  ev.preventDefault();
  kb[v.id] = r.state;
  apply(r.intents);
  focusEntity(r.focus);
  focusBy = 'kb'; pin = lastPointer ? { ...lastPointer } : null;
});

// « Les flèches atteignent la Bar et le Deck » (Q-35, the v2's shellInGraph):
// Super and an arrow, from a window with no neighbour that way, enter the Bar
// or the Deck on that side, at the place the keyboard last had there; an arrow
// inwards (away from their edge) gives the keys back to the window
const SIDE_OF = { l: 'left', r: 'right', u: 'top', d: 'bottom' }, INWARD = { left: 'ArrowRight', right: 'ArrowLeft', top: 'ArrowDown', bottom: 'ArrowUp' };
const shellSide = (out, region) => region === 'bar' ? store.scene.outputs[out]?.rail : region === 'deck' ? store.scene.entities[`deck.${out}`]?.edge : null;
function shellToward(out, d) {
  if (!prefs.shellInGraph) return false;
  const region = ['bar', 'deck'].find(r => shellSide(out, r) === SIDE_OF[d]);
  const v = viewOf(out), reg = region && regions(store.scene, out, { items: v.items(), axes: axesOf(out) }).find(r => r.region === region);
  if (!reg) return false;
  const i = Math.min(kb[out]?.memory?.[region] ?? 0, reg.items.length - 1);
  kb[out] = { ...kb[out], region, index: i }; kbOut = out;
  focusEntity(reg.items[i]); focusBy = 'kb'; pin = lastPointer ? { ...lastPointer } : null;
  // a chord with a modifier does not make the browser's focus visible: the
  // lab marks it (until the focus leaves)
  document.activeElement?.classList.add('kfocus');
  return true;
}
document.getElementById('holder').addEventListener('focusout', ev => ev.target.classList?.remove('kfocus'));
function shellBack(out, k) {
  const region = kb[out]?.region;
  if (!prefs.shellInGraph || (region !== 'bar' && region !== 'deck') || INWARD[shellSide(out, region)] !== k || !wm.focus) return false;
  document.activeElement?.blur?.();
  kb[out] = { ...kb[out], region: null };
  focusWindow(wm, wm.focus);
  return true;
}
// the focus graph (9a, the v2's): every place of this output the keyboard
// model knows, the one that has the focus, and where each arrow leads from
// it, asked of the same a11yKey the keys use (nothing is moved)
function focusGraph(out) {
  const v = viewOf(out);
  if (!v) return null;
  const opts = { items: v.items(), axes: axesOf(out) }, regs = regions(store.scene, out, opts);
  const cur = document.activeElement?.dataset?.entity, reg = cur && regs.find(r => r.items.includes(cur));
  const nodes = regs.flatMap(r => r.items);
  if (!reg) return { nodes, from: null, to: {} };
  const st = { ...kb[out], region: reg.region, index: reg.items.indexOf(cur) }, to = {};
  for (const k of Object.keys(ARROWS)) { const r = a11yKey(store.scene, out, st, k, opts); if (r.focus && r.focus !== cur) to[k] = r.focus; }
  return { nodes, from: cur, to };
}
// the envelope's arrows go every way (tabs in a row, panel items in a column)
const axesOf = out => Object.fromEntries(Object.values(store.scene.entities).filter(e => e.output === out && e.kind === 'envelope').map(e => [e.id, 'both']));

// clicks: a card opens its sheet (one per output), a menu item acts and closes it
function openSheet(cardId) {
  const card = store.scene.entities[cardId];
  const open = surfaceStack(store.scene, card.output).filter(e => e.kind === 'sheet');
  const same = open.some(e => e.attachedTo === cardId);
  apply(open.map(e => ({ type: 'entity.remove', id: e.id })));
  if (!same) apply([{ type: 'entity.add', entity: { id: `sheet.${cardId}`, kind: 'sheet', output: card.output, attachedTo: cardId, openedAt: store.revision, label: 'Actions' } }]);
}
let suppressUntil = 0, clickShift = false;
document.getElementById('holder').addEventListener('click', ev => {
  // a press that lifted the card was not a click
  if (performance.now() < suppressUntil) return;
  const n = ev.target.closest('[data-entity]');
  if (!n) return;
  // opened from the keyboard (a click with no pointer), a surface takes the
  // focus on its first item (the menu-button pattern); from the mouse it does not
  const before = new Set(Object.keys(store.scene.entities));
  clickShift = ev.shiftKey;
  onClick(n);
  clickShift = false;
  if (ev.detail === 0) {
    const opened = Object.values(store.scene.entities).find(e => !before.has(e.id) && (e.kind === 'sheet' || e.kind === 'envelope' || e.kind === 'panel' || e.kind === 'appstack'));
    if (opened) {
      const v = viewOf(opened.output), first = v.items()[opened.id]?.[0];
      if (first) { kb[v.id] = { ...kb[v.id], region: 'surface', index: 0 }; focusEntity(first); }
    }
  }
});
// a module, in the Deck or the Bar (8j): the Réglages open their panel, the
// AppStack toggles, the microphone toggles the dictation (8x); a module with a
// panel opens the envelope on it. `from` is what the focus returns to (the
// menu token, for a module it lists).
function deckModuleClick(e, from = e.id) {
  if (e.module === 'dictation') { dictToggle(); return; }
  if (e.module === 'settings') { openSettings(from); return; }
  if (e.module === 'appstack') { const id = toggleAppStack(e.output); if (id) focusField(id); return; }
  const env = store.scene.entities[`env.${e.output}`], v = viewOf(e.output);
  if (!env) { const add = v.openEnvelope(e.module, from); apply([{ ...add, entity: { ...add.entity, held: true } }]); }
  else if (env.tab !== e.module) apply([{ type: 'entity.set', id: env.id, patch: { tab: e.module, size: null, held: true, returnTo: from } }]);
  else apply([{ type: 'entity.remove', id: env.id }]);
}
// The modules' form (Q-33): in the menu form (or « selon la place » once the
// hand and the cache crowd the Deck) one token stands for the Deck's modules,
// which leave the row (`inMenu`) and the keyboard's path; the others bring
// them back. Played between gestures, never during one.
// The tray (the v2's): a Bar icon for each tray app while it has a window,
// before the status module; its menu goes with it
function syncTray() {
  for (const v of views) {
    const bar = store.scene.entities[`bar.${v.id}`];
    if (!bar) continue;
    const st = moduleEntity(store.scene, v.id, 'status'), base = (st?.order ?? 3) - 0.5, intents = [];
    TRAY_APPS.forEach((app, i) => {
      const id = `tray.${v.id}.${app}`, has = store.scene.entities[id], run = Object.values(wm.windows).some(w => w.app === app);
      if (run && !has) intents.push({ type: 'entity.add', entity: { id, kind: 'trayitem', output: v.id, within: bar.id, app, order: base + i * 0.1, label: frName(app) } });
      if (run && has && has.order !== base + i * 0.1) intents.push({ type: 'entity.set', id, patch: { order: base + i * 0.1 } });
      if (!run && has) {
        const env = store.scene.entities[`env.${v.id}`];
        if (env?.tab === `tray:${app}`) intents.push({ type: 'entity.remove', id: env.id });
        intents.push({ type: 'entity.remove', id });
      }
    });
    if (intents.length) apply(intents);
  }
}
// The volume's OSD (the v2's): the wheel over the status module changes the
// volume; the level shows at the module for OSD_MS, unless a panel is open
// there (the quick settings then repaint)
const OSD_MS = 1300;
let osdUntil = 0;
function wheelVolume(out, d) {
  const sm = moduleEntity(store.scene, out, 'status');
  if (!sm) return;
  store.dispatch({ type: 'entity.set', id: sm.id, patch: { state: { ...sm.state, volume: Math.max(0, Math.min(100, (sm.state.volume ?? 0) + d)), muted: false } } });
  const env = store.scene.entities[`env.${out}`], v = viewOf(out);
  if (env && env.tab !== 'osd') { if (env.tab === 'status') v.renderEnvelope(env); return; }
  // direct manipulation (M4): the OSD is the module grown, not a panel
  if (prefs.barDirect) { v.moduleOsd('volume'); return; }
  osdUntil = performance.now() + OSD_MS;
  if (!env) apply([v.openEnvelope('osd', sm.id)]);
  else v.renderEnvelope(env);
}
document.getElementById('holder').addEventListener('wheel', ev => {
  const n = ev.target.closest('.bar .module[data-module="status"]'), e = n && store.scene.entities[n.dataset.entity];
  if (!e) return;
  ev.preventDefault();
  wheelVolume(e.output, ev.deltaY < 0 ? 5 : -5);
}, { passive: false });
function osdFrame(now) {
  for (const v of views) { const env = store.scene.entities[`env.${v.id}`]; if (env?.tab === 'osd' && now > osdUntil) apply([{ type: 'entity.remove', id: env.id }]); }
}
function syncModuleForms() {
  if (gesture()) return;
  for (const v of views) {
    const deck = store.scene.entities[`deck.${v.id}`];
    if (!deck) continue;
    const ents = Object.values(store.scene.entities).filter(e => e.within === deck.id);
    const mods = ents.filter(e => e.kind === 'deckmodule'), crowd = ents.filter(e => e.kind === 'card' || e.kind === 'stash').length;
    const T = v.topology(), O = deckOptions(prefs, T.side === 'left' || T.side === 'right');
    const menu = mods.length > 0 && moduleForm(prefs, crowd, T.F.len, O) === 'menu', id = `modmenu.${v.id}`, has = store.scene.entities[id];
    const intents = [];
    if (menu && !has) intents.push({ type: 'entity.add', entity: { id, kind: 'modmenu', output: v.id, within: deck.id, order: DECKMODULE_ORDER - 0.5, label: 'Modules' } });
    if (!menu && has) intents.push(...Object.values(store.scene.entities).filter(e => e.attachedTo === id).map(e => ({ type: 'entity.remove', id: e.id })), { type: 'entity.remove', id });
    for (const m of mods) if (!!m.inMenu !== menu) intents.push({ type: 'entity.set', id: m.id, patch: { inMenu: menu } });
    if (intents.length) apply(intents);
  }
}
function onClick(n) {
  // a notification's action, in the centre or on a toast (P3, P5)
  if (n.dataset.nact) { noticeAction(n); return; }
  const as = n.closest('.appstack');
  if (as) { appstackAct(as.dataset.entity, n); return; }
  const e = store.scene.entities[n.dataset.entity];
  // the Deck's module cards open their surface; an app card opens its app
  // a module, in the Deck or the Bar (8j): the Réglages open their panel, the
  // AppStack toggles; a module with a panel opens the envelope on it
  // the microphone toggles the dictation, in the Deck or the Bar (8x)
  if (e?.kind === 'module' && (e.module === 'dictation' || e.module === 'settings' || e.module === 'appstack')) { deckModuleClick(e); return; }
  if (e?.kind === 'deckmodule') { deckModuleClick(e); return; }
  // a running app's icon in the Bar opens its menu (the v2's tray), held
  if (e?.kind === 'trayitem') {
    const env = store.scene.entities[`env.${e.output}`], tab = `tray:${e.app}`;
    if (!env) { const add = viewOf(e.output).openEnvelope(tab, e.id); apply([{ ...add, entity: { ...add.entity, held: true } }]); }
    else if (env.tab !== tab) apply([{ type: 'entity.set', id: env.id, patch: { tab, size: null, held: true, returnTo: e.id } }]);
    else apply([{ type: 'entity.remove', id: env.id }]);
    return;
  }
  // the modules' menu token opens its sheet: one row per module (Q-33)
  if (e?.kind === 'modmenu') { openSheet(e.id); return; }
  // a card's click follows its mode; Shift launches (J1)
  if (e?.kind === 'card') { act(e.id, clickShift ? 'new' : 'open'); return; }
  // a toast opens the notification centre on its output
  if (e?.kind === 'toast') { openCentre(e.output); return; }
  if (e?.kind === 'stash') { openSheet(e.id); return; }
  // a Bar module opens the envelope on its tab (or switches it, or closes it)
  if (e?.kind === 'module') {
    const v = viewOf(e.output), env = store.scene.entities[`env.${e.output}`];
    // a click opens on purpose: the envelope is held (explicit), the pointer
    // leaving does not close it; a click outside or Escape does
    if (!env) { const add = v.openEnvelope(e.module); apply([{ ...add, entity: { ...add.entity, held: true } }]); }
    else if (env.tab !== e.module) apply([{ type: 'entity.set', id: env.id, patch: { tab: e.module, size: null, held: true, returnTo: e.id } }]);
    else apply([{ type: 'entity.remove', id: env.id }]);
    return;
  }
  const envId = n.closest('.envelope')?.dataset.entity;
  if (envId) { envelopeAct(envId, n); return; }
  if (n.closest('.panel')) { panelAct(n); return; }
  // a card's mode: the sheet stays open, the item says it (J1)
  if (n.getAttribute('role') === 'menuitemradio') {
    const back = store.scene.entities[store.scene.entities[n.closest('.sheet')?.dataset.entity]?.attachedTo];
    if (back?.kind === 'card') setCardMode(back.app, n.dataset.action.slice(5));
    return;
  }
  if (n.getAttribute('role') === 'menuitem') {
    const sheet = n.closest('.sheet')?.dataset.entity, back = store.scene.entities[sheet]?.attachedTo;
    const action = n.dataset.action;
    apply([{ type: 'entity.remove', id: sheet }]);
    const wasStash = store.scene.entities[back]?.kind === 'stash';
    act(back, action);
    // the focus goes back to the card, unless the action opened a panel on purpose (« Modifier la macro… »)
    if (back && store.scene.entities[back] && !document.activeElement?.closest?.('.panel')) focusEntity(back);
    // a pile that went with its last window: the focus stays in the cache (8q)
    else if (wasStash) { const pile = Object.values(store.scene.entities).find(e => e.kind === 'stash'); if (pile) focusEntity(pile.id); }
  }
}

// ---- the pointer gives the keyboard (the v2's « curseur d'abord ») ----
// The cursor focuses what it is over; a key that moves the focus pins it under
// the cursor until the pointer has moved retakePx (mouseRefocus on), or until
// it enters another element (off). A scope can keep it to windows.
let focusBy = 'ptr', pin = null, lastPointer = null;
function hoverNode(ev) {
  const win = ev.target.closest?.('.win');
  if (win) return { kind: 'window', id: win.dataset.win, out: win.closest('.out').dataset.out };
  const card = ev.target.closest?.('.deck .card[data-kind="card"], .deck .card[data-kind="deckmodule"], .deck .stash');
  if (card) { const e = store.scene.entities[card.dataset.entity]; if (e) return { kind: 'entity', id: e.id, out: e.output }; }
  const mod = ev.target.closest?.('.bar .module');
  if (mod) { const e = store.scene.entities[mod.dataset.entity]; if (e) return { kind: 'entity', id: e.id, out: e.output }; }
  const item = ev.target.closest?.('.sheet .mi, .envelope [data-entity], .panel [data-entity], .appstack [data-entity]');
  if (item && !item.disabled && item.getAttribute('aria-disabled') !== 'true') {
    const e = store.scene.entities[item.dataset.entity]; if (e) return { kind: 'entity', id: e.id, out: e.output };
  }
  return null;
}
function pointerFocus(ev) {
  lastPointer = { x: ev.clientX, y: ev.clientY };
  borderCursor(ev);
  // (Q-22: follow_mouse other than 1 gives the cursor no keyboard at all)
  if (drag || mdrag || winDrag || winCard || winHold || winResize || prefs.cursorScope === 'none' || wm.cfg.followMouse !== 1) return;
  const n = hoverNode(ev);
  if (!n || (prefs.cursorScope === 'windows' && n.kind !== 'window')) return;
  // a surface that has the focus keeps it from the other output (C4)
  const sf = surfaceFocus();
  if (sf && n.out && n.out !== sf) return;
  // a field with something typed in it keeps the keyboard until a click or
  // Escape (v2's fieldHold)
  const ae = document.activeElement;
  // (8w, W1: every text field of the lab, as in the v2: a search, a name, a command)
  if (prefs.fieldHold && ae?.matches?.('#holder input:not([type=range]):not([type=checkbox]):not([type=radio])') && ae.value) return;
  if (focusBy === 'kb' && pin) {
    if (Math.hypot(ev.clientX - pin.x, ev.clientY - pin.y) < prefs.retakePx) return;
    if (!prefs.mouseRefocus) {
      const same = n.kind === 'window' ? wm.focus === n.id : document.activeElement?.dataset?.entity === n.id;
      if (same) return;
    }
  }
  focusBy = 'ptr'; pin = null;
  if (n.kind === 'window') { if (wm.focus !== n.id) focusWindow(wm, n.id); }
  else if (document.activeElement?.dataset?.entity !== n.id) focusEntity(n.id);
  if (n.out) kbOut = n.out;
}
document.getElementById('holder').addEventListener('pointermove', pointerFocus);

// ---- the hand's gesture: a press, a hold, a reorder, a traversal ----
// The card stays the same entity when it crosses to another output: one
// transaction re-parents it into that output's Deck and takes its slot there
// (hand.place). No global is swapped; the target is resolved in the frame of
// the output under the pointer.
const dragLayer = document.createElement('div');
dragLayer.className = 'draglayer';
document.getElementById('stage').append(dragLayer);
let drag = null;

const outputAt = (x, y) => document.elementFromPoint(x, y)?.closest('.out')?.dataset.out || null;

// the Deck's band of a output, in its own frame; null when the pointer is not
// in the band (then the point is the desktop)
function deckTarget(outId, cx, cy) {
  const v = viewOf(outId), T = v?.topology();
  if (!T) return null;
  const r = v.root.getBoundingClientRect(), k = r.width / T.w;
  const [u, vv] = toSide(T.F, (cx - r.left) / k, (cy - r.top) / k);
  if (u < -20 || u > T.F.len + 20 || vv < -20 || vv > 130) return null;
  const geo = v.last?.geo || [];
  const hand = T.cards.filter(c => c.kind === 'card');
  const list = hand.map(c => ({ id: c.id, u: geo[T.cards.indexOf(c)]?.u ?? 0 }));
  // the cache: any of its piles (8q)
  const inStash = T.cards.some((c, k) => { const g = c.kind === 'stash' && geo[k]; return g && Math.abs(u - g.u) <= g.a && vv >= g.v - g.b && vv <= g.v + g.b; });
  const group = inStash ? 'stash' : 'hand';
  return { kind: 'deck', group, output: outId, index: slotAt(list, u, drag?.id) };
}
function targetAt(cx, cy) {
  const o = outputAt(cx, cy);
  if (!o) return null;
  // an open AppStack takes a hand card back (v2: it disarms)
  const as = `appstack.${o}`;
  if (store.scene.entities[as] && inStack(as, cx, cy)) return { kind: 'appstack', output: o, id: as };
  return deckTarget(o, cx, cy) || { kind: 'desktop', output: o, ws: store.scene.outputs[o].ws.active };
}

// ---- how a surface closes (Surfaces, the v2's policies over Q-02 A) ----
const POLICY_PREF = { appstack: 'polAppstack', panel: 'polPanel', sheet: 'polSheet' };
const policyOf = s => prefs[POLICY_PREF[s.kind]] || 'outside';
// the surfaces under the pointer (and their openers), as the light dismiss
// reads a press; « leave » closes once the pointer has been in it and left
// for LEAVE_MS, « idle » once it has been away for polIdleMs
const LEAVE_MS = 300;
let overIds = [];
const away = new Map();   // surface id → { t: since when the pointer is away, seen: it has been in }
document.addEventListener('pointermove', ev => {
  const ids = [];
  for (let n = ev.target.closest?.('[data-entity]'); n; n = n.parentElement?.closest('[data-entity]')) ids.push(n.dataset.entity);
  overIds = ids;
}, true);
function surfacePolicies(now) {
  if (gesture()) return;
  const gone = [];
  for (const o of Object.keys(store.scene.outputs)) for (const s of surfaceStack(store.scene, o)) {
    const pol = policyOf(s);
    if (pol !== 'leave' && pol !== 'idle') { away.delete(s.id); continue; }
    // (Q-03: a key holds it; the keyboard in it keeps it open)
    const kbIn = focusBy === 'kb' && document.querySelector(`#holder [data-entity="${CSS.escape(s.id)}"]`)?.contains(document.activeElement);
    const inside = kbIn || overIds.some(id => id === s.id || id.startsWith(s.id + '.') || openersOf(store.scene, s).includes(id));
    const a = away.get(s.id) || { t: now, seen: false };
    if (inside) { a.seen = true; a.t = now; }
    away.set(s.id, a);
    const wait = pol === 'leave' ? LEAVE_MS : prefs.polIdleMs;
    if ((pol === 'idle' || a.seen) && !inside && now - a.t >= wait) gone.push(s);
  }
  for (const id of away.keys()) if (!store.scene.entities[id]) away.delete(id);
  if (!gone.length) return;
  const hadFocus = gone.some(s => document.querySelector(`#holder [data-entity="${CSS.escape(s.id)}"]`)?.contains(document.activeElement));
  apply(gone.map(s => ({ type: 'entity.remove', id: s.id })));
  if (hadFocus) { const back = gone.map(s => s.returnTo).find(id => store.scene.entities[id]); if (back) focusEntity(back); }
}

// ---- light dismiss (Q-02 A): a press outside a surface closes it ----
// Every open surface the press is not in closes, on every output (the light
// dismiss of the HTML popover), and the press goes on doing its work: on the
// desktop it only closes, on a card or a window it closes and acts. A press on
// a surface's own opener (its card, the Bar's modules for the envelope, the
// AppStack card) leaves it to the click, which toggles or switches it.
function dismissFor(target) {
  const ids = [];
  for (let n = target.closest?.('[data-entity]'); n; n = n.parentElement?.closest('[data-entity]')) ids.push(n.dataset.entity);
  // Q-14: a press on a hand card leaves its output's AppStack open
  const hand = target.closest?.('.deck .card[data-kind="card"]'), on = hand && store.scene.entities[hand.dataset.entity]?.output;
  // 8w (W3): « Fermer les surfaces quand une carte est saisie » off: a press
  // on a Deck card leaves its output's surfaces open, its sheets aside
  const item = !prefs.closeOnGrab && target.closest?.('.deck .card, .deck .stash'), at = item && store.scene.entities[item.dataset.entity]?.output;
  return lightDismiss(store.scene, ids).filter(s => policyOf(s) === 'outside').filter(s => !(prefs.asKeepOnHand && s.kind === 'appstack' && s.output === on) && !(at && s.kind !== 'sheet' && s.output === at));
}
document.getElementById('holder').addEventListener('pointerdown', ev => {
  if (gesture()) return;
  const gone = dismissFor(ev.target);
  if (!gone.length) return;
  const hadFocus = gone.some(s => document.querySelector(`#holder [data-entity="${CSS.escape(s.id)}"]`)?.contains(document.activeElement));
  apply(gone.map(s => ({ type: 'entity.remove', id: s.id })));
  // the focus that was in a closed surface goes back where it came from,
  // unless the press gives it to something else
  if (hadFocus) { const back = gone.map(s => s.returnTo).find(id => store.scene.entities[id]); if (back) focusEntity(back); }
}, true);
document.getElementById('holder').addEventListener('pointerdown', ev => {
  focusBy = 'ptr'; pin = null;
  if (ev.button !== 0 || drag || mdrag || winDrag || winHold || winCard || winResize) return;
  // a window's border resizes it (before the hold and the drag: the band
  // reaches into the gap, where no window would catch the press)
  const sup = isSuper(ev);
  if (!sup && startWindowResize(ev)) return;
  // a group's tab shows its member (no hold, no drag starts on a tab)
  const tab = !sup && ev.target.closest('.gtab');
  if (tab) { focusWindow(wm, tab.dataset.gtab); ev.preventDefault(); return; }
  // under the lab's Super (Alt by default, 9a), a window moves, and crosses outputs
  if (sup) {
    const win = ev.target.closest('.win');
    if (win) { startWindowDrag(win.dataset.win, win.closest('.out').dataset.out, ev); return; }
  }
  // a window pressed and held still becomes a card in the hand
  const win = ev.target.closest('.win');
  if (win) { startWindowHold(win.dataset.win, win.closest('.out').dataset.out, ev); return; }
  // a module (the Bar's or the Deck's) moves straight away, without the ring
  const mn = ev.target.closest('.deck .card[data-kind=deckmodule], .bar .module');
  if (mn) { startModuleDrag(mn, ev); return; }
  // an AppStack tile: pressed, it launches; moved or held, it is carried
  // (the AppStack has no order of its own: a move grabs at once)
  const tile = ev.target.closest('.appstack .astile');
  if (tile) { startStackDrag(tile, ev); return; }
  const n = ev.target.closest('.deck .card');
  if (!n || n.dataset.kind !== 'card') return;
  const e = store.scene.entities[n.dataset.entity], v = e && viewOf(e.output), T = v?.topology();
  if (!T) return;
  const r = n.getBoundingClientRect();
  const index = T.cards.filter(c => c.kind === 'card').findIndex(c => c.id === e.id);
  drag = { id: e.id, home: e.output, node: n, r, off: [ev.clientX - r.left, ev.clientY - r.top], clone: null, target: null,
    g: press({ pile: 'deck', group: 'hand', index }, ev.clientX, ev.clientY, performance.now()) };
  drag.timer = setTimeout(() => {
    if (!drag || drag.g.phase !== 'pressed') return;
    drag.g = step(drag.g, { type: 'tick', t: performance.now() }, dragOpts());
    if (drag.g.phase === 'grabbed') lift();
  }, prefs.holdMs + 10);
});
function lift() {
  if (!drag || drag.clone) return;
  const n = drag.node, r = n.getBoundingClientRect(), cs = getComputedStyle(n);
  const c = document.createElement('div');
  c.className = 'held';
  // the held card keeps the Deck's form and face (8v)
  c.dataset.form = prefs.cardForm; c.dataset.face = prefs.cardFace;
  c.style.setProperty('--app', n.style.getPropertyValue('--app'));
  c.style.borderRadius = cs.borderRadius;
  c.style.width = r.width + 'px'; c.style.height = r.height + 'px';
  c.innerHTML = n.innerHTML;
  dragLayer.append(c);
  drag.clone = c;
  n.style.visibility = 'hidden';
  suppressUntil = performance.now() + 400;
  // the card's fiche would be left on the old output: it goes with the lift
  const sheets = Object.values(store.scene.entities).filter(x => x.kind === 'sheet' && x.attachedTo === drag.id);
  if (sheets.length) apply(sheets.map(x => ({ type: 'entity.remove', id: x.id })));
  const v = viewOf(drag.home);
  if (v) v.hover = null;
  moveClone(drag.g.x, drag.g.y);
}
// a carried card leans into its motion (the v2's tilt), by its speed across;
// none under reduced motion or at tilt 0
function moveClone(x, y) {
  if (!drag?.clone) return;
  const now = performance.now(), dt = Math.max(1, now - (drag.mt || now - 16)), vx = drag.mx == null ? 0 : (x - drag.mx) * 16 / dt;
  const want = motionReduced() ? 0 : Math.max(-16, Math.min(16, vx * prefs.tilt * 0.6));
  drag.rot = (drag.rot || 0) * 0.7 + want * 0.3; drag.mx = x; drag.mt = now;
  drag.clone.style.transform = `translate(${x - drag.off[0]}px, ${y - drag.off[1]}px)${Math.abs(drag.rot) > 0.05 ? ` rotate(${drag.rot.toFixed(2)}deg)` : ''}`;
}
addEventListener('pointermove', ev => {
  if (winResize) { moveWindowResize(ev); return; }
  if (winCard) { moveWindowCard(ev.clientX, ev.clientY); return; }
  if (winHold) {
    if (Math.hypot(ev.clientX - winHold.x0, ev.clientY - winHold.y0) > 6) cancelWindowHold();
    return;
  }
  if (winDrag) { moveWindowDrag(ev); return; }
  if (mdrag) { moveModuleDrag(ev); return; }
  if (!drag) return;
  const o = outputAt(ev.clientX, ev.clientY);
  // leaving the home Deck by enough turns a reorder into a grab (the same rule
  // as v2); another output is always a crossing
  let outside = 0;
  if (o !== drag.home) outside = 1e3;
  else {
    const v = viewOf(o), T = v?.topology();
    if (T) {
      const r = v.root.getBoundingClientRect(), k = r.width / T.w;
      outside = Math.max(0, toSide(T.F, (ev.clientX - r.left) / k, (ev.clientY - r.top) / k)[1]);
    }
  }
  drag.g = step(drag.g, { type: 'move', x: ev.clientX, y: ev.clientY, t: performance.now(), outside }, dragOpts());
  if (drag.g.phase === 'grabbed') lift();
  // a card carried out of the AppStack: it stays open while the card is
  // inside it, and closes when the card leaves (v2)
  if (prefs.closeOnGrab && drag.stack && drag.clone && store.scene.entities[drag.stack] && !inStack(drag.stack, ev.clientX, ev.clientY)) apply([{ type: 'entity.remove', id: drag.stack }]);
  if (drag.g.phase === 'grabbed' || drag.g.phase === 'reorder') {
    drag.target = targetAt(ev.clientX, ev.clientY);
    if (drag.g.phase === 'grabbed') {
      moveClone(ev.clientX, ev.clientY);
      if (drag.target?.output) kbOut = drag.target.output;
    }
  }
  if (drag.g.phase !== 'pressed') suppressUntil = performance.now() + 400;
});
addEventListener('pointerup', ev => {
  if (winResize) { winResize = null; saveLayout(); return; }
  if (winCard) { dropWindowCard(); return; }
  if (winHold) { cancelWindowHold(); return; }
  if (winDrag) { endWindowDrag(); return; }
  if (mdrag) { finishModuleDrag(ev, false); return; }
  if (drag) finishDrag(ev, false);
});
// the latch holds Super for one press (the v2's): released when it is up
addEventListener('pointerup', ev => { if (latch && !ev.target.closest?.('#superBtn')) setLatch(false); });
addEventListener('pointercancel', ev => {
  if (winResize) { cancelWindowResize(); return; }
  if (winCard) { const d = winCard; winCard = null; returnWindowCard(d); return; }
  if (winHold) { cancelWindowHold(); return; }
  if (winDrag) { cancelWindowDrag(); return; }
  if (mdrag) { finishModuleDrag(ev, true); return; }
  if (drag) finishDrag(ev, true);
});

function finishDrag(ev, cancelled) {
  const d = drag;
  if (!d) return;
  drag = null;
  clearTimeout(d.timer);
  const g = cancelled ? step(d.g, { type: 'cancel', t: performance.now() }, dragOpts())
    : step(d.g, { type: 'release', x: ev?.clientX ?? d.g.x, y: ev?.clientY ?? d.g.y, t: performance.now() }, dragOpts());
  const held = !!d.clone;
  const rect = d.clone?.getBoundingClientRect() || d.r;
  d.clone?.remove();
  if (d.node.isConnected) d.node.style.visibility = '';
  if (!held) return;                       // a click: the click handler acts
  if (g.result?.kind === 'cancel') return;
  const t = d.target;
  if (!t) return;
  if (d.app) { dropStackCard(d, t, rect, ev); return; }
  if (t.kind === 'deck' && t.group === 'hand') {
    let e = store.scene.entities[d.id];
    if (!e) return;
    // a common card is already on the other Deck: the drop takes its place
    // there, and the one order of the common hand follows on every output
    if (e.scope === 'common' && t.output !== e.output) {
      e = Object.values(store.scene.entities).find(x => x.kind === 'card' && x.output === t.output && x.scope === 'common' && x.app === e.app);
      if (!e) return;
    }
    if (t.output !== e.output || t.index !== (e.order ?? 0)) apply([{ type: 'hand.place', id: e.id, to: t.output, deck: `deck.${t.output}`, at: t.index }]);
  } else if (g.result?.kind === 'drop' && t.kind === 'appstack') {
    const e = store.scene.entities[d.id];
    if (e) { apply([{ type: 'hand.disarm', id: e.id }]); notify(cardNotice(e.app, e.label, e.scope === 'common' ? 'Désarmée partout' : 'Désarmée sur cet écran')); }
  } else if (g.result?.kind === 'drop' && t.kind === 'desktop') {
    launchAt(d, t, rect);
  }
}
// ---- a module moved (8j, Q-07 B): Bar <-> Deck, no ring ----
// Two kinds, one module: in the Bar it is a 'module', in the Deck a
// 'deckmodule'. A press that travels past the slop picks it up at once (the
// hold ring is the cards' and the windows'); the drop on the same container
// reorders it (module.place), on the other converts it (module.convert),
// anywhere else puts it back. A module stays on its output.
let mdrag = null;
function startModuleDrag(n, ev) {
  const e = store.scene.entities[n.dataset.entity];
  if (!e) return;
  const r = n.getBoundingClientRect();
  mdrag = { id: e.id, out: e.output, node: n, x0: ev.clientX, y0: ev.clientY, off: [ev.clientX - r.left, ev.clientY - r.top], clone: null, target: null };
}
function moduleTarget(d, cx, cy) {
  const v = viewOf(d.out), T = v?.topology();
  if (!T) return null;
  // the Bar by its own rectangle (revealed, it may stand out of the output's;
  // between two modules the point may be over no element of the output)
  const barN = v.root.querySelector('.bar'), br = barN?.getBoundingClientRect();
  if (br && br.width && cx >= br.left && cx <= br.right && cy >= br.top && cy <= br.bottom) {
    const horiz = br.width >= br.height, p = horiz ? cx : cy;
    const centres = [...barN.querySelectorAll('.module')].filter(m => m.dataset.entity !== d.id && store.scene.entities[m.dataset.entity])
      .map(m => { const r = m.getBoundingClientRect(); return horiz ? r.left + r.width / 2 : r.top + r.height / 2; });
    return { kind: 'bar', index: centres.filter(c => c < p).length };
  }
  const r = v.root.getBoundingClientRect(), k = r.width / T.w;
  if (cx < r.left || cx > r.right || cy < r.top || cy > r.bottom) return null;
  const [u, vv] = toSide(T.F, (cx - r.left) / k, (cy - r.top) / k);
  if (u < -20 || u > T.F.len + 20 || vv < -20 || vv > 130) return null;
  const geo = v.last?.geo || [];
  const list = T.cards.filter(c => c.kind === 'deckmodule').map(c => ({ id: c.id, u: geo[T.cards.indexOf(c)]?.u ?? 0 }));
  return { kind: 'deck', index: slotAt(list, u, d.id) };
}
function moveModuleDrag(ev) {
  const d = mdrag;
  if (d.dial) { dialMove(d, ev); return; }
  if (!d.clone) {
    if (Math.hypot(ev.clientX - d.x0, ev.clientY - d.y0) <= prefs.slop) return;
    if (dialStart(d, ev)) { dialMove(d, ev); return; }
    const n = d.node, r = n.getBoundingClientRect(), c = document.createElement('div');
    c.className = 'held mheld';
    c.style.setProperty('--app', n.style.getPropertyValue('--app'));
    c.style.borderRadius = getComputedStyle(n).borderRadius;
    c.style.width = r.width + 'px'; c.style.height = r.height + 'px';
    c.innerHTML = n.innerHTML;
    dragLayer.append(c);
    d.clone = c;
    n.style.visibility = 'hidden';
  }
  d.clone.style.transform = `translate(${ev.clientX - d.off[0]}px, ${ev.clientY - d.off[1]}px)`;
  d.target = moduleTarget(d, ev.clientX, ev.clientY);
  suppressUntil = performance.now() + 400;
}
// direct manipulation (M4, Q-40): a drag along the status module sets the
// volume (Shift: the brightness), the OSD is the module grown; a drag across
// the rail still carries the module
function dialStart(d, ev) {
  const e = store.scene.entities[d.id];
  if (!prefs.barDirect || e?.kind !== 'module' || e.module !== 'status') return false;
  const { along, across } = dialTravel(e.output, d, ev);
  if (dragAxis(along, across) !== 'along') return false;
  const what = ev.shiftKey ? 'brightness' : 'volume';
  d.dial = { what, start: what === 'brightness' ? e.state.brightness ?? 70 : e.state.muted ? 0 : e.state.volume ?? 0, a0: along };
  return true;
}
// travel along the rail (up or right raises) and across it, in screen px
function dialTravel(out, d, ev) {
  const horiz = isHorizontal(store.scene.outputs[out].rail), dx = ev.clientX - d.x0, dy = ev.clientY - d.y0;
  return horiz ? { along: dx, across: dy } : { along: -dy, across: dx };
}
function dialMove(d, ev) {
  const e = store.scene.entities[d.id];
  if (!e) return;
  const lv = dialLevel(d.dial.start, dialTravel(e.output, d, ev).along - d.dial.a0, { min: d.dial.what === 'brightness' ? 5 : 0 });
  const st = { ...e.state, [d.dial.what]: lv };
  if (d.dial.what === 'volume') st.muted = false;
  if (st[d.dial.what] !== e.state[d.dial.what] || st.muted !== e.state.muted) store.dispatch({ type: 'entity.set', id: e.id, patch: { state: st } });
  viewOf(e.output)?.moduleOsd(d.dial.what);
  suppressUntil = performance.now() + 400;
}
function finishModuleDrag(ev, cancelled) {
  const d = mdrag;
  if (!d) return;
  mdrag = null;
  if (d.dial) { suppressUntil = performance.now() + 400; return; }
  d.clone?.remove();
  if (d.node.isConnected) d.node.style.visibility = '';
  if (!d.clone) return;                    // a click: the click handler acts
  suppressUntil = performance.now() + 400;
  const t = !cancelled && ev ? moduleTarget(d, ev.clientX, ev.clientY) : null;
  const e = store.scene.entities[d.id];
  if (!t || !e) return;
  const same = (t.kind === 'bar') === (e.kind === 'module');
  if (same) { if (t.index !== modIndex(e)) apply([{ type: 'module.place', id: e.id, at: t.index }]); }
  else apply([{ type: 'module.convert', id: e.id, to: t.kind, at: t.index }]);
  saveModules(); clock();
}
const modIndex = e => Object.values(store.scene.entities).filter(x => x.kind === e.kind && x.within === e.within).sort((a, b) => (a.order ?? 0) - (b.order ?? 0)).findIndex(x => x.id === e.id);

// dropped on the desktop: the card launches its app on that output's
// workspace, and flies there from where the hand let it go
function launchAt(d, t, r) {
  const e = store.scene.entities[d.id];
  if (e?.macro) runMacro(e.macro, { node: d.node, t, r });
  else if (e) launchApp(e.app, d.node, t, r, 'deck.hand.card');
}
// an app launched from a card (the hand's or the AppStack's) at rect r
function launchApp(app, node, t, r, from) {
  const v = viewOf(t.output), T = v?.topology();
  if (!T) return null;
  const vr = v.root.getBoundingClientRect(), k = vr.width / T.w;
  const src = { x: (r.left - vr.left) / k, y: (r.top - vr.top) / k, w: r.width / k, h: r.height / k, rot: 0 };
  v.startRetile(from);
  const id = openWindow(wm, app, { ws: t.ws });
  focusWindow(wm, id);
  const face = [`<div class="card fc" style="--app:${node.style.getPropertyValue('--app')}">${node.innerHTML}</div>`, 48, 67];
  v.flights.play(id, from, 'desktop.window', {
    source: src, target: () => v.winRect(id),
    faces: [face, faceOfWindow(id, v.winRect(id) || { w: 800, h: 500 })],
    hide: on => on ? v.hidden.add(id) : v.hidden.delete(id), entity: id, output: v.id,
  });
  saveLayout();
  return id;
}

// ---- groups: one slot, its members as tabs ----
// The title bar's height: over it, a carried window joins the group (dropHint)
const TITLE_BAR = 30;
function groupKey(what) {
  const id = wm.focus, w = id && wm.windows[id];
  if (!w) return false;
  if (what === 'toggle') toggleGroup(wm, id);
  else if (what === 'out') moveOutOfGroup(wm, id);
  else changeGroupActive(wm, id, what === 'next' ? 1 : -1);
  saveLayout();
  return true;
}

// ---- a window carried between outputs (Alt+drag, the lab's Super) ----
// The window joins the workspace the target output shows; the layout follows
// the pointer (live reflow), and Escape or a right click puts every layout it
// passed through back, exactly.
function localOf(outId, cx, cy) {
  const v = viewOf(outId), T = v?.topology();
  if (!T) return null;
  const r = v.root.getBoundingClientRect(), k = r.width / T.w;
  return { x: (cx - r.left) / k, y: (cy - r.top) / k };
}
function startWindowDrag(id, outId, ev) {
  const v = viewOf(outId), w = wm.windows[id], r = v?.winRect(id);
  const p = localOf(outId, ev.clientX, ev.clientY);
  if (!w || !r || !p) return;
  winDrag = { id, out: outId, homeWs: w.ws, ws: w.ws, snap: snapshotLayout(wm, w.ws), visits: {},
    gx: (p.x - r.x) / r.w, gy: (p.y - r.y) / r.h, rw: r.w, rh: r.h, x: p.x, y: p.y, hint: null, hintKey: null };
  focusWindow(wm, id);
  kbOut = outId;
  ev.preventDefault();
}
function moveWindowDrag(ev) {
  const d = winDrag, w = wm.windows[d.id];
  if (!w) { winDrag = null; return; }
  const out = outputAt(ev.clientX, ev.clientY) || d.out;
  if (out !== d.out) {
    // crossing: the window joins the workspace that output shows; that
    // workspace's layout is kept before it joins, for the cancel path
    const ws = store.scene.outputs[out].ws.active;
    if (d.visits[ws] == null && String(ws) !== String(d.homeWs)) d.visits[ws] = snapshotLayout(wm, ws);
    moveToWorkspace(wm, d.id, ws, false);
    d.out = out; d.ws = ws; d.hint = null; d.hintKey = null; kbOut = out;
  }
  const p = localOf(d.out, ev.clientX, ev.clientY);
  if (!p) return;
  d.x = p.x; d.y = p.y;
  if (w.floating) {
    w.float = { x: p.x - d.gx * d.rw, y: p.y - d.gy * d.rh, w: d.rw, h: d.rh };
    return;
  }
  const v = viewOf(d.out), T = v.topology(), o = store.scene.outputs[d.out], area = T.fr.workArea;
  const local = { x: area.x - o.rect.x, y: area.y - o.rect.y, w: area.w, h: area.h };
  const h = dropHint(wm, d.ws, local, p.x, p.y, d.id, TITLE_BAR), key = JSON.stringify(h.hint);
  if (key !== d.hintKey) { d.hintKey = key; d.hint = h; moveWindowTo(wm, d.id, d.ws, h.hint); }
}
function endWindowDrag() {
  // the live reflow applied the last target (a pass over a group's tab bar
  // already joined that group); there is nothing left to commit
  winDrag = null;
}
function cancelWindowDrag() {
  const d = winDrag;
  if (!d) return false;
  winDrag = null;
  const w = wm.windows[d.id];
  if (w && String(w.ws) !== String(d.homeWs)) moveToWorkspace(wm, d.id, d.homeWs, false);
  for (const [ws, snap] of Object.entries(d.visits)) restoreLayout(wm, isNaN(+ws) ? ws : +ws, snap);
  restoreLayout(wm, d.homeWs, d.snap);
  return true;
}
document.getElementById('holder').addEventListener('contextmenu', ev => {
  if (winDrag) { ev.preventDefault(); cancelWindowDrag(); }
  else if (winResize) { ev.preventDefault(); cancelWindowResize(); }
});

// ---- a window resized by its border (resize_on_border) ----
// The divider the press grabbed follows the pointer (the wm holds it even if
// a split flips under it); a floating window moves the edge it was taken by.
// Escape or a right click put the layout back as it was at the press.
function localArea(outId) {
  const v = viewOf(outId), T = v.topology(), o = store.scene.outputs[outId], a = T.fr.workArea;
  return { x: a.x - o.rect.x, y: a.y - o.rect.y, w: a.w, h: a.h };
}
const outputOfWs = ws => Object.values(store.scene.outputs).find(o => String(o.ws.active) === String(ws))?.id;
function borderUnder(ev) {
  if (!prefs.resizeOnBorder || ev.target.closest?.('.bar, .deck, .surfaces, .envelope, .panel, .sheet, .appstack')) return null;
  const out = outputAt(ev.clientX, ev.clientY), v = out && viewOf(out), p = out && localOf(out, ev.clientX, ev.clientY);
  if (!p) return null;
  const hit = borderAt(v.rects, p.x, p.y);
  return hit && { ...hit, out, p };
}
function borderCursor(ev) {
  if (winResize) return;
  const hit = !drag && !winDrag && !winCard && !winHold && borderUnder(ev);
  for (const v of views) v.root.style.cursor = hit && hit.out === v.id ? edgeCursor(hit.edges) : '';
}
function startWindowResize(ev) {
  const hit = borderUnder(ev), w = hit && wm.windows[hit.id];
  if (!w) return false;
  winResize = { id: hit.id, out: hit.out, edges: { ...hit.edges }, lx: hit.p.x, ly: hit.p.y, ws: w.ws, snap: snapshotLayout(wm, w.ws), float: w.float && { ...w.float } };
  focusWindow(wm, hit.id);
  ev.preventDefault();
  return true;
}
function moveWindowResize(ev) {
  const d = winResize, w = wm.windows[d.id], p = localOf(d.out, ev.clientX, ev.clientY);
  if (!w || !p) { winResize = null; return; }
  const dx = p.x - d.lx, dy = p.y - d.ly;
  if (w.floating) w.float = resizeFloat(w.float, d.edges, dx, dy);
  else resizeTiled(wm, d.id, dx, dy, localArea(d.out), d.edges);
  d.lx = p.x; d.ly = p.y;
}
function cancelWindowResize() {
  const d = winResize;
  if (!d) return;
  winResize = null;
  restoreLayout(wm, d.ws, d.snap);
  if (d.float && wm.windows[d.id]) wm.windows[d.id].float = d.float;
}

// ---- a window held still becomes a card, then goes to the cache ----
// v2's gesture, ported: the ring fills, the window folds into a card in the
// hand (the wm stashes it), and the card can be dropped on a desktop, dropped
// back in the Deck, or sent to the cache with a right click.
function startWindowHold(id, outId, ev) {
  const w = wm.windows[id];
  if (!w) return;
  // the snapshot is the state the cancel returns to: before the focus
  winHold = { id, out: outId, homeWs: w.ws, snap: snapshotLayout(wm, w.ws),
    x: ev.clientX, y: ev.clientY, x0: ev.clientX, y0: ev.clientY, t0: performance.now(), tick: null };
  // (follow_mouse 3: a click on a window does not give it the keyboard, Q-22)
  if (wm.cfg.followMouse !== 3) focusWindow(wm, id);
  const ring = document.getElementById('holdRing');
  const tick = () => {
    if (!winHold) return;
    const p = Math.min(1, (performance.now() - winHold.t0) / prefs.winHoldMs);
    ring.style.display = 'block';
    ring.style.left = winHold.x + 'px'; ring.style.top = winHold.y + 'px';
    ring.querySelector('.p').style.strokeDashoffset = (119.4 * (1 - p)).toFixed(1);
    if (p >= 1) grabWindowCard(); else winHold.tick = setTimeout(tick, 24);
  };
  winHold.tick = setTimeout(tick, 24);
}
function cancelWindowHold() {
  if (!winHold) return;
  clearTimeout(winHold.tick);
  winHold = null;
  document.getElementById('holdRing').style.display = 'none';
}
// a card in flight has the Deck's current form, size and face (8v, V6)
const cardW = () => cardDims(prefs.cardForm, prefs.cardSize)[0], cardH = () => cardDims(prefs.cardForm, prefs.cardSize)[1];
const cardFaceHTML = app => `<div class="card fc f-${prefs.cardForm}${prefs.cardFace === 'dark' ? ' dark' : ''}" style="--app:${appColor(app)}"><span class="pip" aria-hidden="true">${appIcon(app)}</span></div>`;
const cloneRectIn = (outId, cx, cy) => {
  const p = localOf(outId, cx, cy);
  return p && { x: p.x - cardW() / 2, y: p.y - cardH() / 2, w: cardW(), h: cardH(), rot: 0 };
};
function grabWindowCard() {
  const h = winHold;
  if (!h) return;
  cancelWindowHold();
  const w = wm.windows[h.id], v = viewOf(h.out), T = v?.topology(), r = v?.winRect(h.id);
  if (!w || !r) return;
  const k = v.root.getBoundingClientRect().width / T.w;
  stashWindow(wm, h.id);
  syncStash();
  const cw = cardW() * k, ch = cardH() * k;
  const clone = document.createElement('div');
  clone.className = 'held';
  // a window folded into a card takes the Deck's form and face (8v)
  clone.dataset.form = prefs.cardForm; clone.dataset.face = prefs.cardFace;
  clone.style.borderRadius = (prefs.cardForm === 'tile' ? 12 : 5) * k + 'px';
  clone.style.width = cw + 'px'; clone.style.height = ch + 'px';
  clone.style.setProperty('--app', appColor(w.app));
  clone.innerHTML = `<span class="pip" aria-hidden="true">${appIcon(w.app)}</span>`;
  dragLayer.append(clone);
  winCard = { id: h.id, app: w.app, out: h.out, homeWs: h.homeWs, snap: h.snap, x: h.x, y: h.y, clone, target: null, hidden: false };
  moveWindowCard(h.x, h.y);
  // the window folds into the held card (one object, two states)
  v.flights.play('win:' + h.id, 'desktop.window', 'held.card', {
    source: { ...r, rot: 0 }, target: () => cloneRectIn(h.out, winCard?.x ?? h.x, winCard?.y ?? h.y),
    faces: [faceOfWindow(h.id, r), [cardFaceHTML(w.app), cardW(), cardH()]],
    hide: on => { clone.style.visibility = on ? 'hidden' : ''; },
    entity: h.id, output: h.out,
  });
}
function moveWindowCard(cx, cy) {
  const d = winCard;
  if (!d) return;
  d.x = cx; d.y = cy;
  d.clone.style.transform = `translate(${cx - d.clone.offsetWidth / 2}px, ${cy - d.clone.offsetHeight / 2}px)`;
  const out = outputAt(cx, cy);
  if (out) kbOut = out;
  d.target = out ? (deckTarget(out, cx, cy) || { kind: 'desktop', output: out, ws: store.scene.outputs[out].ws.active }) : null;
}
function settleWindowCard(d) {
  const out = d.target?.output || d.out, v = viewOf(out);
  const from = cloneRectIn(out, d.x, d.y);
  d.clone.remove();
  syncStash();
  const stashId = stashFor(d.app);
  if (v && from && store.scene.entities[stashId]?.output === out) {
    v.topology();
    const face = [cardFaceHTML(d.app), cardW(), cardH()];
    v.flights.play('win:' + d.id, 'held.card', 'deck.stash.card', {
      source: from, target: () => v.cardRect(stashId), faces: [face, face], entity: d.id, output: v.id,
    });
  }
}
function drawWindowCard(d, t) {
  const v = viewOf(t.output), o = store.scene.outputs[t.output], T = v?.topology(), p = localOf(t.output, d.x, d.y);
  if (!v || !T || !p) { returnWindowCard(d); return; }
  const area = T.fr.workArea, local = { x: area.x - o.rect.x, y: area.y - o.rect.y, w: area.w, h: area.h };
  const hint = dropHint(wm, t.ws, local, p.x, p.y, null, 0);
  drawWindow(wm, d.id, t.ws, hint.hint, true);
  focusWindow(wm, d.id);
  syncStash();
  const from = cloneRectIn(t.output, d.x, d.y);
  d.clone.remove();
  v.flights.play('win:' + d.id, 'held.card', 'desktop.window', {
    source: from, target: () => v.winRect(d.id),
    faces: [[cardFaceHTML(d.app), cardW(), cardH()], faceOfWindow(d.id, v.winRect(d.id) || { w: 800, h: 500 })],
    hide: on => on ? v.hidden.add(d.id) : v.hidden.delete(d.id), entity: d.id, output: v.id,
  });
}
function returnWindowCard(d) {
  const w = wm.windows[d.id];
  if (!w) { d.clone.remove(); return; }
  drawWindow(wm, d.id, d.homeWs, null, true);
  restoreLayout(wm, d.homeWs, d.snap);
  syncStash();
  const v = viewOf(d.out), from = cloneRectIn(d.out, d.x, d.y), r = v?.winRect(d.id);
  d.clone.remove();
  if (v && from && r) v.flights.play('win:' + d.id, 'held.card', 'desktop.window', {
    source: from, target: () => v.winRect(d.id),
    faces: [[cardFaceHTML(d.app), cardW(), cardH()], faceOfWindow(d.id, r)],
    hide: on => on ? v.hidden.add(d.id) : v.hidden.delete(d.id), entity: d.id, output: v.id,
  });
}
function dropWindowCard() {
  const d = winCard;
  winCard = null;
  if (!d) return;
  if (d.target?.kind === 'deck') settleWindowCard(d);
  else if (d.target?.kind === 'desktop') drawWindowCard(d, d.target);
  else returnWindowCard(d);
}
document.getElementById('holder').addEventListener('contextmenu', ev => {
  if (!winCard) return;
  ev.preventDefault();
  const d = winCard;
  winCard = null;
  d.target = { kind: 'deck', output: d.out };
  settleWindowCard(d);
});
// right click on a card, as in v2: its sheet (the held window card above has
// its own right click, which puts it in the cache)
document.getElementById('holder').addEventListener('contextmenu', ev => {
  if (winDrag || winCard) return;
  const n = ev.target.closest('[data-entity]');
  const e = n && store.scene.entities[n.dataset.entity];
  if (!e || (e.kind !== 'card' && e.kind !== 'stash')) return;
  ev.preventDefault();
  openSheet(e.id);
});

// the envelope: a tab switches the content (a remeasure: topology); a panel
// control acts on the wm or repaints a module's state (paint)
function envelopeAct(envId, n) {
  const env = store.scene.entities[envId], v = viewOf(env.output);
  const [group, what, arg] = (n.dataset.action || '').split('.');
  if (group === 'session') { sessionAct(what); return; }
  if (group === 'tray') { trayAct(env, what); return; }
  if (group === 'media') {
    const cm = moduleEntity(store.scene, env.output, 'clock');
    if (what === 'play') store.dispatch({ type: 'entity.set', id: cm.id, patch: { state: { ...(cm.state || {}), playing: !cm.state?.playing } } });
    else notify({ app: 'music', title: frName('music'), body: what === 'next' ? 'Titre suivant' : 'Titre précédent' }, { out: env.output });
    v.renderEnvelope(store.scene.entities[envId]); focusEntity(n.dataset.entity); return;
  }
  if (group === 'notifs') { centreAct(envId, what, arg); return; }
  if (group === 'ws') {
    const out = store.scene.outputs[env.output];
    apply([{ type: 'output.set', id: env.output, patch: { ws: { ...out.ws, previous: out.ws.active, active: +what } } }]);
  } else if (group === 'status') {
    const id = moduleEntity(store.scene, env.output, 'status').id, st = { ...store.scene.entities[id].state };
    if (what === 'wifi') st.wifi = st.wifi ? null : 'gnu6-lab';
    if (what === 'bt') st.bt = !st.bt;
    if (what === 'dnd') setPref('dnd', !prefs.dnd);
    if (what === 'mute') st.muted = !st.muted;
    if (what === 'bridown') st.brightness = Math.max(5, (st.brightness ?? 70) - 5);
    if (what === 'briup') st.brightness = Math.min(100, (st.brightness ?? 70) + 5);
    if (what === 'voldown') st.volume = Math.max(0, st.volume - 5);
    if (what === 'volup') st.volume = Math.min(100, st.volume + 5);
    store.dispatch({ type: 'entity.set', id, patch: { state: st } });
  } else return;
  v.renderEnvelope(store.scene.entities[envId]);
  focusEntity(n.dataset.entity);
}

// a tray app's menu: show its window, mute it (the music plays or pauses),
// quit it with its windows; the menu closes, the focus goes back to its icon
function trayAct(env, what) {
  const app = env.tab.slice(5), back = env.returnTo, mine = Object.values(wm.windows).filter(w => w.app === app);
  apply([{ type: 'entity.remove', id: env.id }]);
  if (what === 'show' && mine[0]) {
    const w = mine.find(x => x.ws === store.scene.outputs[env.output].ws.active) || mine[0], out = store.scene.outputs[env.output];
    if (w.ws !== out.ws.active && typeof w.ws === 'number') apply([{ type: 'output.set', id: env.output, patch: { ws: { ...out.ws, previous: out.ws.active, active: w.ws } } }]);
    focusWindow(wm, w.id); saveLayout(); return;
  }
  if (what === 'mute') {
    if (app === 'music') { const cm = moduleEntity(store.scene, env.output, 'clock'); store.dispatch({ type: 'entity.set', id: cm.id, patch: { state: { ...(cm.state || {}), playing: !cm.state?.playing } } }); }
    else notify({ app, title: frName(app), body: 'Muet' }, { out: env.output });
  }
  if (what === 'quit') { for (const w of mine) closeWindow(wm, w.id); syncStash(); saveLayout(); syncTray(); return; }
  focusEntity(back);
}
// the notification centre: the envelope on its Notifications tab
function openCentre(out) {
  dropToast(out);
  const env = store.scene.entities[`env.${out}`];
  if (!env) { const add = viewOf(out).openEnvelope('notifs'); apply([{ ...add, entity: { ...add.entity, held: true } }]); }
  else if (env.tab !== 'notifs' || !env.held) apply([{ type: 'entity.set', id: env.id, patch: { tab: 'notifs', held: true, size: null, returnTo: moduleEntity(store.scene, env.output, 'notifs')?.id } }]);
  return `env.${out}`;
}
function centreAct(envId, what, arg) {
  const id = +arg;
  const ids = () => [...document.querySelectorAll(`#holder [data-entity^="${CSS.escape(envId)}.del"]`)].map(n => n.dataset.entity);
  let back = `${envId}.${what}`;
  if (what === 'dnd') setPref('dnd', !prefs.dnd);
  else if (what === 'clear') { clearNotices(notices); syncNotifs(); back = `${envId}.dnd`; }
  // a group (P4): unfolded or folded (its shape changes: measured again), or
  // closed at once
  else if (what === 'group' || what === 'gclose') {
    const env = store.scene.entities[envId], key = arg === '_' ? null : arg, open = new Set(env?.state?.open || []);
    if (what === 'group') { open.has(arg) ? open.delete(arg) : open.add(arg); back = `${envId}.group.${arg}`; }
    else { dismissGroup(notices, key); open.delete(arg); syncNotifs(); back = `${envId}.dnd`; }
    // drawn with its new state first, then measured (the shape follows the content)
    if (env) { store.dispatch({ type: 'entity.set', id: envId, patch: { state: { ...env.state, open: [...open] } } }); viewOf(env.output).renderEnvelope(store.scene.entities[envId]); apply([{ type: 'entity.set', id: envId, patch: { size: null } }]); }
  }
  else if (what === 'del') {
    const list = ids(), i = list.indexOf(`${envId}.del${id}`);
    dismissNotice(notices, id);
    syncNotifs();
    const left = ids();
    back = left[Math.min(Math.max(i, 0), left.length - 1)] || `${envId}.dnd`;
  }
  const env = store.scene.entities[envId];
  if (env) viewOf(env.output).renderEnvelope(env);
  focusEntity(back);
}

// An action invoked (P3): the notice closes unless it is resident. In the
// lab, « open » brings its application (focused, or a new window); the other
// keys only answer the application, which the lab does not run.
function noticeAction(n) {
  const [nid, key] = n.dataset.nact.split(':'), out = n.closest('.out')?.dataset.out || kbOut;
  const r = invokeAction(notices, +nid, key);
  if (!r) return;
  if (key === 'open' && r.app) {
    const ws = store.scene.outputs[out].ws.active, w = Object.values(wm.windows).find(x => x.app === r.app && x.ws === ws);
    focusWindow(wm, w ? w.id : openWindow(wm, r.app, { ws }));
    saveLayout();
  }
  syncNotifs();
  const env = store.scene.entities[`env.${out}`];
  if (env?.tab === 'notifs') { apply([{ type: 'entity.set', id: env.id, patch: { size: null } }]); focusEntity(`${env.id}.dnd`); }
}

// ---- the AppStack (8n): every app of the catalogue, as cards ----
// Its state (the field's text, the category, the card whose actions show) is
// a paint: typing never changes the topology; the view measures again only
// when the grid changes shape (N12). The text and the category are kept per
// output for the next opening (N10, v2's).
const stackMem = {}, stackFreq = {};
function toggleAppStack(outId = kbOut) {
  const id = `appstack.${outId}`, open = store.scene.entities[id];
  if (open) { apply([{ type: 'entity.remove', id }]); return false; }
  const deck = Object.values(store.scene.entities).find(e => e.kind === 'deck' && e.output === outId);
  if (!deck) return false;
  const opener = moduleEntity(store.scene, outId, 'appstack')?.id;
  apply([{ type: 'entity.add', entity: { id, kind: 'appstack', output: outId, attachedTo: deck.id, openedAt: store.revision, label: 'Applications', returnTo: opener, state: { text: '', cat: 'all', menu: null, ...stackMem[outId] } } }]);
  return id;
}
// the field is the AppStack's keyboard home: opened, it takes the keyboard
function focusField(id) {
  viewOf(store.scene.entities[id]?.output)?.renderStacks();
  focusEntity(`${id}.q`);
  const q = document.querySelector(`#holder [data-entity="${CSS.escape(id + '.q')}"]`);
  if (q) q.setSelectionRange(q.value.length, q.value.length);
}
function stackState(id, patch) {
  const a = store.scene.entities[id];
  if (!a) return;
  const st = { text: '', cat: 'all', menu: null, ...a.state, ...patch };
  store.dispatch({ type: 'entity.set', id, patch: { state: st } });
  stackMem[a.output] = { text: st.text, cat: st.cat };
  viewOf(a.output)?.renderStacks();
  // measured again only if the grid changed shape (the view compares)
  afterTopology();
}
function closeStack(id) {
  const a = store.scene.entities[id];
  if (!a) return;
  apply([{ type: 'entity.remove', id }]);
  if (a.returnTo && store.scene.entities[a.returnTo]) focusEntity(a.returnTo);
}
// a tile launches its app on the output's workspace, flying from the tile;
// the AppStack closes unless the setting keeps it (N1)
function launchFromStack(id, app, tileNode) {
  const a = store.scene.entities[id];
  if (!a) return;
  // a joker plays its macro (8u, K4), and the AppStack does as after a launch
  if (isJoker(app)) {
    runMacro(app.slice(6));
    if (prefs.asCloseOnLaunch) apply([{ type: 'entity.remove', id }]);
    else viewOf(a.output)?.renderStacks();
    return;
  }
  const face = tileNode?.querySelector('.face'), r = face?.getBoundingClientRect();
  stackFreq[app] = (stackFreq[app] || 0) + 1;
  const t = { output: a.output, ws: store.scene.outputs[a.output].ws.active };
  if (face && r?.width) launchApp(app, face, t, r, 'appstack.card');
  else { focusWindow(wm, openWindow(wm, app, { ws: t.ws })); saveLayout(); }
  if (prefs.asCloseOnLaunch) apply([{ type: 'entity.remove', id }]);
  else viewOf(a.output)?.renderStacks();
}
// a card's name and its notice's head: a joker's is its macro's (8u)
const jokerName = app => ctl.reg.actions[app.slice(6)]?.name || app;
const cardNotice = (app, label, body) => isJoker(app) ? { icon: 'joker', title: label || jokerName(app), body } : { app, title: frName(app), body };
function armFromStack(a, app, scope, at = null) {
  apply([{ type: 'hand.arm', app, label: isJoker(app) ? jokerName(app) : appName(app), scope, output: a.output }]);
  if (at != null) {
    const c = Object.values(store.scene.entities).find(x => x.kind === 'card' && x.output === a.output && x.app === app);
    if (c) apply([{ type: 'hand.place', id: c.id, to: a.output, deck: `deck.${a.output}`, at }]);
  }
  notify(cardNotice(app, null, scope === 'common' ? 'Armée partout' : 'Armée sur cet écran'));
}
function appstackAct(id, n) {
  const a = store.scene.entities[id];
  if (!a) return;
  const st = a.state || {}, ds = n.dataset;
  if (ds.close !== undefined) { closeStack(id); return; }
  if (ds.cat) { stackState(id, { cat: ds.cat, menu: null }); focusEntity(n.dataset.entity); return; }
  if (ds.mode) { stackState(id, { text: withMode(st.text || '', ds.mode), menu: null }); focusField(id); return; }
  if (ds.act) {
    const app = ds.app;
    if (ds.act === 'new' || ds.act === 'play') { launchFromStack(id, app, document.querySelector(`#holder [data-entity="${CSS.escape(`${id}.app.${app.replace(':', '.')}`)}"]`)); return; }
    // « Modifier la macro… » (K5): the AppStack gives way to the Réglages
    if (ds.act === 'editmacro') { apply([{ type: 'entity.remove', id }]); editMacro({ output: a.output, macro: app.slice(6) }); return; }
    if (ds.act === 'arm' || ds.act === 'armlocal') armFromStack(a, app, ds.act === 'arm' ? 'common' : 'local');
    if (ds.act === 'disarm') {
      const c = Object.values(store.scene.entities).find(x => x.kind === 'card' && x.output === a.output && x.app === app);
      if (c) { apply([{ type: 'hand.disarm', id: c.id }]); notify(cardNotice(app, c.label, c.scope === 'common' ? 'Désarmée partout' : 'Désarmée sur cet écran')); }
    }
    // the actions change with the state: the keyboard goes to the first one
    viewOf(a.output)?.renderStacks();
    focusEntity(`${id}.act.${isJoker(app) ? 'play' : 'new'}`);
    return;
  }
  if (ds.app) launchFromStack(id, ds.app, n);
}
// the field: each keystroke is a paint (the actions of a card close)
document.getElementById('holder').addEventListener('input', ev => {
  const q = ev.target.closest?.('.appstack input');
  if (!q) return;
  stackState(q.closest('.appstack').dataset.entity, { text: q.value, menu: null });
});
// right click on a tile: its actions (N3)
document.getElementById('holder').addEventListener('contextmenu', ev => {
  const tile = ev.target.closest('.appstack .astile');
  if (!tile || drag) return;
  ev.preventDefault();
  const id = tile.closest('.appstack').dataset.entity;
  stackState(id, { menu: store.scene.entities[id]?.state?.menu === tile.dataset.app ? null : tile.dataset.app });
});
// The AppStack's keyboard (N2, N3, N10): the field, the `@` proposals, the
// rail, the grid and a card's actions, a closed Tab loop; arrows move in two
// dimensions in the grid; Enter in the field launches the first result;
// Escape drops the `@` token, then a card's actions, then closes. A letter
// typed outside the field goes into it (v2's).
const STACK_ZONES = ['field', 'prop', 'rail', 'grid', 'act', 'head'];
function stackKey(ev) {
  const ae = document.activeElement, node = ae?.closest?.('.appstack');
  if (!node) return false;
  const id = node.dataset.entity, a = store.scene.entities[id];
  if (!a) return false;
  const st = a.state || {}, k = ev.key;
  const zoneOf = el => el.matches('input') ? 'field' : el.closest('.asprop') ? 'prop' : el.closest('.asrail') ? 'rail' : el.closest('.asgrid') ? 'grid' : el.closest('.asact') ? 'act' : 'head';
  const zone = zoneOf(ae);
  const all = sel => [...node.querySelectorAll(sel)].filter(n => !n.closest('[hidden]'));
  const members = z => ({ field: all('input'), prop: all('.asprop [data-mode]'), rail: all('.asrail [data-cat]'), grid: all('.astile'), act: all('.asact [data-act]'), head: all('[data-close]') })[z];
  const kbTook = () => { focusBy = 'kb'; pin = lastPointer ? { ...lastPointer } : null; };
  const go = n => { if (n) { focusEntity(n.dataset.entity); if (n.matches('input')) n.setSelectionRange(n.value.length, n.value.length); kbTook(); } ev.preventDefault(); return true; };
  // the entry of a zone: the selected category, the tile whose actions show
  const entry = z => z === 'rail' ? members(z).find(n => n.getAttribute('aria-selected') === 'true') || members(z)[0]
    : z === 'grid' ? members(z).find(n => n.dataset.app === st.menu) || members(z)[0] : members(z)[0];
  if ((k === 'ContextMenu' || (ev.shiftKey && k === 'F10')) && zone === 'grid') {
    ev.preventDefault();
    stackState(id, { menu: ae.dataset.app });
    return go(members('act')[0]);
  }
  if (k === 'Escape') {
    if (zone === 'act' || st.menu) { const app = st.menu; stackState(id, { menu: null }); return go(members('grid').find(n => n.dataset.app === app) || members('field')[0]); }
    const t = String(st.text || '').trimStart();
    if (t.startsWith('@')) {
      const intent = fieldIntent(t);
      stackState(id, { text: intent.kind === 'proposing' ? '' : t.replace(/^@\S*\s?/, '') });
      return go(members('field')[0]);
    }
    ev.preventDefault();
    closeStack(id);
    return true;
  }
  if (k === 'Tab') {
    const zones = STACK_ZONES.filter(z => members(z).length), i = zones.indexOf(zone);
    const next = zones[(i + (ev.shiftKey ? -1 : 1) + zones.length) % zones.length];
    return go(entry(next));
  }
  if (zone === 'field') {
    const c = viewOf(a.output).stackOf(id);
    if (k === 'Enter') {
      ev.preventDefault();
      if (c.intent === 'proposing') { if (c.proposals[0]) { stackState(id, { text: withMode(st.text || '', c.proposals[0]) }); go(members('field')[0]); } return true; }
      if (c.order[0]) launchFromStack(id, c.order[0], members('grid')[0]);
      return true;
    }
    if (k === 'ArrowDown') return go(c.intent === 'proposing' ? members('prop')[0] : entry('grid'));
    return false;                         // the field keeps its own keys
  }
  // a printable key, elsewhere in the AppStack: into the field
  if (k.length === 1 && !ev.ctrlKey && !ev.altKey && !ev.metaKey && k !== ' ') { const q = members('field')[0]; if (q) { focusEntity(q.dataset.entity); q.setSelectionRange(q.value.length, q.value.length); } return true; }
  const list = members(zone), i = list.indexOf(ae);
  if (zone === 'grid' && ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(k)) {
    const near = nearest(ae, list, k);
    if (near) return go(near);
    if (k === 'ArrowLeft') return go(entry('rail'));
    if (k === 'ArrowUp') return go(members('field')[0]);
    ev.preventDefault();
    return true;
  }
  if (zone === 'rail' && (k === 'ArrowUp' || k === 'ArrowDown' || k === 'Home' || k === 'End')) {
    const j = k === 'Home' ? 0 : k === 'End' ? list.length - 1 : Math.max(0, Math.min(list.length - 1, i + (k === 'ArrowDown' ? 1 : -1)));
    // a tab selects as it takes the focus (automatic activation)
    stackState(id, { cat: list[j].dataset.cat, menu: null });
    return go(members('rail')[j]);
  }
  if (zone === 'rail' && k === 'ArrowRight') return go(entry('grid'));
  if (zone === 'prop' && (k === 'ArrowUp' || k === 'ArrowDown')) return go(k === 'ArrowUp' && i === 0 ? members('field')[0] : list[Math.max(0, Math.min(list.length - 1, i + (k === 'ArrowDown' ? 1 : -1)))]);
  if (zone === 'act' && (k === 'ArrowLeft' || k === 'ArrowRight')) return go(list[(i + (k === 'ArrowRight' ? 1 : -1) + list.length) % list.length]);
  if ((zone === 'grid' || zone === 'act' || zone === 'prop') && (k === 'Home' || k === 'End')) return go(k === 'Home' ? list[0] : list.at(-1));
  if (KEYS.has(k)) { ev.preventDefault(); return true; }
  return false;
}
// the tile nearest in a direction: on its row or column first, then by distance
function nearest(from, list, k) {
  const c = r => [r.left + r.width / 2, r.top + r.height / 2], [x0, y0] = c(from.getBoundingClientRect());
  const [dx, dy] = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[k];
  let best = null, bs = Infinity;
  for (const n of list) {
    if (n === from) continue;
    const [x, y] = c(n.getBoundingClientRect()), along = (x - x0) * dx + (y - y0) * dy, across = Math.abs((x - x0) * dy + (y - y0) * dx);
    if (along < 4) continue;
    const s = along + across * 3;
    if (s < bs) { bs = s; best = n; }
  }
  return best;
}
// a tile carried (N4): into the hand it arms there, on the desktop it
// launches; let go inside the AppStack it stays where it was
function inStack(id, x, y) {
  const n = document.querySelector(`#holder [data-entity="${CSS.escape(id)}"]`), r = n?.getBoundingClientRect();
  return !!r && x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
}
function startStackDrag(tile, ev) {
  const as = tile.closest('.appstack'), a = store.scene.entities[as.dataset.entity], face = tile.querySelector('.face');
  if (!a || !face) return;
  const r = face.getBoundingClientRect();
  drag = { id: null, app: tile.dataset.app, stack: a.id, home: a.output, node: face, r, off: [ev.clientX - r.left, ev.clientY - r.top], clone: null, target: null,
    g: press({ pile: 'appstack' }, ev.clientX, ev.clientY, performance.now()) };
  drag.timer = setTimeout(() => {
    if (!drag || drag.g.phase !== 'pressed') return;
    drag.g = step(drag.g, { type: 'tick', t: performance.now() }, dragOpts());
    if (drag.g.phase === 'grabbed') lift();
  }, prefs.holdMs + 10);
}
function dropStackCard(d, t, rect, ev) {
  const a = store.scene.entities[d.stack];
  if (a && ev && inStack(a.id, ev.clientX, ev.clientY)) return;
  if (t.kind === 'deck' && t.group === 'hand') armFromStack({ output: t.output }, d.app, 'common', t.index);
  else if (t.kind === 'desktop' && isJoker(d.app)) {
    // a joker played where it is let go (K6, O8)
    runMacro(d.app.slice(6), { node: d.node, t, r: rect });
    if (a && prefs.asCloseOnLaunch) apply([{ type: 'entity.remove', id: a.id }]);
  } else if (t.kind === 'desktop') {
    stackFreq[d.app] = (stackFreq[d.app] || 0) + 1;
    launchApp(d.app, d.node, t, rect, 'appstack.card');
    if (a && prefs.asCloseOnLaunch) apply([{ type: 'entity.remove', id: a.id }]);
  }
}

// ---- the Réglages: a panel out of the Deck (DECK-PANEL-01) ----
// It opens from the Réglages card (its "Ouvrir"), above that card; Escape and
// the close button give the focus back to the card. One per output.
let lastPage = 'bar';
function openSettings(cardId) {
  const card = store.scene.entities[cardId], id = `panel.${card.output}.settings`;
  if (store.scene.entities[id]) return id;
  apply([{ type: 'entity.add', entity: { id, kind: 'panel', output: card.output, attachedTo: `deck.${card.output}`, anchor: cardId, returnTo: cardId, page: lastPage, openedAt: store.revision, label: 'Réglages' } }]);
  return id;
}
function panelAct(n) {
  const pid = n.closest('.panel')?.dataset.entity, p = store.scene.entities[pid];
  if (!p || n.getAttribute('aria-disabled') === 'true' || n.disabled) return;
  if (n.dataset.close !== undefined) { apply([{ type: 'entity.remove', id: pid }]); focusEntity(p.returnTo); return; }
  // a page is paint: the panel was measured over every page at open
  // a rule added or removed changes the page's length: the panel is measured again
  if (n.dataset.ruleadd !== undefined || n.dataset.ruleremove !== undefined) {
    if (n.dataset.ruleremove !== undefined) wm.rules.splice(+n.dataset.ruleremove, 1);
    else { const app = n.parentElement.querySelector('select')?.value; if (app && !wm.rules.some(r => r.app === app)) wm.rules.push({ app }); }
    saveWm();
    apply([{ type: 'entity.set', id: pid, patch: { size: null } }]);
    repaintPanels();
    const back = n.dataset.ruleremove !== undefined ? `${pid}.ruleapp` : `${pid}.r${wm.rules.length - 1}.float`;
    if (document.querySelector(`#holder [data-entity="${CSS.escape(back)}"]`)) focusEntity(back);
    return;
  }
  if (n.dataset.ruleapp !== undefined || n.dataset.ctlact !== undefined || n.dataset.ctlname || n.dataset.ctlcmd || n.dataset.ctlstep || n.dataset.ctlfilter !== undefined) return;
  if (n.dataset.ctl) { ctlAct(pid, n); return; }
  // Réglages › Labo (8s H6): reset every setting, or copy them
  if (n.dataset.labact === 'reset') { applyLabState(presetState('gnosix', labDefaults())); focusEntity(n.dataset.entity); return; }
  if (n.dataset.labact === 'copy') {
    const said = document.querySelector(`[data-entity="${pid}"] [data-labcopied]`);
    Promise.resolve(navigator.clipboard?.writeText(labJSON())).then(() => true, () => false)
      .then(ok => { if (said) said.textContent = tr(ok && navigator.clipboard ? 'Copié.' : 'Copie refusée : le JSON est ci-dessous.'); });
    return;
  }
  // the modules back where the seed puts them, on every output
  if (n.dataset.modreset !== undefined) {
    try { localStorage.removeItem(MOD_KEY); } catch (e) {}
    const fresh = createStore();
    seed(fresh, createWM(), { outputs: Object.keys(store.scene.outputs) });
    const back = Object.keys(store.scene.outputs).flatMap(o => restoreModules(store.scene, o, moduleLayout(fresh.scene, o)));
    if (back.length) { apply(back); clock(); }
    focusEntity(n.dataset.entity);
    return;
  }
  if (n.dataset.notifytest !== undefined) {
    notify(n.dataset.notifytest === 'critical'
      ? { title: 'Batterie faible', body: 'Branchez le secteur.', icon: 'power', urgency: 'critical' }
      : { app: 'mail', title: 'Courrier', body: 'Une notification d’essai.', actions: [['open', 'Ouvrir'], ['later', 'Plus tard']] });
    focusEntity(n.dataset.entity); return;
  }
  // a contract tuned back to what it declares (Mouvements)
  if (n.dataset.motreset) { const m = { ...prefs.motion }; delete m[n.dataset.motreset]; setPref('motion', m); focusEntity(`${pid}.nav.motion`); return; }
  // a rule for one application (P1)
  if (n.dataset.nrule) { setPref('notifRules', { ...prefs.notifRules, [n.dataset.nrule.slice(3)]: n.dataset.value }); focusEntity(n.dataset.entity); return; }
  if (n.dataset.page) { lastPage = n.dataset.page; if (p.page !== n.dataset.page) store.dispatch({ type: 'entity.set', id: pid, patch: { page: n.dataset.page } }); focusEntity(n.dataset.entity); return; }
  const val = n.dataset.value ?? (n.getAttribute('role') === 'switch' ? n.getAttribute('aria-checked') !== 'true' : n.value);
  setting(p, n.dataset, val);
}
// one control, one change: a lab pref, an output's field, a module's state
// (paint), the wm's layout, or the shape's own radii
function setting(p, ds, val, repaint = true) {
  if (ds.mot) { tuneContract(ds.mot, val); if (repaint) repaintPanels(); return; }
  if (ds.pref === 'lang') { applyLang(val); return; }
  if (ds.outputs) { setOutput(ds.outputs, val === true || val === 'true'); return; }
  if (ds.pref === 'screen2' || ds.pref === 'screen2Side') { setScreen2(ds.pref === 'screen2' ? val : prefs.screen2, ds.pref === 'screen2Side' ? val : prefs.screen2Side); return; }
  if (ds.pref) { const cur = prefs[ds.pref]; setPref(ds.pref, typeof cur === 'number' ? +val : val); return; }
  // an app shown in the AppStack or hidden from it (N11)
  if (ds.hide) { const app = ds.hide.slice(3), on = val === true || val === 'true'; setPref('hiddenApps', on ? prefs.hiddenApps.filter(x => x !== app) : [...new Set([...prefs.hiddenApps, app])]); return; }
  if (ds.out) { const out = store.scene.outputs[p.output]; if (out[ds.out] !== val) { apply([{ type: 'output.set', id: p.output, patch: { [ds.out]: val } }]); syncFrames(); savePrefs(); } }
  else if (ds.state) {
    const [mod, k] = ds.state.split('.'), id = moduleEntity(store.scene, p.output, mod).id, st = { ...store.scene.entities[id].state };
    st[k] = k === 'wifi' ? (val ? 'gnu6-lab' : null) : k === 'volume' ? +val : val;
    store.dispatch({ type: 'entity.set', id, patch: { state: st } });
    for (const e of Object.values(store.scene.entities)) if (e.kind === 'envelope') viewOf(e.output)?.renderEnvelope(e);
  } else if (ds.wm) { wm.cfg[ds.wm] = optionValue(ds.wm, val, WM_CFG0); saveWm(); }
  else if (ds.rule) {
    // r<i>.<field>: a rule's field, in its own type; a rule that would not
    // check is not applied
    const [, i, f] = ds.rule.match(/^r(\d+)\.(\w+)$/), r = { ...wm.rules[+i] };
    r[f] = f === 'ws' ? (val === '' ? undefined : val === 'special' ? 'special' : +val) : (f === 'w' || f === 'h') ? +val : (val === true || val === 'true');
    if (f === 'float' && !r.float) { r.pin = false; }
    if (f === 'ws' && r.ws === undefined) r.silent = false;
    const next = wm.rules.map((x, k) => k === +i ? r : x);
    if (!rulesErrors(next).length) { wm.rules.splice(0, wm.rules.length, ...next); saveWm(); }
  }
  else if (ds.shape) SHAPE[ds.shape] = +val;
  if (repaint) repaintPanels();
}
// Mouvements (the v2's): mot<i>.<field> tunes the i-th contract listed
// there (the layout motion has its own row); the operator's values lie over
// the declared contract and a value that would break it is refused whole
// by resolveContract
const tunableContracts = () => flightContracts(motion);
function tuneContract(id, val) {
  const [, i, f] = id.match(/^mot(\d+)\.(dur|path|turn)$/) || [];
  const c = tunableContracts()[+i];
  if (!c) return;
  const key = `${c.from}->${c.to}`, o = { ...(prefs.motion[key] || {}), [f]: f === 'dur' ? +val : val };
  if (f === 'path' && val === 'arc' && !c.arc && o.arc == null) o.arc = 36;
  prefs.motion = { ...prefs.motion, [key]: o };
  savePrefs();
}
// a range acts as it moves: its value is shown, its change applied
document.getElementById('holder').addEventListener('input', ev => {
  const n = ev.target;
  // a colour (the focus frame) acts as it is picked
  if (n.type === 'color' && n.dataset.pref && n.closest('.panel')) { if (/^#[0-9a-f]{6}$/i.test(n.value)) { prefs[n.dataset.pref] = n.value; paintMatter(); savePrefs(); } return; }
  if (n.type !== 'range' || !n.closest('.panel')) return;
  const unit = n.dataset.unit || '';
  n.nextElementSibling.textContent = n.value + unit;
  n.setAttribute('aria-valuetext', n.value + unit);
  const p = store.scene.entities[n.closest('.panel').dataset.entity];
  if (n.dataset.pref) { prefs[n.dataset.pref] = +n.value; if (n.dataset.pref in SHAPE_PREFS) applyShape(); if (n.dataset.pref === 'stashCap') syncStash(); if (MATTER_PREFS.includes(n.dataset.pref)) paintMatter(); if (n.dataset.pref === 'barThick' || n.dataset.pref === 'cardSize' || n.dataset.pref === 'frame' || n.dataset.pref === 'deckPad') syncFrames(); savePrefs(); }
  else if (n.dataset.shape) SHAPE[n.dataset.shape] = +n.value;
  else if (n.dataset.state || n.dataset.wm || n.dataset.rule || n.dataset.mot) setting(p, n.dataset, n.value, false);
});
// a range of the wm or a rule changes the lines written: drawn again once it rests
document.getElementById('holder').addEventListener('change', ev => {
  if (ev.target.type === 'range' && ev.target.closest('.panel') && (ev.target.dataset.wm || ev.target.dataset.rule)) repaintPanels();
});

// ---- actions: the wm changes, the stash entity repaints, a contract flies ----
const faceOfCard = (v, id) => { const n = v.nodes.get(id); return [`<div class="card fc" style="--app:${n.style.getPropertyValue('--app')}">${n.innerHTML}</div>`, n.offsetWidth, n.offsetHeight]; };
const faceOfWindow = (wid, r) => [`<div class="win fw" style="--app:${getComputedStyle(document.documentElement).getPropertyValue('--primary')}"><div class="tb"><span class="dot"></span><span class="tt">${appName(wm.windows[wid].app)}</span></div></div>`, Math.max(1, r.w), Math.max(1, r.h)];
// The cache's piles (8q, Q-15): « Un paquet » or « Une pile par app ». The
// cache is one for all and lives on one output's Deck (its home). A change of
// the set of piles is a topology (stash.piles); a count or a top, a paint.
const stashHome = () => Object.values(store.scene.entities).find(e => e.kind === 'stash')?.output;
const currentPiles = () => stashPiles(stashList(wm).map(id => ({ id, app: wm.windows[id].app })), prefs.stashForm, prefs.stashCap);
// the pile an app's window folds into (or is in), on the home Deck
function stashFor(app) {
  const out = stashHome();
  return out ? pileId(out, pileFor(currentPiles(), app).key) : null;
}
function syncStash() {
  const out = stashHome();
  if (!out) return;
  const piles = currentPiles().map(p => ({
    id: pileId(out, p.key), title: p.key === 'all' ? null : p.key === '+' ? 'Autres' : frName(p.key),
    state: { count: p.count, top: p.top, ...(p.key === 'all' ? {} : { pile: p.key }), apps: p.ids.map(id => wm.windows[id].app) },
  }));
  const have = Object.values(store.scene.entities).filter(e => e.kind === 'stash' && e.output === out).sort((a, b) => (a.order ?? 0) - (b.order ?? 0)).map(e => e.id);
  if (have.join() !== piles.map(p => p.id).join()) { apply([{ type: 'stash.piles', output: out, piles }]); return; }
  for (const p of piles) {
    const e = store.scene.entities[p.id];
    if (JSON.stringify(e.state) !== JSON.stringify(p.state) || (e.title ?? null) !== p.title) store.dispatch({ type: 'entity.set', id: p.id, patch: { state: p.state, title: p.title } });
  }
}
// the cache's cards are its piles, in order, with their counts (8q)
function stashErrors() {
  const out = stashHome();
  if (!out) return [];
  const want = currentPiles(), have = Object.values(store.scene.entities).filter(e => e.kind === 'stash' && e.output === out).sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
  if (have.map(e => e.id).join() !== want.map(p => pileId(out, p.key)).join()) return [`piles ${have.map(e => e.id).join()} ≠ ${want.map(p => pileId(out, p.key)).join()}`];
  return want.flatMap((p, k) => have[k].state?.count === p.count && (have[k].state?.top ?? null) === p.top ? [] : [`${have[k].id}: ${have[k].state?.count} ≠ ${p.count}`]);
}
// A card's mode (8q, the v2's J1): join (the default) or launch. It belongs
// to the app: every card of the app carries it (a paint).
const cardMode = app => Object.values(store.scene.entities).find(e => e.kind === 'card' && e.app === app && e.state?.mode)?.state.mode || 'join';
function setCardMode(app, mode) {
  for (const e of Object.values(store.scene.entities)) if (e.kind === 'card' && e.app === app) store.dispatch({ type: 'entity.set', id: e.id, patch: { state: { ...(e.state || {}), mode } } });
}
// A click on a card (J1): launch makes a new window; join takes the app's
// window on this workspace, else its latest anywhere, else one from the cache
// (drawn here), else a new one; on an app already focused, its next window.
// The hand knows nothing of what runs: this is read from the wm at the click.
function joinTarget(app, ws) {
  const live = wm.history.map(id => wm.windows[id]).filter(w => w && w.app === app && w.ws !== 'stash');
  for (const w of Object.values(wm.windows)) if (w.app === app && w.ws !== 'stash' && !live.includes(w)) live.push(w);
  if (live.length) {
    const cur = wm.focus && wm.windows[wm.focus]?.app === app;
    const here = live.filter(w => w.ws === ws);
    return { kind: 'window', id: (cur && live.length > 1 ? live[live.length - 1] : here[0] || live[0]).id };
  }
  const st = stashList(wm).filter(id => wm.windows[id].app === app);
  return st.length ? { kind: 'cache', id: st.at(-1) } : null;
}
function act(hostId, action) {
  const host = store.scene.entities[hostId];
  if (!host) return;
  const v = viewOf(host.output), out = store.scene.outputs[host.output], ws = out.ws.active;
  // a card armed in this same tick has no node yet: project the scene first
  v.topology();
  // a row of the modules' menu plays its module (Q-33)
  if (host.kind === 'modmenu') { const m = store.scene.entities[action.slice(4)]; if (action.startsWith('mod.') && m) deckModuleClick(m, host.id); return; }
  if (host.kind === 'card') {
    if (action === 'disarm') { apply([{ type: 'hand.disarm', id: host.id }]); notify(host.macro ? { icon: 'joker', title: host.label, body: host.scope === 'local' ? 'Désarmée sur cet écran' : 'Désarmée partout' } : { app: host.app, title: frName(host.app), body: host.scope === 'local' ? 'Désarmée sur cet écran' : 'Désarmée partout' }); return; }
    // a joker plays its macro (a click, « Jouer ») or opens it in Contrôles (8o, O8)
    if (host.macro) { if (action === 'editmacro') editMacro(host); else if (action === 'play' || action === 'open' || action === 'new') runMacro(host.macro); return; }
    const mine = Object.values(wm.windows).filter(w => w.app === host.app && w.ws === ws);
    if (action === 'pin') { store.dispatch({ type: 'entity.set', id: host.id, patch: { state: { ...(host.state || {}), pinned: !host.state?.pinned } } }); return; }
    if (action === 'stash') {
      const w = mine.find(x => x.id === wm.focus) || mine[0];
      if (!w) return;
      const from = v.winRect(w.id);
      stashWindow(wm, w.id);
      syncStash();
      // the stash is one for all and lives on one output's Deck: from another
      // output the fold is played where the stash is, from the window's place
      // in that output's frame (it enters by the edge they share)
      const pile = stashFor(w.app), sv = viewOf(store.scene.entities[pile]?.output);
      if (from && sv) {
        const a = store.scene.outputs[v.id].rect, b = store.scene.outputs[sv.id].rect;
        const src = { ...from, x: from.x + a.x - b.x, y: from.y + a.y - b.y };
        sv.topology();
        sv.flights.play(w.id, 'desktop.window', 'deck.stash.card', {
          source: src, target: () => sv.cardRect(pile), faces: [faceOfWindow(w.id, from), faceOfCard(sv, pile)],
          entity: w.id, output: sv.id,
        });
      }
      return;
    }
    // the Réglages card opens its panel (the shell's Settings surface), not a window
    if (action === 'open' && host.app === 'settings') { openSettings(host.id); return; }
    // open follows the card's mode (join or launch; Shift launches); new: always a new window
    const join = action === 'open' && cardMode(host.app) === 'join' && joinTarget(host.app, ws);
    if (join?.kind === 'window') {
      const w = wm.windows[join.id];
      // a window on another workspace or output: the wm goes there (no flight)
      focusWindow(wm, join.id);
      const o = Object.values(store.scene.outputs).find(x => x.ws.active === w.ws);
      if (w.ws !== ws && !o && typeof w.ws === 'number') { const cur = store.scene.outputs[host.output].ws; apply([{ type: 'output.set', id: host.output, patch: { ws: { ...cur, previous: cur.active, active: w.ws } } }]); }
      saveLayout();
      return;
    }
    if (join?.kind === 'cache') { drawFromCache(join.id, v, ws); return; }
    v.startRetile('deck.hand.card');
    const id = openWindow(wm, host.app, { ws });
    focusWindow(wm, id);
    const from = v.cardRect(host.id);
    v.flights.play(id, 'deck.hand.card', 'desktop.window', {
      source: from, target: () => v.winRect(id), faces: [faceOfCard(v, host.id), faceOfWindow(id, v.winRect(id) || { w: 800, h: 500 })],
      hide: on => on ? v.hidden.add(id) : v.hidden.delete(id), entity: id, output: v.id,
    });
    return;
  }
  if (host.kind === 'stash' && action.startsWith('draw.')) drawFromCache(action.slice(5), v, ws, host.id);
}
// a window drawn out of the cache onto a workspace of v's output: it flies
// from its pile (read before the draw: the pile may go with its last window)
function drawFromCache(id, v, ws, pile = stashFor(wm.windows[id].app)) {
  const sv = viewOf(store.scene.entities[pile]?.output) || v, from = sv.cardRect(pile), face = faceOfCard(sv, pile);
  const b = store.scene.outputs[sv.id].rect, a = store.scene.outputs[v.id].rect;
  v.startRetile('deck.stash.card');
  drawWindow(wm, id, ws);
  syncStash();
  v.flights.play(id, 'deck.stash.card', 'desktop.window', {
    source: from && { ...from, x: from.x + b.x - a.x, y: from.y + b.y - a.y }, target: () => v.winRect(id), faces: [face, faceOfWindow(id, v.winRect(id) || { w: 800, h: 500 })],
    hide: on => on ? v.hidden.add(id) : v.hidden.delete(id), entity: id, output: v.id,
  });
  saveLayout();
}

// after a topology change, the views measure what is new (a sheet's content)
function afterTopology() {
  for (const v of views) v.topology();
  for (const v of views) for (const i of v.measure()) store.dispatch(i);
}

let last = performance.now();
function loop(now) {
  const dt = Math.min(64, now - last); last = now;
  for (const v of views) v.frame(dt, motionReduced());
  surfacePolicies(now);
  syncModuleForms();
  syncTray();
  osdFrame(now);
  readout();
  requestAnimationFrame(loop);
}

// ---- the actions this lab runs, by the table's id ----
// A window action works on the focused window, in its output's work area.
function onWin(fn) {
  return () => {
    const id = wm.focus, w = id && wm.windows[id], out = w && outputOfWs(w.ws);
    if (!out) return false;
    fn(id, out, localArea(out));
    saveLayout();
    return true;
  };
}
const toward = (id, out, d) => windowInDirection(viewOf(out).rects, id, d);
// Hyprland's resizeactive: the size changes by the arrow (→ wider, ↓ taller);
// the edge that moves is the one with a neighbour, so the window grows wherever it is
const resizeKey = (dx, dy) => onWin((id, out, A) => {
  const w = wm.windows[id];
  if (w.floating) { w.float = resizeFloat(w.float, { r: true, b: true }, dx, dy); return; }
  const r = viewOf(out).rects[id], slack = 2 * wm.cfg.gapsOut + 1;
  const right = r && r.x + r.w < A.x + A.w - slack, below = r && r.y + r.h < A.y + A.h - slack;
  resizeTiled(wm, id, right ? dx : -dx, below ? dy : -dy, A, { r: !!dx && right, l: !!dx && !right, b: !!dy && below, t: !!dy && !below });
});
function showWs(n) {
  const out = store.scene.outputs[kbOut];
  if (out.ws.active !== n) apply([{ type: 'output.set', id: kbOut, patch: { ws: { ...out.ws, previous: out.ws.active, active: n } } }]);
  return true;
}
// ---- the dictation (8x): a simulated publisher (the lab has no Handy) and
// the shell's states (HANDY-03); the bubble is the views' motion, not the scene's
const dict = { state: 'idle', since: 0, startedOn: null, ticks: 0, timer: 0, done: 0 };
const dictNow = () => ({ face: dictFace(prefs.dictPublisher, dict.state), since: dict.since, startedOn: dict.startedOn,
  text: scriptText(getLang(), dict.ticks), form: prefs.dictBubble, gap: prefs.dictGap });
function dictSet(state) {
  clearInterval(dict.timer); clearTimeout(dict.done);
  dict.state = state;
  // listening: the dictation starts on the pointer's output (or the keyboard's);
  // the publisher's text arrives about once a second, as Handy's does
  if (state === 'recording') {
    dict.since = performance.now(); dict.ticks = 0;
    dict.startedOn = views.find(v => v.pointer)?.id || kbOut;
    dict.timer = setInterval(() => { dict.ticks++; }, 1000);
  }
  // writing out: brief, then back at rest (the bubble closes)
  if (state === 'transcribing') dict.done = setTimeout(() => dictSet('idle'), 900);
}
// a click on the card, the Bar's module or Super+D: the publisher toggles; with
// no publisher, nothing is sent and a notice says why (the shell's receipt)
function dictToggle() {
  if (activation(dictFace(prefs.dictPublisher, dict.state)).refused) {
    notify({ icon: 'microphone', title: 'Dictée', body: 'Aucun éditeur de dictée : Handy n’est pas là (Réglages › Labo le simule).' });
    return false;
  }
  dictSet(nextState(dict.state));
  return true;
}
const DIRS = { l: [-40, 0], r: [40, 0], u: [0, -40], d: [0, 40] };
const LAB = {
  'dictation.toggle': () => dictToggle(),
  'appstack.toggle': () => { const id = toggleAppStack(kbOut); if (id) focusField(id); return true; },
  'settings.open': () => {
    const id = `panel.${kbOut}.settings`, card = `card.${kbOut}.module.settings`;
    if (store.scene.entities[id]) { apply([{ type: 'entity.remove', id }]); focusEntity(card); return true; }
    if (!store.scene.entities[card]) return false;
    openSettings(card);
    focusEntity(`${id}.nav.${lastPage}`);
    return true;
  },
  'notifications.toggle': () => {
    const env = store.scene.entities[`env.${kbOut}`];
    if (env && env.tab === 'notifs') { apply([{ type: 'entity.remove', id: env.id }]); focusEntity(moduleEntity(store.scene, kbOut, 'notifs')?.id); return true; }
    openCentre(kbOut);
    focusEntity(`env.${kbOut}.dnd`);
    return true;
  },
  'notifications.dnd': () => { setPref('dnd', !prefs.dnd); return true; },
  'wm.killactive': onWin((id, out, A) => { const app = wm.windows[id].app; closeWindow(wm, id, A); notify({ app, title: frName(app), body: 'Fenêtre fermée' }); }),
  'wm.togglefloating': onWin((id, out, A) => toggleFloating(wm, id, A)),
  'wm.pin': onWin(id => togglePin(wm, id)),
  'wm.center': onWin((id, out, A) => centerWindow(wm, id, A)),
  'wm.pseudo': onWin((id, out, A) => togglePseudo(wm, id, A)),
  'wm.togglesplit': onWin(id => toggleSplit(wm, id)),
  'wm.swapsplit': onWin(id => swapSplit(wm, id)),
  'wm.focuslast': () => { focusLast(wm); return true; },
  'wm.group.toggle': () => groupKey('toggle'), 'wm.group.next': () => groupKey('next'),
  'wm.group.prev': () => groupKey('prev'), 'wm.group.out': () => groupKey('out'),
  'wm.stash': onWin(id => { stashWindow(wm, id); syncStash(); }),
  'deck.drawLast': () => {
    const list = stashList(wm);
    if (!list.length) return false;
    drawWindow(wm, list.at(-1), store.scene.outputs[kbOut].ws.active);
    syncStash(); saveLayout();
    return true;
  },
  ...Object.fromEntries(Object.entries(DIRS).flatMap(([d, [dx, dy]]) => [
    [`wm.resize.${d}`, resizeKey(dx, dy)],
    [`wm.focus.${d}`, onWin((id, out) => { const t = toward(id, out, d); if (t) focusWindow(wm, t); else shellToward(out, d); })],
    [`wm.move.${d}`, onWin((id, out) => { const t = toward(id, out, d); if (t) swapWindows(wm, id, t); })],
    [`wm.group.into.${d}`, onWin((id, out) => { const t = toward(id, out, d); if (t) moveIntoGroup(wm, id, t); })],
  ])),
  ...Object.fromEntries(Array.from({ length: 10 }, (_, i) => i + 1).flatMap(n => [
    [`wm.ws.${n}`, () => showWs(n)],
    [`wm.movetows.${n}`, onWin(id => moveToWorkspace(wm, id, n, false))],
  ])),
};
// what acts in the lab: the simulated wm and shell actions, and every launch,
// command and macro of the table (8o, O6)
const RUNNABLE = ['launch', 'command', 'macro'];
const labActions = () => new Set([...Object.keys(LAB), ...Object.keys(ctl.reg.actions).filter(id => RUNNABLE.includes(ctl.reg.actions[id].kind))]);

// ---- the table's actions, run (8o, the v2's runAction, runCommand, runMacro) ----
// where: { node, t, r } a card dropped on the desktop (its first window opens
// there), { t } its place for the later steps, or nothing (the keyboard's output)
function runAction(id, where = {}) {
  const a = ctl.reg.actions[id];
  if (!a) return false;
  if (a.kind === 'launch') return launchAction(a.app, where);
  if (a.kind === 'command') return runCommand(id, where);
  if (a.kind === 'macro') return runMacro(id, where);
  return LAB[id] ? LAB[id]() !== false : false;
}
function launchAction(app, where = {}) {
  if (!APPS.some(x => x[0] === app)) return false;
  if (where.node && where.t && where.r) return !!launchApp(app, where.node, where.t, where.r, 'deck.hand.card');
  const ws = where.t?.ws ?? store.scene.outputs[kbOut].ws.active;
  const id = openWindow(wm, app, { ws });
  focusWindow(wm, id); saveLayout();
  return true;
}
// a command: a program the lab knows opens its app; any other is shown, not run
function runCommand(id, where = {}) {
  const a = ctl.reg.actions[id], line = oneLine(a.cmd), bin = line.split(/\s+/)[0];
  const known = Object.fromEntries([...Object.entries(APP_META).map(([app, m]) => [m.exec, app]),
    ...Object.values(ctl.reg.actions).filter(x => x.kind === 'launch').map(x => [oneLine(x.cmd).split(/\s+/)[0], x.app])]);
  if (known[bin]) return launchAction(known[bin], where);
  notify({ icon: 'terminal', title: a.name || id, body: '$ ' + line });
  return true;
}
// a macro: its steps one after the other, 160 ms apart (none in reduced
// motion); dropped at a place, its first window opens there and a workspace
// step is skipped (the place decides); a step the lab does not simulate is
// skipped and said
function runMacro(id, where = {}) {
  const m = ctl.reg.actions[id];
  if (!m || m.kind !== 'macro') return false;
  notify({ icon: 'joker', title: `★ ${m.name}`, body: `${m.steps.length} étapes` });
  const skipped = [];
  let i = 0, first = true;
  const next = () => {
    if (i >= m.steps.length) {
      if (skipped.length) notify({ icon: 'joker', title: `★ ${m.name}`, body: `Pas dans le labo : ${skipped.join(', ')}` });
      return;
    }
    const step = m.steps[i++], a = ctl.reg.actions[step];
    if (a?.kind === 'dispatch' && a.dispatcher === 'workspace' && where.t) { next(); return; }
    let w = {};
    if (a && (a.kind === 'launch' || a.kind === 'command')) { w = first ? where : where.t ? { t: where.t } : {}; first = false; }
    if (!runAction(step, w)) skipped.push(actionLabel(ctl.reg, step, appName));
    if (motionReduced()) next(); else setTimeout(next, 160);
  };
  next();
  return true;
}

// ---- Réglages › Contrôles: record, remove, adopt, release, import ----
// A change that alters the page's length measures the panels again.
function remeasurePanels() {
  apply(Object.values(store.scene.entities).filter(e => e.kind === 'panel').map(e => ({ type: 'entity.set', id: e.id, patch: { size: null } })));
}
function ctlAct(pid, n) {
  const what = n.dataset.ctl, reg = ctl.reg;
  let back = n.dataset.entity;
  if (what === 'record') ctl.rec = { index: +n.dataset.bind, pid, back };
  else if (what === 'add') {
    const action = n.parentElement.querySelector('select')?.value;
    if (!action) return;
    ctl.rec = { index: -1, action, pid, back };
  } else if (what === 'unbind') {
    const b = reg.binds[+n.dataset.bind];
    if (!b) return;
    release(reg, { chord: chordKey(b.mods, b.key) });
    syncCtl('raccourci retiré', true);
    back = reg.binds.length ? `${pid}.k${Math.min(+n.dataset.bind, reg.binds.length - 1)}` : `${pid}.ctlreset`;
  } else if (what === 'adopt' || what === 'release') {
    const row = driftRows(reg, ctl.conf)[+n.dataset.row];
    if (!row) return;
    if (what === 'adopt') adopt(reg, row); else release(reg, row);
    syncCtl(what === 'adopt' ? 'adoption' : 'combinaison cédée', true);
    back = `${pid}.d0.adopt`;
  } else if (what === 'hand') {
    // what a person editing the file by hand might do: a gap changed, a bind added
    let c = ctl.conf;
    const m = c.match(/^general:gaps_in = (\d+)$/m);
    if (m) c = c.replace(m[0], `general:gaps_in = ${+m[1] >= 18 ? 4 : +m[1] + 2}`);
    ctl.conf = c.replace(/^# gnosix:end$/m, 'bind = SUPER, H, exec, htop\n# gnosix:end');
    saveCtl();
    back = `${pid}.blk.import`;
  } else if (what === 'import' || what === 'rewrite') {
    // import: the hand edit enters the table (binds adopted or released,
    // options taken by the wm); rewrite: the table wins. Either way the block
    // is written again, signed, one revision on
    if (what === 'import') {
      const r = importEdits(reg, ctl.conf, wmConfig());
      for (const line of r.options) { const o = optionFromLine(line); if (o) wm.cfg[o[0]] = o[1]; }
    }
    reg.rev = (readBlock(ctl.conf).rev || reg.rev) + 1;
    ctl.conf = writeBlock(reg, ctl.conf, wmConfig());
    saveCtl(); saveWm();
    receipt(what === 'import' ? 'retouche importée' : 'bloc réécrit');
    back = `${pid}.blk.hand`;
  } else if (what === 'mrun' || what === 'crun') { runAction(n.dataset.act); return; }
  else if (what === 'mjoker') {
    // the joker of a macro: in the common hand, or out of every hand (O7)
    const id = n.dataset.act, cards = Object.values(store.scene.entities).filter(e => e.kind === 'card' && e.macro === id);
    if (cards.length) disarmJokers(id);
    else apply([{ type: 'hand.arm', app: 'joker:' + id, label: reg.actions[id].name, scope: 'common', output: store.scene.entities[pid].output }]);
  } else if (what === 'mdel' || what === 'cdel') {
    // gone with its shortcuts, its jokers, and the steps that named it (O9)
    const id = n.dataset.act;
    delete reg.actions[id];
    reg.binds = reg.binds.filter(b => b.action !== id);
    for (const a of Object.values(reg.actions)) if (a.kind === 'macro') a.steps = a.steps.filter(x => x !== id);
    disarmJokers(id);
    reg.rev++; syncCtl(what === 'mdel' ? 'macro supprimée' : 'commande supprimée', true); saveCtl();
    back = what === 'mdel' ? `${pid}.mac.new` : `${pid}.cmd.new`;
  } else if (what === 'mstepdel') {
    reg.actions[n.dataset.act].steps.splice(+n.dataset.step, 1);
    reg.rev++; syncCtl('macro modifiée', true); saveCtl();
    const left = reg.actions[n.dataset.act].steps.length;
    back = left ? `${pid}.mac.${n.dataset.act}.s${Math.min(+n.dataset.step, left - 1)}` : `${pid}.mac.${n.dataset.act}.add`;
  } else if (what === 'mnew' || what === 'cnew') {
    const kind = what === 'mnew' ? 'macro' : 'cmd';
    let k = 1; while (reg.actions[`${kind}.${kind === 'macro' ? 'm' : 'c'}${k}`]) k++;
    const id = `${kind}.${kind === 'macro' ? 'm' : 'c'}${k}`;
    reg.actions[id] = kind === 'macro' ? { kind: 'macro', group: 'macros', name: `Macro ${k}`, icon: 'sparkles', steps: [] }
      : { kind: 'command', group: 'commands', name: `Commande ${k}`, cmd: 'notify-send "Gnosix" "bonjour"' };
    reg.rev++; syncCtl(kind === 'macro' ? 'macro créée' : 'commande créée', true); saveCtl();
    back = `${pid}.${kind === 'macro' ? 'mac' : 'cmd'}.${id}.ctlname`;
  } else if (what === 'reset') ctlReset();
  if (what !== 'record') remeasurePanels();
  repaintPanels();
  const there = id => document.querySelector(`#holder [data-entity="${CSS.escape(id)}"]`);
  focusEntity(there(back) ? back : there(`${pid}.blk.hand`) ? `${pid}.blk.hand` : `${pid}.nav.controls`);
}
// The next chord after a click on a shortcut (or « Enregistrer »): Alt stands
// for Super; a chord the table already holds is refused, one the user's file
// holds is taken and shown in the drift
// the table of origin: a new revision, the block written again; the jokers
// follow (a macro gone takes its jokers, a name comes back)
function ctlReset() {
  const rev = (readBlock(ctl.conf).rev || 1) + 1;
  ctl.reg = defaultRegistry(); ctl.reg.rev = rev;
  ctl.conf = writeBlock(ctl.reg, USER_CONF, wmConfig());
  saveCtl();
  receipt('table d’origine');
  for (const e of Object.values(store.scene.entities)) {
    if (e.kind !== 'card' || !e.macro || !store.scene.entities[e.id]) continue;
    const a = ctl.reg.actions[e.macro];
    if (!a) disarmJokers(e.macro);
    else if (e.label !== a.name) store.dispatch({ type: 'entity.set', id: e.id, patch: { label: a.name } });
  }
}
// every joker of a macro leaves every hand
function disarmJokers(id) {
  let c;
  while ((c = Object.values(store.scene.entities).find(e => e.kind === 'card' && e.macro === id))) apply([{ type: 'hand.disarm', id: c.id }]);
}
// a field of Contrôles changed (a name, a command line) or a step was added:
// the table takes it, a new revision, the block written again when its lines change
function ctlField(n) {
  const reg = ctl.reg, pid = n.closest('.panel')?.dataset.entity;
  let back = n.dataset.entity;
  if (n.dataset.ctlname) {
    const a = reg.actions[n.dataset.ctlname], v = n.value.trim();
    if (!a || !v || a.name === v) { n.value = a?.name ?? ''; return; }
    a.name = v;
    // a renamed macro renames its jokers (a paint)
    for (const e of Object.values(store.scene.entities)) if (e.kind === 'card' && e.macro === n.dataset.ctlname) store.dispatch({ type: 'entity.set', id: e.id, patch: { label: v } });
  } else if (n.dataset.ctlcmd) {
    const a = reg.actions[n.dataset.ctlcmd], v = oneLine(n.value);
    if (!a || !v || a.cmd === v) { n.value = a?.cmd ?? ''; return; }
    a.cmd = v;
  } else if (n.dataset.ctlstep) {
    if (!n.value || !reg.actions[n.value] || reg.actions[n.value].kind === 'macro') return;
    reg.actions[n.dataset.ctlstep].steps.push(n.value);
    back = `${pid}.mac.${n.dataset.ctlstep}.s${reg.actions[n.dataset.ctlstep].steps.length - 1}`;
  } else return;
  reg.rev++; syncCtl(n.dataset.ctlcmd ? 'commande modifiée' : 'macro modifiée', true); saveCtl();
  remeasurePanels(); repaintPanels();
  focusEntity(document.querySelector(`#holder [data-entity="${CSS.escape(back)}"]`) ? back : `${pid}.nav.controls`);
}
// the table's search filters as it is typed (a paint: no page drawn again)
document.getElementById('holder').addEventListener('input', ev => {
  const n = ev.target;
  if (n.dataset?.ctlfilter === undefined || !n.closest('.panel')) return;
  ctl.filter = n.value;
  filterTable(n.closest('.setpage'));
});
document.getElementById('holder').addEventListener('change', ev => {
  const n = ev.target;
  if (n.closest?.('.panel') && (n.dataset.ctlname || n.dataset.ctlcmd || n.dataset.ctlstep)) ctlField(n);
});
// a joker's « Modifier la macro… »: Réglages › Contrôles, on its name
function editMacro(card) {
  const sc = Object.values(store.scene.entities).find(e => (e.kind === 'deckmodule' || e.kind === 'module') && e.module === 'settings' && e.output === card.output);
  if (!sc) return;
  lastPage = 'controls';
  const pid = openSettings(sc.id);
  if (store.scene.entities[pid].page !== 'controls') store.dispatch({ type: 'entity.set', id: pid, patch: { page: 'controls' } });
  repaintPanels();
  const field = `${pid}.mac.${card.macro}.ctlname`;
  focusEntity(field);
  // the page is long: the macro is brought into view once the panel has its size
  requestAnimationFrame(() => requestAnimationFrame(() => document.querySelector(`#holder [data-entity="${CSS.escape(field)}"]`)?.scrollIntoView({ block: 'center' })));
}
function recordKey(ev) {
  ev.preventDefault();
  const rec = ctl.rec, reg = ctl.reg;
  const done = () => { ctl.rec = null; remeasurePanels(); repaintPanels(); const id = rec.index >= 0 ? `${rec.pid}.k${rec.index}` : `${rec.pid}.k${reg.binds.length - 1}`; focusEntity(document.querySelector(`#holder [data-entity="${CSS.escape(id)}"]`) ? id : rec.back); };
  if (ev.key === 'Escape') { ctl.rec = null; repaintPanels(); focusEntity(rec.back); return; }
  if (MOD_KEYS.includes(ev.key)) return;
  const ch = chordOfEvent(ev, prefs.labMod, latch);
  if (!ch) return;
  if (latch) setLatch(false);
  if (!ch.mods.includes('SUPER')) { rec.note = MOD_NOTE[prefs.labMod]; repaintPanels(); return; }
  const b = rec.index >= 0 ? reg.binds[rec.index] : null;
  const taken = conflictsFor(reg, parseBinds(ctl.conf), ch.mods, ch.key, b);
  const mine = taken.find(c => c.by === 'gnosix');
  if (mine) { rec.note = `${chordLabel(ch.mods, ch.key)} : déjà pris par ${actionLabel(reg, mine.action, appName)}.`; repaintPanels(); return; }
  if (b) Object.assign(b, { mods: ch.mods, key: ch.key });
  else reg.binds.push({ mods: ch.mods, key: ch.key, action: rec.action, origin: 'owned' });
  syncCtl('raccourci enregistré', true);
  if (taken.length) notify({ icon: 'keyboard', title: chordLabel(ch.mods, ch.key), body: 'Aussi dans votre hyprland.conf : voir les écarts.' });
  done();
}

// ---- the lab's sidebar (8s, Q-06 C): its checks and its presets, beside
// the stage and never over an output; the settings live in their pages ----
const escH = t => String(t).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const labDefaults = () => ({ prefs: PREF0, wm: WM_LAB0, rails: Object.fromEntries(Object.keys(store.scene.outputs).map(o => [o, OUTPUT_SPECS[o].rail])) });
function labState() {
  return {
    prefs: tunables(prefs),
    wm: Object.fromEntries(WM_OPTIONS.map(([k]) => [k, wm.cfg[k]])),
    rails: Object.fromEntries(Object.entries(store.scene.outputs).map(([o, x]) => [o, x.rail])),
  };
}
function renderSide() {
  const open = document.getElementById('checks')?.open ?? true;
  document.getElementById('side').innerHTML = tr(`<details id="checks"${open ? ' open' : ''}><summary><span>Vérifications</span><span class="cs"></span></summary><div class="chks" role="list"></div></details>`
    + `<section class="pre" aria-labelledby="pre-h"><h2 id="pre-h">Préréglages</h2><div class="presets">${PRESETS.map(p => `<button type="button" class="preset" data-preset="${p.id}" aria-pressed="false" aria-labelledby="pre-${p.id}-n" aria-describedby="pre-${p.id}-h"><b id="pre-${p.id}-n">${p.name}</b><small id="pre-${p.id}-h">${p.hint}</small></button>`).join('')}</div>`
    + `<p class="note">Un préréglage garde la langue, le mouvement réduit, le Super du labo, les tracés, « Ne pas déranger » et vos listes. Les réglages vivent dans leurs pages.</p></section>`
    + `<p class="note keys"><kbd>F6</kbd> passe du shell à ce panneau, et retour.</p>`);
  checksHTML = '';
  markPreset(); renderChecks();
}
function markPreset() {
  const side = document.getElementById('side');
  if (!side || !side.firstChild) return; // drawn at the end of start-up
  const on = matchPreset(labState(), labDefaults());
  for (const b of side.querySelectorAll('[data-preset]')) b.setAttribute('aria-pressed', String(b.dataset.preset === on));
}
// the rows of decklab.checks(), the ones the QA reads; a paint, at most
// twice a second and only open (the v2's)
function renderChecks() {
  const d = document.getElementById('checks');
  if (!d || !d.open || !window.decklab) return;
  const rows = window.decklab.checks(), bad = rows.filter(r => r.errors.length).length;
  const html = rows.map(r => `<div class="chk ${r.errors.length ? 'bad' : 'ok'}" role="listitem">${r.errors.length ? icon('x') : icon('check')}<span>${escH(tr(r.name))}</span>${r.errors.length ? `<small>${escH(r.errors[0])}</small>` : ''}</div>`).join('');
  const sum = tr(bad ? `${bad} en défaut` : 'tout va bien');
  if (d.querySelector('.cs').textContent !== sum) d.querySelector('.cs').textContent = sum;
  if (html !== checksHTML) { checksHTML = html; d.querySelector('.chks').innerHTML = html; }
}
setInterval(renderChecks, 500);
// a preset or a reset: every setting at once, in one pass; the language,
// the reduced motion, « Ne pas déranger » and the user's lists stay (Q-17)
function applyLabState(st) {
  if (!st || gesture()) return false;
  for (const [k, v] of Object.entries(st.prefs)) prefs[k] = JSON.parse(JSON.stringify(v));
  for (const [k] of WM_OPTIONS) wm.cfg[k] = st.wm[k];
  const rails = Object.entries(st.rails).filter(([o, r]) => store.scene.outputs[o] && store.scene.outputs[o].rail !== r);
  if (rails.length) apply(rails.map(([id, rail]) => ({ type: 'output.set', id, patch: { rail } })));
  saveWm(); syncStash(); toastsFollow();
  applyPrefs(); savePrefs(); readout();
  return true;
}
const applyPreset = id => applyLabState(presetState(id, labDefaults()));
document.getElementById('side').addEventListener('click', ev => {
  const b = ev.target.closest('[data-preset]');
  if (b) applyPreset(b.dataset.preset);
});
// the settings as JSON (Réglages › Labo, the v2's « Copier »)
const labJSON = () => labJSONOf(prefs, wm, store.scene);

function readout() {
  const ro = document.getElementById('ro');
  const avg = v => v.profileMs.length ? v.profileMs.reduce((a, b) => a + b, 0) / v.profileMs.length : 0;
  ro.textContent = tr(`rév. ${store.revision} · topologie ${store.topologyRevision} · violations ${store.violations.length} · forme ${views.map(v => `${v.id} ${avg(v).toFixed(2)} ms`).join(' / ')}`);
}

window.decklab = {
  tokens: TOKENS,
  dictation: () => ({ ...dictNow(), state: dict.state }), dictToggle, dictTick: n => { dict.ticks += n; },
  moduleDrop: (id, to, at) => { const e = store.scene.entities[id]; if (!e) return false; apply([(to === 'bar') === (e.kind === 'module') ? { type: 'module.place', id, at } : { type: 'module.convert', id, to, at }]); saveModules(); clock(); return true; },
  modulesKept: () => keptModules(),
  store, wm, views,
  scene: () => store.scene,
  layout: () => exportLayout(wm),
  profileMs: () => Object.fromEntries(views.map(v => [v.id, { avg: v.profileMs.reduce((a, b) => a + b, 0) / Math.max(1, v.profileMs.length), max: Math.max(0, ...v.profileMs) }])),
  checks: () => [
    { name: 'scène cohérente', errors: sceneErrors(store.scene) },
    { name: 'aucune transaction mal classée', errors: store.violations.map(x => `${x.type} déclaré ${x.cls}`) },
    ...modelChecks().slice(2),
    ...views.flatMap(v => v.checks()),
  ],
  // the shell's open defect, measured here: n title changes and focus moves
  titleBench(n = 1000) {
    const before = store.topologyRevision, t0 = performance.now();
    for (let i = 0; i < n; i++) {
      store.dispatch({ type: 'entity.set', id: 'card.main.1', patch: { title: 'Fichiers — ' + i } });
      store.dispatch({ type: 'focus.set', id: i % 2 ? 'card.main.1' : 'card.main.2' });
    }
    return { revisions: store.topologyRevision - before, ms: performance.now() - t0 };
  },
  hover(outputId, u) { const v = views.find(x => x.id === outputId); v.hover = u; },
  keyboard: () => ({ output: kbOut, ...kb[kbOut] }),
  focusBy: () => focusBy,
  closeWindow: id => { closeWindow(wm, id); syncStash(); saveLayout(); },
  setOutput, setScreen2,
  modelChecks, controls: () => ctl, ctlSync: syncCtl, notify, notices: () => notices, openCentre,
  openSheet, act, prefs, setPref, ctlReset, openSettings, toggleAppStack, setLang: applyLang, apps: () => APPS.map(([id, name]) => ({ id, name })), shape: SHAPE,
  barShow: id => viewOf(id).barShow,
  presets: () => PRESETS.map(p => p.id), applyPreset, applyLabState, labState, preset: () => matchPreset(labState(), labDefaults()), labJSON, motionReduced,
  flights: () => views.flatMap(v => [...v.flights.live.values()].map(F => ({ output: v.id, key: F.key, ...F.flight.last }))),
};

// The checks that need no frame: the scene, the transactions, the wm's
// invariants (in the main output's work area), the hand (J10), and a focus
// that is somewhere real. Cheap enough to run after every step of a fuzz.
function modelChecks() {
  const ae = document.activeElement, inHolder = ae && ae !== document.body && document.getElementById('holder').contains(ae);
  const lost = inHolder && (!ae.isConnected || ae.closest('[inert]') || !(ae.offsetWidth || ae.offsetHeight)) ? [`${ae.dataset?.entity || ae.className}: focus on a node that cannot be seen`] : [];
  return [
    { name: 'scène cohérente', errors: sceneErrors(store.scene) },
    { name: 'aucune transaction mal classée', errors: store.violations.map(x => `${x.type} déclaré ${x.cls}`) },
    { name: 'wm cohérent', errors: checkInvariants(wm, localArea('main')) },
    { name: 'main commune et cartes locales (J10)', errors: handErrors(store.scene) },
    { name: 'modules : une fois chacun, dans la Bar ou le Deck', errors: moduleErrors(store.scene) },
    { name: 'notifications cohérentes', errors: notifErrors() },
    { name: 'cache : ses piles suivent sa forme (8q)', errors: stashErrors() },
    { name: 'table des raccourcis cohérente', errors: [...registryErrors(ctl.reg), ...(readBlock(ctl.conf).found ? [] : ['the block is gone'])] },
    { name: 'le focus est quelque part de réel', errors: lost },
  ];
}

function notifErrors() {
  const e = noticeErrors(notices);
  for (const t of Object.values(store.scene.entities).filter(x => x.kind === 'toast')) {
    if (!notices.list.some(n => n.id === t.notice)) e.push(`${t.id}: its notice is gone`);
    const n = noticeById(notices, t.notice);
    if (n && !toastable(prefs, n)) e.push(`${t.id}: a toast that may not show (rule, « Ne pas déranger »)`);
  }
  for (const m of Object.values(store.scene.entities).filter(x => (x.kind === 'module' || x.kind === 'deckmodule') && x.module === 'notifs'))
    if (m.state?.count !== notices.list.length) e.push(`${m.id}: count ${m.state?.count}, list ${notices.list.length}`);
  return e;
}

// the layout is saved when it changes, so a reload finds it (the v2's memory)
syncStash();
let savedLayout = JSON.stringify(exportLayout(wm));
function saveLayout() {
  const now = JSON.stringify(exportLayout(wm));
  if (now === savedLayout) return;
  savedLayout = now;
  try { localStorage.setItem(LAYOUT_KEY, now); } catch (e) {}
}
setInterval(saveLayout, 400);
addEventListener('beforeunload', saveLayout);

// build every view before the first measure: the clock's size must be known
// at load, not discovered a second later
applyPrefs();
notify({ app: 'chat', title: '#gnosix', body: 'Bienvenue dans le labo.' }, { toast: false });
renderSide();
paintSuper();
fit();
clock(); setInterval(clock, 1000);
requestAnimationFrame(loop);
