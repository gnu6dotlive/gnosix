// Réglages: the shell's structure (settings_pages.rs: 5 categories, 20 pages)
// plus the lab's own pages. A page acts on what v3 simulates; the others say
// they are under construction and name what they wait for (D02). Controls are
// semantic: radio groups, switches, labelled ranges.
import { icon } from '../icons.js';
import { WM_OPTIONS, OPTION_LABELS, configLines, RULE_SIZE } from '../wm/hyprconf.js';
import { APPS } from './seed.js';

export const SET_CATS = [
  ['appearance', 'Apparence', ['appearance', 'wallpaper']],
  ['connectivity', 'Connectivité', ['network', 'bluetooth']],
  ['system', 'Système', ['display', 'audio', 'power', 'updates', 'lang', 'lock', 'apps', 'notifications']],
  ['shell', 'Shell', ['bar', 'deck', 'surfaces', 'behaviour', 'dictation', 'plugins', 'advanced', 'windows', 'motion', 'controls']],
  ['about', 'À propos', ['about']],
];
export const LAB_PAGES = ['windows', 'motion', 'controls'];
export const PAGES = SET_CATS.flatMap(([, , p]) => p);
const PAGE = {
  appearance: ['Apparence', () => icon('palette')], wallpaper: ['Fond d’écran et style', () => icon('photo')],
  network: ['Réseau', () => icon('wifi')], bluetooth: ['Bluetooth', () => icon('bluetooth')],
  display: ['Affichage', () => icon('device-desktop')], audio: ['Audio', () => icon('volume')], power: ['Alimentation', () => icon('battery-3')],
  updates: ['Mises à jour', () => icon('refresh')], lang: ['Langue et région', () => icon('language')], lock: ['Verrouillage', () => icon('lock')],
  apps: ['Applications', () => icon('apps')], notifications: ['Notifications', () => icon('bell')],
  bar: ['Bar', () => icon('layout-sidebar')], deck: ['Deck', () => icon('cards')], surfaces: ['Surfaces', () => icon('layers-subtract')],
  behaviour: ['Comportement', () => icon('pointer')], dictation: ['Dictée', () => icon('microphone')], plugins: ['Extensions', () => icon('puzzle')],
  advanced: ['Avancé', () => icon('adjustments-horizontal')], windows: ['Fenêtres', () => icon('app-window')], motion: ['Mouvements', () => icon('route')],
  controls: ['Contrôles', () => icon('keyboard')], about: ['À propos', () => icon('info-circle')],
};
const WAITS = {
  appearance: 'la teinte et l’opacité de la matière, la face des cartes.',
  wallpaper: 'le choix du fond et des modules du bureau par sortie (comme le shell).',
  power: 'la batterie, les profils d’énergie et « rester éveillé ».',
  updates: 'ce que le labo pourrait simuler d’une mise à jour (rien pour l’instant).',
  lang: 'l’anglais (la v3 n’est qu’en français), puis la disposition du clavier.',
  lock: 'le verrouillage à l’inactivité et ses délais.',
  apps: 'les applications par défaut et l’AppStack.',
  deck: 'le bord du Deck, sa forme de cartes et la forme de la cache.',
  surfaces: 'les politiques de fermeture de chaque surface.',
  behaviour: 'le maintien, la saisie et le dépôt des cartes.',
  dictation: 'la bulle simulée et ses trois formes.',
  plugins: 'les mods, conçus mais pas construits ; un modèle de menace vient d’abord.',
  controls: 'la table des raccourcis et ses conflits.',
  display: 'résolution, fréquence, échelle, rotation et position par sortie, avec « conserver ou annuler ».',
  network: 'la liste des réseaux simulés et leur connexion.',
  bluetooth: 'les appareils simulés et leur appairage.',
  audio: 'les sorties et entrées audio simulées.',
  notifications: 'les règles par application.',
};

