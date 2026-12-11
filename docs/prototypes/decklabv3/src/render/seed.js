// The lab's starting desktop: one output (Q-05 A), its Bar, its Deck, windows
// on their workspaces; the portrait output on the right (v2's default) is
// switched on from the Réglages.
import { openWindow, focusWindow } from '../wm/wm.js';
import { icon } from '../icons.js';
import { TOKENS } from './tokens.js';
import { tr } from './i18n.js';

export const APPS = [
  ['files', 'Fichiers', TOKENS['app-files'], () => icon('folder')], ['terminal', 'Terminal', TOKENS['app-terminal'], () => icon('terminal-2')],
  ['code', 'Code', TOKENS['app-code'], () => icon('code')], ['browser', 'Navigateur', TOKENS['app-browser'], () => icon('world')],
  ['music', 'Musique', TOKENS['app-music'], () => icon('music')], ['chat', 'Discussion', TOKENS['app-chat'], () => icon('message-circle')],
  ['settings', 'Réglages', TOKENS['app-settings'], () => icon('settings')], ['photos', 'Photos', TOKENS['app-photos'], () => icon('photo')],
  ['notes', 'Notes', TOKENS['app-notes'], () => icon('note')], ['mail', 'Courrier', TOKENS['app-mail'], () => icon('mail')],
  ['calc', 'Calculatrice', TOKENS['app-calc'], () => icon('calculator')], ['appstack', 'Applications', TOKENS['app-appstack'], () => icon('apps')],
];
// The AppStack's catalogue (8n): the apps it offers (not the module apps),
// each in one of v2's four suits, with the fields the search modes read
// (the shell's: generic name, keywords, description, command, window class,
// terminal). Sample data: nothing is read from the machine.
export const CATEGORIES = [['internet', 'Internet', '♦'], ['dev', 'Développement', '♠'], ['media', 'Multimédia', '♥'], ['system', 'Système', '♣']];
export const APP_META = {
  files: { cat: 'system', generic: 'Gestionnaire de fichiers', keywords: ['dossier', 'explorateur', 'folder'], description: 'Parcourir et ranger les fichiers', exec: 'nautilus', wmclass: 'org.gnome.Nautilus' },
  terminal: { cat: 'dev', generic: 'Émulateur de terminal', keywords: ['console', 'shell', 'ligne de commande'], description: 'Un shell dans une fenêtre', exec: 'foot', wmclass: 'foot', terminal: true },
  code: { cat: 'dev', generic: 'Éditeur de code', keywords: ['programmation', 'ide', 'texte'], description: 'Écrire et déboguer du code', exec: 'code', wmclass: 'Code' },
  browser: { cat: 'internet', generic: 'Navigateur web', keywords: ['web', 'internet', 'firefox'], description: 'Parcourir le web', exec: 'firefox', wmclass: 'firefox' },
  music: { cat: 'media', generic: 'Lecteur de musique', keywords: ['audio', 'son', 'playlist'], description: 'Écouter sa musique', exec: 'spotify', wmclass: 'Spotify' },
  chat: { cat: 'internet', generic: 'Messagerie', keywords: ['discussion', 'messages', 'voix'], description: 'Discuter en texte et en voix', exec: 'discord', wmclass: 'discord' },
  photos: { cat: 'media', generic: 'Visionneuse de photos', keywords: ['images', 'galerie', 'album'], description: 'Voir et trier ses photos', exec: 'shotwell', wmclass: 'Shotwell' },
  notes: { cat: 'system', generic: 'Prise de notes', keywords: ['texte', 'mémo', 'brouillon'], description: 'Noter vite', exec: 'gnome-text-editor', wmclass: 'org.gnome.TextEditor' },
  mail: { cat: 'internet', generic: 'Client de courrier', keywords: ['email', 'messages', 'boîte'], description: 'Lire et écrire son courrier', exec: 'thunderbird', wmclass: 'thunderbird' },
  calc: { cat: 'system', generic: 'Calculatrice', keywords: ['calcul', 'math', 'nombres'], description: 'Calculer', exec: 'gnome-calculator', wmclass: 'org.gnome.Calculator' },
};
export const catalogApps = () => APPS.filter(([id]) => APP_META[id]).map(([id]) => id);
export const appIcon = app => (APPS.find(a => a[0] === app)?.[3] || (() => isJoker(app) ? icon('joker') : icon('app-window')))();
// The v2's jokers (8o, Q-16): a macro's card in the hand, keyed `joker:<macro>`
// (J10 holds for it as for an app). Its face is its macro's icon, on the v2's pink.
export const isJoker = key => typeof key === 'string' && key.startsWith('joker:');
export const MACRO_ICONS = { target: () => icon('target'), sun: () => icon('sun'), sparkles: () => icon('sparkles'), joker: () => icon('joker') };
export const macroIcon = name => (MACRO_ICONS[name] || MACRO_ICONS.joker)();
// the Bar's modules: the Gnosix cube on the Session button
export const MODULE_ICONS = { dictation: () => icon('microphone'), session: () => icon('cube'), workspaces: () => icon('layout-grid'), status: () => icon('wifi'), settings: () => icon('settings'), appstack: () => icon('apps') };
// a module's face as a Deck card (8j: any module may sit in the Deck)
export const MODULE_FACES = { dictation: () => icon('microphone'), session: () => icon('cube'), workspaces: () => icon('layout-grid'), clock: () => icon('clock'), status: () => icon('adjustments'), notifs: () => icon('bell') };
export const appColor = app => isJoker(app) ? TOKENS['app-joker'] : (APPS.find(a => a[0] === app) || [, , TOKENS['ink-2']])[2];
export const appName = app => tr((APPS.find(a => a[0] === app) || [, app])[1]);

