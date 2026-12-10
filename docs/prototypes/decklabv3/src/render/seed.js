// The lab's starting desktop: two outputs side by side (v2's default "portrait
// on the right"), a Bar on each, a Deck on each, windows on their workspaces.
import { openWindow, focusWindow } from '../wm/wm.js';
import { icon } from '../icons.js';
import { tr } from './i18n.js';

export const APPS = [
  ['files', 'Fichiers', '#7aa2f7', () => icon('folder')], ['terminal', 'Terminal', '#9ece6a', () => icon('terminal-2')],
  ['code', 'Code', '#bb9af7', () => icon('code')], ['browser', 'Navigateur', '#ff9e64', () => icon('world')],
  ['music', 'Musique', '#f7768e', () => icon('music')], ['chat', 'Discussion', '#2ac3de', () => icon('message-circle')],
  ['settings', 'Réglages', '#e0af68', () => icon('settings')], ['photos', 'Photos', '#f5c2e7', () => icon('photo')],
  ['notes', 'Notes', '#a6e3a1', () => icon('note')], ['mail', 'Courrier', '#89b4fa', () => icon('mail')],
  ['calc', 'Calculatrice', '#fab387', () => icon('calculator')], ['appstack', 'Applications', '#c2c1ff', () => icon('apps')],
];
export const appIcon = app => (APPS.find(a => a[0] === app)?.[3] || (() => icon('app-window')))();
// the Bar's modules: the Gnosix cube on the Session button
export const MODULE_ICONS = { session: () => icon('cube'), workspaces: () => icon('layout-grid'), status: () => icon('wifi') };
export const appColor = app => (APPS.find(a => a[0] === app) || [, , '#a9a9b3'])[2];
export const appName = app => tr((APPS.find(a => a[0] === app) || [, app])[1]);

const MODULES = [['session', 'Session'], ['workspaces', 'Espaces de travail'], ['clock', 'Horloge'], ['status', 'État du système'], ['notifs', 'Notifications']];

export function seed(store, wm) {
  const d = intent => { const r = store.dispatch(intent); if (!r.ok) throw new Error(r.errors.join('; ')); };
  d({ type: 'output.add', output: { id: 'main', desc: 'Moniteur principal', rect: { x: 0, y: 0, w: 1920, h: 1080 }, rail: 'left', ws: 1 } });
  d({ type: 'output.add', output: { id: 'side', desc: 'Moniteur portrait', rect: { x: 1968, y: -420, w: 1080, h: 1920 }, rail: 'right', ws: 2 } });
  for (const out of ['main', 'side']) {
    d({ type: 'entity.add', entity: { id: `bar.${out}`, kind: 'bar', output: out, reserves: true, label: 'Bar' } });
    MODULES.forEach(([m, label], i) => d({ type: 'entity.add', entity: { id: `mod.${out}.${m}`, kind: 'module', output: out, within: `bar.${out}`, module: m, label, order: i,
      ...(m === 'status' ? { state: { wifi: 'gnu6-lab', bt: true, volume: 62, power: 'secteur' } } : m === 'notifs' ? { state: { count: 0, dnd: false } } : {}) } }));
    d({ type: 'entity.add', entity: { id: `deck.${out}`, kind: 'deck', output: out, edge: 'bottom', label: 'Deck' } });
  }
  // J10: the common hand shows on every output; a card may also belong to one
  // output only (Photos is local to the portrait screen in this lab)
  const common = ['files', 'terminal', 'code', 'browser', 'music', 'chat'];
  const hands = { main: common, side: [...common, 'photos'] };
  for (const [out, apps] of Object.entries(hands))
    apps.forEach((app, i) => d({ type: 'entity.add', entity: { id: `card.${out}.${i + 1}`, kind: 'card', output: out, within: `deck.${out}`, app, order: i, label: appName(app), scope: common.includes(app) ? 'common' : 'local' } }));
  // the Deck's module cards, as in the shell (DECK-MOD-01A/B): they sit at the
  // end of the row, open their surface on a click, and are never armed cards
  for (const out of ['main', 'side']) {
    d({ type: 'entity.add', entity: { id: `card.${out}.module.settings`, kind: 'deckmodule', output: out, within: `deck.${out}`, app: 'settings', module: 'settings', order: 90, label: 'Réglages' } });
    d({ type: 'entity.add', entity: { id: `card.${out}.module.apps`, kind: 'deckmodule', output: out, within: `deck.${out}`, app: 'appstack', module: 'appstack', order: 91, label: 'Applications' } });
  }
  d({ type: 'entity.add', entity: { id: 'stash.main', kind: 'stash', output: 'main', within: 'deck.main', order: 100, label: 'Cache', state: { count: 0 } } });
  for (const app of ['files', 'terminal', 'code']) openWindow(wm, app);
  for (const app of ['chat', 'music']) openWindow(wm, app, { ws: 2 });
  focusWindow(wm, 'w1');
}