let P = 'set', uid = 0;
const row = (label, control, hint = '') => {
  const id = `${P}.l${++uid}`;
  return `<div class="srow"><span class="sl" id="${id}">${label}${hint ? `<small>${hint}</small>` : ''}</span>${control(id)}</div>`;
};
// every control's entity id is prefixed by its panel's (one panel per output);
// a row that does not apply now stays in place, disabled, so a page keeps the
// size it was measured at (the shape never jumps when a choice changes)
const off = d => d ? ' aria-disabled="true"' : '';
const seg = (key, value, opts, kind = 'pref', dis = false) => by => `<div class="seg" role="radiogroup" aria-labelledby="${by}"${off(dis)}>${opts.map(([v, l]) =>
  `<button type="button" role="radio" tabindex="-1" aria-checked="${v === value}" data-entity="${P}.${key}.${v}" data-${kind}="${key}" data-value="${v}"${off(dis)}>${l}</button>`).join('')}</div>`;
const sw = (key, on, kind = 'pref', dis = false) => by => `<button type="button" class="ssw" role="switch" tabindex="-1" aria-checked="${!!on}" aria-labelledby="${by}" data-entity="${P}.${key}" data-${kind}="${key}"${off(dis)}><i aria-hidden="true"></i></button>`;
const rng = (key, value, min, max, step, unit, kind = 'pref', dis = false) => by => `<span class="rng"><input type="range" tabindex="-1" min="${min}" max="${max}" step="${step}" value="${value}" aria-labelledby="${by}" aria-valuetext="${value}${unit}" data-unit="${unit}" data-entity="${P}.${key}" data-${kind}="${key}"${dis ? ' disabled' : ''}><output aria-hidden="true">${value}${unit}</output></span>`;
const building = page => `<div class="building">${icon('tools')}<span><b>Page en construction dans le labo</b><small>Attend : ${WAITS[page]}</small></span></div>`;