const MODULES = [['session', 'Session'], ['workspaces', 'Espaces de travail'], ['clock', 'Horloge'], ['status', 'État du système'], ['notifs', 'Notifications']];

// The outputs the lab knows. Only `main` starts on (Q-05 A): the second
// output is switched on in Réglages › Affichage, as a monitor is plugged in;
// its form and side are settings (8z), this rectangle the portrait's at right.
export const OUTPUT_SPECS = {
  main: { id: 'main', desc: 'Moniteur principal', rect: { x: 0, y: 0, w: 1920, h: 1080 }, rail: 'left', ws: 1 },
  side: { id: 'side', desc: 'Moniteur portrait', rect: { x: 1968, y: -420, w: 1080, h: 1920 }, rail: 'right', ws: 2 },
};
// J10: the common hand shows on every output; a card may also belong to one
// output only (Photos is local to the portrait screen in this lab)
const COMMON = ['files', 'terminal', 'code', 'browser', 'music', 'chat', 'joker:macro.focus-mode'];
// the jokers' names at seed time (the table's names; a renamed macro renames its cards)
const JOKER_LABELS = { 'macro.focus-mode': 'Mode focus' };
const LOCAL = { side: ['photos'] };

// One output with its Bar, its modules, its Deck, its hand (the common apps
// given, in their order, then its local ones) and its module cards.
function seedOutput(d, out, common, labels = {}, spec = {}) {
  d({ type: 'output.add', output: { ...OUTPUT_SPECS[out], ...spec } });
  d({ type: 'entity.add', entity: { id: `bar.${out}`, kind: 'bar', output: out, reserves: true, label: 'Bar' } });
  MODULES.forEach(([m, label], i) => d({ type: 'entity.add', entity: { id: `mod.${out}.${m}`, kind: 'module', output: out, within: `bar.${out}`, module: m, label, order: i,
    ...(m === 'status' ? { state: { wifi: 'gnu6-lab', bt: true, volume: 62, power: 'secteur' } } : m === 'notifs' ? { state: { count: 0, dnd: false } } : {}) } }));
  d({ type: 'entity.add', entity: { id: `deck.${out}`, kind: 'deck', output: out, edge: 'bottom', label: 'Deck' } });
  const apps = [...common, ...(LOCAL[out] || [])];
  let n = 0;
  apps.forEach((app, i) => {
    const macro = isJoker(app) ? app.slice(6) : null;
    d({ type: 'entity.add', entity: { id: macro ? `card.${out}.${macro}` : `card.${out}.${++n}`, kind: 'card', output: out, within: `deck.${out}`, app, order: i,
      label: macro ? labels[app] || JOKER_LABELS[macro] || macro : appName(app), scope: common.includes(app) ? 'common' : 'local', ...(macro ? { macro } : {}) } });
  });
  // the Deck's module cards, as in the shell (DECK-MOD-01A/B): they sit at the
  // end of the row, open their surface on a click, and are never armed cards
  // the microphone first, as in the shell (Dictée, Réglages, Applications, 8x)
  d({ type: 'entity.add', entity: { id: `card.${out}.module.dictation`, kind: 'deckmodule', output: out, within: `deck.${out}`, module: 'dictation', order: 90, label: 'Dictée' } });
  d({ type: 'entity.add', entity: { id: `card.${out}.module.settings`, kind: 'deckmodule', output: out, within: `deck.${out}`, app: 'settings', module: 'settings', order: 91, label: 'Réglages' } });
  d({ type: 'entity.add', entity: { id: `card.${out}.module.apps`, kind: 'deckmodule', output: out, within: `deck.${out}`, app: 'appstack', module: 'appstack', order: 92, label: 'Applications' } });
}
const dispatcher = store => intent => { const r = store.dispatch(intent); if (!r.ok) throw new Error(r.errors.join('; ')); };

// specs: an output's own rectangle and name (8z: the second screen's form)
export function seed(store, wm, { outputs = ['main'], specs = {} } = {}) {
  const d = dispatcher(store);
  for (const out of ['main', ...outputs.filter(o => o !== 'main' && OUTPUT_SPECS[o])]) seedOutput(d, out, COMMON, {}, specs[out]);
  d({ type: 'entity.add', entity: { id: 'stash.main', kind: 'stash', output: 'main', within: 'deck.main', order: 100, label: 'Cache', state: { count: 0 } } });
  for (const app of ['files', 'terminal', 'code']) openWindow(wm, app);
  for (const app of ['chat', 'music']) openWindow(wm, app, { ws: 2 });
  focusWindow(wm, 'w1');
}

// An output switched on later: its common hand is main's, in main's order
// (armed cards included), so the one common hand holds (J10).
export function addOutput(store, out, spec = {}) {
  if (!OUTPUT_SPECS[out] || store.scene.outputs[out]) return false;
  const mine = Object.values(store.scene.entities).filter(e => e.kind === 'card' && e.output === 'main' && e.scope === 'common')
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
  seedOutput(dispatcher(store), out, mine.map(e => e.app), Object.fromEntries(mine.map(e => [e.app, e.label])), spec);
  return true;
}