export function pageHTML(page, { pid = 'set', prefs, scene, wm, output, motion, shape }) {
  P = pid; uid = 0;
  const out = scene.outputs[output], st = scene.entities[`mod.${output}.status`]?.state || {};
  let body = '';
  if (page === 'bar') {
    body = `<h3 class="grp">Affichage</h3>` + row('Côté de la Bar', seg('rail', out.rail, [['left', 'Gauche'], ['top', 'Haut'], ['right', 'Droite']], 'out'))
      + row('Affichage', seg('barReveal', prefs.barReveal, [['hover', 'Au survol'], ['always', 'Toujours']]))
      + row('Réserver sa place', sw('barRevealReserves', prefs.barRevealReserves, 'pref', prefs.barReveal !== 'hover'), 'Au survol seulement : les fenêtres lui laissent sa bande.')
      + row('Délai avant de cacher', rng('barHideMs', prefs.barHideMs, 0, 2000, 50, ' ms', 'pref', prefs.barReveal !== 'hover'))
      + `<h3 class="grp">Panneaux</h3>`
      + row('Panneaux des modules', seg('barPanels', prefs.barPanels, [['envelope', 'Une enveloppe'], ['perModule', 'Un par module']]))
      + row('Ouvrir un panneau', seg('barPanelOpen', prefs.barPanelOpen, [['hover', 'Au survol'], ['click', 'Au clic']]))
      + row('Délai de survol', rng('barPanelDwellMs', prefs.barPanelDwellMs, 0, 800, 20, ' ms', 'pref', prefs.barPanelOpen !== 'hover'));
  } else if (page === 'display') {
    const outs = Object.values(scene.outputs);
    const x0 = Math.min(...outs.map(o => o.rect.x)), y0 = Math.min(...outs.map(o => o.rect.y));
    const x1 = Math.max(...outs.map(o => o.rect.x + o.rect.w)), y1 = Math.max(...outs.map(o => o.rect.y + o.rect.h));
    const k = Math.min(360 / (x1 - x0), 170 / (y1 - y0));
    body = `<div class="monmap" role="img" aria-label="Disposition des sorties : ${outs.map(o => `${o.desc} ${o.rect.w}×${o.rect.h}`).join(', ')}" style="width:${(x1 - x0) * k}px;height:${(y1 - y0) * k}px">${outs.map(o =>
      `<div class="mon${o.id === output ? ' on' : ''}" style="left:${(o.rect.x - x0) * k}px;top:${(o.rect.y - y0) * k}px;width:${o.rect.w * k}px;height:${o.rect.h * k}px"><b>${o.desc}</b><small>${o.rect.w}×${o.rect.h} · espace ${o.ws.active}</small></div>`).join('')}</div>`
      + building(page);
  } else if (page === 'audio') {
    body = row('Volume', rng('status.volume', st.volume, 0, 100, 1, ' %', 'state')) + row('Muet', sw('status.muted', st.muted, 'state')) + building(page);
  } else if (page === 'network') {
    body = row('Wi-Fi', sw('status.wifi', !!st.wifi, 'state'), st.wifi ? `Connecté à ${st.wifi}` : 'Coupé') + building(page);
  } else if (page === 'bluetooth') {
    body = row('Bluetooth', sw('status.bt', st.bt, 'state')) + building(page);
  } else if (page === 'notifications') {
    body = row('Ne pas déranger', sw('status.dnd', st.dnd, 'state')) + building(page);
  } else if (page === 'lang') {
    body = row('Langue', seg('lang', prefs.lang, [['fr', 'Français'], ['en', 'English']]), 'Le labo change de langue immédiatement.')
      + `<p class="note">La région et la disposition du clavier viendront avec le shell.</p>`;
  } else if (page === 'behaviour') {
    body = `<h3 class="grp">Le curseur</h3>`
      + row('Le curseur donne le clavier', seg('cursorScope', prefs.cursorScope, [['all', 'Tout'], ['windows', 'Fenêtres'], ['none', 'Non']]), 'Fenêtres, cartes, modules et éléments des surfaces.')
      + row('Le curseur reprend après une touche', sw('mouseRefocus', prefs.mouseRefocus), 'Sinon, seulement en entrant dans un autre élément.')
      + row('Distance de reprise', rng('retakePx', prefs.retakePx, 0, 40, 1, ' px', 'pref', !prefs.mouseRefocus));
  } else if (page === 'advanced') {
    body = `<h3 class="grp">La matière</h3>`
      + row('Congé', rng('fillet', shape.fillet, 16, 32, 1, ' px', 'shape'), 'Rayon minimal des creux du contour.')
      + row('Arrondi', rng('round', shape.round, 6, 12, 1, ' px', 'shape'), 'Rayon minimal des bosses.')
      + row('Marge autour des cartes', rng('margin', shape.margin, 4, 10, 1, ' px', 'shape'));
  } else if (page === 'windows') {
    body = windowsPage(wm, prefs);
  } else if (page === 'motion') {
    body = `<p class="note">Chaque mouvement d’un objet entre deux lieux du shell est un contrat déclaré par ses deux bouts. Il garde sa forme : jamais de fondu.</p><ul class="contracts">${[...motion.contracts.values()].map(c =>
      `<li><code>${c.from} → ${c.to}</code><span>${c.dur} ms · ${c.turn === 'none' ? 'sans bascule' : c.turn}</span></li>`).join('')}</ul>`;
  } else if (page === 'about') {
    body = `<div class="about">${icon('cube')}<span><b>Gnosix 26.11 « Ardoise »</b><small>decklabv3 · laboratoire du shell</small></span></div>`
      + row('Sorties', () => `<span class="mono">${Object.values(scene.outputs).map(o => `${o.id} ${o.rect.w}×${o.rect.h}`).join(' · ')}</span>`)
      + row('Fenêtres', () => `<span class="mono">${Object.keys(wm.windows).length}</span>`);
  } else body = building(page);
  const lab = LAB_PAGES.includes(page) ? `<p class="note">Page propre au labo : elle n’existe pas dans le shell. Proposition pour Shell › ${PAGE[page][0]}.</p>` : '';
  return `<h2 class="ptitle" id="${P}.title">${PAGE[page][0]}</h2>${lab}${body}`;
}

// Réglages › Fenêtres: the wm's options (one table, wm/hyprconf.js), the
// border, the rules per app, and the lines hyprland.conf would get. A rule's
// rows that do not apply stay in place, disabled (the page keeps its size).
const WS_CHOICES = [['', 'Aucun'], [1, '1'], [2, '2'], [3, '3'], [4, '4'], ['special', 'Spécial']];
function windowsPage(wm, prefs) {
  let h = '', group = null;
  for (const [k, , [kind, ...a]] of WM_OPTIONS) {
    const g = WM_OPTIONS.find(o => o[0] === k)[3];
    if (g !== group) { h += `<h3 class="grp">${g}</h3>`; group = g; }
    const v = wm.cfg[k];
    const ctl = kind === 'seg' ? seg(k, v, a[0], 'wm') : kind === 'switch' ? sw(k, v, 'wm') : rng(k, v, a[0], a[1], a[2], a[3], 'wm');
    h += row(OPTION_LABELS[k], ctl);
  }
  h += `<h3 class="grp">Bord</h3>` + row('Redimensionner au bord', sw('resizeOnBorder', prefs.resizeOnBorder), 'Au clavier : Alt+Ctrl+flèches.');
  h += `<h3 class="grp">Règles d’application</h3>`;
  wm.rules.forEach((r, i) => {
    const app = APPS.find(x => x[0] === r.app), noWs = r.ws == null || r.ws === '';
    h += `<div class="rule"><div class="rhead"><span class="asi" style="--app:${app?.[2] || '#a9a9b3'}">${app ? app[3]() : ''}</span><b id="${P}.r${i}.name">${app?.[1] || r.app}</b>`
      + `<button type="button" class="sx" tabindex="-1" data-entity="${P}.r${i}.remove" data-ruleremove="${i}" aria-label="Retirer la règle" aria-describedby="${P}.r${i}.name">${icon('trash')}</button></div>`
      + row('Flottante', sw(`r${i}.float`, r.float, 'rule'))
      + row('Largeur', rng(`r${i}.w`, r.w || wm.cfg.floatW, RULE_SIZE.min, RULE_SIZE.max, 20, ' px', 'rule', !r.float))
      + row('Hauteur', rng(`r${i}.h`, r.h || wm.cfg.floatH, RULE_SIZE.min, RULE_SIZE.max, 20, ' px', 'rule', !r.float))
      + row('Épinglée', sw(`r${i}.pin`, r.pin, 'rule', !r.float), 'Suit l’espace affiché.')
      + row('Espace de travail', seg(`r${i}.ws`, r.ws ?? '', WS_CHOICES, 'rule'))
      + row('Sans y aller', sw(`r${i}.silent`, r.silent, 'rule', noWs))
      + `</div>`;
  });
  const free = APPS.filter(([a]) => a !== 'appstack' && a !== 'settings' && !wm.rules.some(r => r.app === a));
  if (free.length) h += row('Nouvelle règle pour', by => `<span class="addrule"><select tabindex="-1" aria-labelledby="${by}" data-entity="${P}.ruleapp" data-ruleapp>${free.map(([a, label]) => `<option value="${a}">${label}</option>`).join('')}</select>`
    + `<button type="button" class="btn" tabindex="-1" data-entity="${P}.ruleadd" data-ruleadd>Ajouter</button></span>`);
  h += `<h3 class="grp">hyprland.conf</h3><pre class="conf" aria-label="Lignes écrites dans hyprland.conf">${configLines(wm.cfg, wm.rules, { resizeOnBorder: prefs.resizeOnBorder }).join('\n')}</pre>`;
  return h;
}

export function settingsHTML(panelId, page, ctx) {
  const head = `<div class="sethead"><h2 id="${panelId}.name">Réglages</h2><button type="button" class="sx" tabindex="-1" data-entity="${panelId}.close" data-close aria-label="Fermer les Réglages">${icon('x')}</button></div>`;
  // a category never splits across two columns of the nav
  const nav = SET_CATS.map(([, label, pages]) => `<div class="cat"><h3>${label}</h3>${pages.map(p =>
    `<button type="button" class="nv" tabindex="-1" data-entity="${panelId}.nav.${p}" data-page="${p}" aria-current="${p === page ? 'page' : 'false'}">${PAGE[p][1]()}<span>${PAGE[p][0]}</span>${LAB_PAGES.includes(p) ? '<i class="lab">labo</i>' : ''}</button>`).join('')}</div>`).join('');
  return `<nav class="setnav" aria-label="Pages des Réglages">${head}${nav}</nav><div class="setpage" role="region" aria-labelledby="${panelId}.title">${pageHTML(page, { ...ctx, pid: panelId })}</div>`;
}
