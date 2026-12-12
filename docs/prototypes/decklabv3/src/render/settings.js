// Réglages: the shell's structure (settings_pages.rs: 5 categories, 20 pages)
// plus the lab's own pages. A page acts on what v3 simulates; the others say
// they are under construction and name what they wait for (D02). Controls are
// semantic: radio groups, switches, labelled ranges.
import { moduleEntity } from '../tx/tx.js';
import { icon } from '../icons.js';
import { flightContracts } from '../motion/motion.js';
import { WM_OPTIONS, OPTION_LABELS, FOLLOW_HINTS, configLines, RULE_SIZE } from '../wm/hyprconf.js';
import { APPS, appName, catalogApps, macroIcon } from './seed.js';
import { TOKENS } from './tokens.js';
import { tunables } from '../lab/presets.js';
import { GROUPS, MOD_ORDER, actionLabel, bindLine, chordLabel, classify, driftRows, handEdits, modsOf, parseBinds, readBlock } from '../controls/controls.js';

export const SET_CATS = [
  ['appearance', 'Apparence', ['appearance', 'wallpaper']],
  ['connectivity', 'Connectivité', ['network', 'bluetooth']],
  ['system', 'Système', ['display', 'audio', 'power', 'updates', 'lang', 'lock', 'apps', 'notifications']],
  ['shell', 'Shell', ['bar', 'deck', 'surfaces', 'behaviour', 'dictation', 'plugins', 'advanced', 'windows', 'motion', 'controls']],
  ['about', 'À propos', ['about', 'lab']],
];
// the lab's own pages: three proposals for the shell, and Labo (8s), which
// belongs to the lab alone
export const LAB_PAGES = ['windows', 'motion', 'controls', 'lab'];
export const pageVoice = page => LAB_PAGES.includes(page) ? 'instrument' : 'matter';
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
  controls: ['Contrôles', () => icon('keyboard')], lab: ['Labo', () => icon('flask')], about: ['À propos', () => icon('info-circle')],
};
// what a page still waits for: every entry is shown by its page, and a page
// under construction has one (tests/settings.test.js, 8t, DL-009)
export const WAITS = {
  wallpaper: 'le choix du fond et des modules du bureau par sortie (comme le shell).',
  power: 'la batterie, les profils d’énergie et « rester éveillé ».',
  updates: 'ce que le labo pourrait simuler d’une mise à jour (rien pour l’instant).',
  lang: 'la région et la disposition du clavier.',
  lock: 'le verrouillage à l’inactivité et ses délais.',
  apps: 'les applications par défaut.',
  surfaces: 'la politique du centre de notifications et des toasts.',
  plugins: 'les mods, conçus mais pas construits ; un modèle de menace vient d’abord.',
  display: 'résolution, fréquence, échelle, rotation et position par sortie, avec « conserver ou annuler ».',
  network: 'la liste des réseaux simulés et leur connexion.',
  bluetooth: 'les appareils simulés et leur appairage.',
  audio: 'les sorties et entrées audio simulées.',
  notifications: 'le vrai service : le shell reçoit org.freedesktop.Notifications ; ici, le labo simule ses notifications.',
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

export function pageHTML(page, { pid = 'set', prefs, scene, wm, output, motion, shape, controls }) {
  P = pid; uid = 0;
  const out = scene.outputs[output], st = moduleEntity(scene, output, 'status')?.state || {};
  let body = '';
  if (page === 'appearance') {
    // the v2's material (v2:src/ui/04-panels.js:340): its tint, how much of
    // the wallpaper shows through, the blur, the light on its edge
    body = `<h3 class="grp">La matière</h3>`
      + row('Teinte', seg('matTint', prefs.matTint, [['graphite', 'Graphite'], ['slate', 'Ardoise produit'], ['ivory', 'Ivoire']]), 'Ivoire : le thème clair, sur tout le labo.')
      + row('Opacité', rng('matOpacity', prefs.matOpacity, 0.3, 1, 0.02, ''), 'Ce que le fond laisse voir à travers la matière.')
      + row('Flou du fond', rng('matBlur', prefs.matBlur, 0, 48, 1, ' px'))
      + row('Lumière du bord', rng('edgeLight', prefs.edgeLight, 0, 1, 0.05, ''), 'Le trait clair qui suit le contour de la matière.')
      + `<h3 class="grp">Le matériau</h3>`
      + row('Lumière', rng('matLight', prefs.matLight, 0, 1, 0.05, ''), 'Le rebord de la matière tourné vers la lumière s’éclaire. Rendu WebGL.')
      + row('Direction de la lumière', rng('matLightAngle', prefs.matLightAngle, 0, 360, 15, '°', 'pref', !(prefs.matLight > 0)), '0° : d’en haut, dans le sens des aiguilles d’une montre.')
      + row('Grain', rng('matGrain', prefs.matGrain, 0, 0.12, 0.01, ''), 'Un grain fixé au pixel, qui ne bouge pas avec la matière.')
      + row('Verre', rng('matGlass', prefs.matGlass, 0, 24, 1, ' px'), 'Le rebord courbe ce qu’il montre, comme une lentille.');
  } else if (page === 'bar') {
    body = `<h3 class="grp">Affichage</h3>` + row('Côté de la Bar', seg('rail', out.rail, [['left', 'Gauche'], ['top', 'Haut'], ['right', 'Droite']], 'out'))
      + row('Épaisseur de la Bar', rng('barThick', prefs.barThick, 40, 72, 1, ' px'))
      + row('Affichage', seg('barReveal', prefs.barReveal, [['hover', 'Au survol'], ['always', 'Toujours']]))
      + row('Réserver sa place', sw('barRevealReserves', prefs.barRevealReserves, 'pref', prefs.barReveal !== 'hover'), 'Au survol seulement : les fenêtres lui laissent sa bande.')
      + row('Délai avant de cacher', rng('barHideMs', prefs.barHideMs, 0, 2000, 50, ' ms', 'pref', prefs.barReveal !== 'hover'))
      + `<h3 class="grp">Panneaux</h3>`
      + row('Panneaux des modules', seg('barPanels', prefs.barPanels, [['envelope', 'Une enveloppe'], ['perModule', 'Un par module']]), 'Une enveloppe glisse d’un module à l’autre et change de contenu ; un panneau par module sort à neuf.')
      + row('Ouvrir un panneau', seg('barPanelOpen', prefs.barPanelOpen, [['hover', 'Au survol'], ['click', 'Au clic']]))
      + row('Délai de survol', rng('barPanelDwellMs', prefs.barPanelDwellMs, 0, 800, 20, ' ms', 'pref', prefs.barPanelOpen !== 'hover'))
      + row('Panneaux collés au coin', sw('cornerSnap', prefs.cornerSnap), 'Le panneau se tient à son module ; près d’un coin, il s’y soude.')
      + row('Distance de collage', rng('cornerSnapPx', prefs.cornerSnapPx, 0, 120, 2, ' px', 'pref', !prefs.cornerSnap))
      + row('Glissement du panneau', sw('envGlide', prefs.envGlide, 'pref', prefs.barPanels === 'perModule'), 'D’un module à l’autre, le panneau glisse sur ses ressorts et son contenu passe ; éteint : une coupe. Instantané en mouvement réduit.')
      + `<h3 class="grp">Au-delà de la v2</h3>`
      + row('Modules en bosses', sw('barBumps', prefs.barBumps), 'Le module survolé ou ouvert gonfle la matière ; son panneau naît de la bosse.')
      + row('Manipulation directe', sw('barDirect', prefs.barDirect), 'Glisser le long du module d’état règle le volume (Maj : la luminosité) ; l’OSD est le module qui grandit.')
      + row('Modules qui bourgeonnent', sw('barBud', prefs.barBud), 'Au survol, l’état se déplie en ses parties ; son panneau les réunit, et se divise en elles en se fermant.')
      + row('Gouttes', sw('barDrops', prefs.barDrops), 'Les apps de la zone de notification pendent en gouttes ; une notification qui part tombe dans le centre.')
      + row('Animation du cube', seg('logoAnim', prefs.logoAnim, [['lid', 'Couvercle'], ['spin', 'Rotation'], ['none', 'Aucune']]), 'Quand la session s’ouvre, le cube du bouton Session lève son couvercle ou tourne d’un sixième de tour.');
  } else if (page === 'deck') {
    // 8v (V1–V5): the cards' form, face and size, the wave, the composition
    const fan = prefs.composition === 'fan';
    const rail = out.rail, opp = { left: 'right', right: 'left', top: 'bottom', bottom: 'top' }, edgeNow = (prefs.deckEdge === 'auto' ? 'bottom' : prefs.deckEdge) === rail ? opp[rail] : (prefs.deckEdge === 'auto' ? 'bottom' : prefs.deckEdge);
    body = `<h3 class="grp">Place</h3>`
      + row('Bord du Deck', seg('deckEdge', prefs.deckEdge, [['auto', 'Auto'], ['bottom', 'Bas'], ['top', 'Haut'], ['left', 'Gauche'], ['right', 'Droite']]), `Ici : ${{ bottom: 'en bas', top: 'en haut', left: 'à gauche', right: 'à droite' }[edgeNow]}. Le bord de la Bar reste le sien : le Deck prend alors le bord opposé.`)
      + row('Réserver sa place', sw('reserveDeck', prefs.reserveDeck), 'Les fenêtres lui laissent sa bande, au lieu de passer dessous.')
      + row('Masqué jusqu’au bord', sw('deckHides', prefs.deckHides), 'Le Deck se retire dans le cadre ; le pointeur au bord le fait monter.')
      + `<h3 class="grp">Cartes</h3>`
      + row('Forme des cartes', seg('cardForm', prefs.cardForm, [['tile', 'Tuile'], ['playing', 'Carte'], ['tarot', 'Tarot']]), 'Une tuile carrée, une carte à jouer, ou une grande carte de tarot à son nom.')
      + row('Face des cartes', seg('cardFace', prefs.cardFace, [['ivory', 'Ivoire'], ['dark', 'Sombre']], 'pref', prefs.cardForm === 'tile'), 'Une tuile n’a pas de face.')
      + row('Taille des cartes', rng('cardSize', prefs.cardSize, 36, 72, 1, ' px'))
      + row('Grossissement au survol', rng('magnify', prefs.magnify, 1, 2.2, 0.05, ''))
      + row('Nom au survol', sw('cardTab', prefs.cardTab), 'Une languette de la matière, au-dessus de la carte survolée, porte son nom.')
      + row('Hauteur du nom', rng('tabH', prefs.tabH, 18, 40, 1, ' px', 'pref', !prefs.cardTab))
      + `<h3 class="grp">Modules</h3>`
      + row('Forme des modules', seg('moduleForm', prefs.moduleForm, [['tokens', 'Jetons'], ['cards', 'Cartes'], ['menu', 'Bouton + menu'], ['context', 'Selon la place']]), 'Des jetons ronds, des cartes, un seul jeton qui les liste ; « selon la place » choisit jetons ou menu.')
      + row('Taille des jetons', rng('tokScale', prefs.tokScale, 0.4, 1, 0.02, '×', 'pref', prefs.moduleForm === 'cards'), 'Du petit côté d’une carte ; jamais sous la cible minimale.')
      + row('Jetons serrés au repos', sw('tokStack', prefs.tokStack, 'pref', prefs.moduleForm === 'cards'), 'Ils se chevauchent et s’écartent quand le pointeur, le clavier ou une surface ouverte les approche.')
      + row('Seuil du menu', rng('ctxShare', prefs.ctxShare, 0.3, 0.9, 0.05, '', 'pref', prefs.moduleForm !== 'context'), 'La part du Deck que la main et la cache prennent avant que les modules passent dans le menu.')

      + `<h3 class="grp">Composition</h3>`
      + row('Composition de la main', seg('composition', prefs.composition, [['row', 'Rangée'], ['fan', 'Éventail']]), 'L’éventail n’incline que la main ; les cartes-modules et la cache restent droites.')
      + row('Arc de l’éventail', rng('fanArc', prefs.fanArc, 0, 1, 0.05, '', 'pref', !fan))
      + row('Rotation maximale', rng('fanRot', prefs.fanRot, 0, 20, 1, '°', 'pref', !fan))
      + row('Élévation au centre', rng('fanLift', prefs.fanLift, 0, 30, 1, ' px', 'pref', !fan))
      + `<h3 class="grp">La vague</h3>`
      + row('Portée de la vague', rng('reach', prefs.reach, 1, 5, 0.1, ' cartes'), 'Combien de cartes autour du pointeur grossissent avec lui.')
      + row('Tempo', rng('tempo', prefs.tempo, 0.4, 2, 0.05, '×'), 'La vitesse de la vague et de la sortie de la Bar.')
      + `<h3 class="grp">Groupes</h3>`
      + row('Entre les groupes', seg('deckGroups', prefs.deckGroups, [['space', 'Un espace'], ['groove', 'Un sillon']]), 'Entre la main, les cartes-modules et la cache : un espace, ou un sillon dans la matière. Jamais un trait.')
      + `<h3 class="grp">Cache</h3>`
      + row('Forme de la cache', seg('stashForm', prefs.stashForm, [['pile', 'Un paquet'], ['perApp', 'Une pile par app'], ['sleeve', 'Une pochette'], ['spines', 'Des tranches'], ['row', 'Une rangée']]), 'Un paquet ; une pile par app, plafonnée (le reste dans « + ») ; une pochette, des tranches ou une rangée qui montrent leurs fenêtres. Chaque pile a sa fiche.')
      + row('Piles au plus', rng('stashCap', prefs.stashCap, 2, 8, 1, '', 'pref', prefs.stashForm !== 'perApp'), 'Une pile par app seulement.')
      + row('S’ouvre au survol', sw('stashSpreadHover', prefs.stashSpreadHover, 'pref', !['sleeve', 'spines', 'row'].includes(prefs.stashForm)), 'Une pochette, des tranches, une rangée : les fenêtres s’écartent quand le pointeur ou le clavier approche.')
      + row('Pastille du nombre', sw('stashBadge', prefs.stashBadge), 'Le nombre de fenêtres d’une pile, sur sa carte.')
      + row('Place des modules', () => `<button type="button" class="btn alt" tabindex="-1" data-entity="${P}.modreset" data-modreset>Rétablir la place d’origine</button>`, 'Un module se porte entre la Bar et le Deck ; sa place est gardée. Ici, tous reviennent où la graine les pose.');
  } else if (page === 'surfaces') {
    // the v2's page (v2:src/ui/04-panels.js:380) over Q-02 A: a press
    // outside closes every surface unless its policy holds it
    const pols = [['outside', 'Clic extérieur'], ['leave', 'En sortant'], ['idle', 'Inactive'], ['persist', 'Reste']];
    const any = ['polAppstack', 'polPanel', 'polSheet'].some(k => prefs[k] === 'idle');
    body = `<p class="note">Comment chaque surface se ferme. Échap et son propre bouton la ferment toujours ; le clavier dedans la garde ouverte.</p>`
      + row('AppStack', seg('polAppstack', prefs.polAppstack, pols))
      + row('Réglages', seg('polPanel', prefs.polPanel, pols))
      + row('Fiches', seg('polSheet', prefs.polSheet, pols), 'La fiche d’une carte ou d’une pile de la cache.')
      + row('Nom au survol', seg('polTab', prefs.polTab, [['leave', 'En sortant'], ['persist', 'Reste']], 'pref', !prefs.cardTab), 'Le nom d’une carte survolée : il part quand le pointeur la quitte, ou reste jusqu’à la suivante.')
      + row('Délai d’inactivité', rng('polIdleMs', prefs.polIdleMs, 500, 8000, 250, ' ms', 'pref', !any), 'Pour une surface « Inactive » : le temps sans le pointeur avant qu’elle se ferme.')
      + building(page);
  } else if (page === 'display') {
    const outs = Object.values(scene.outputs);
    const x0 = Math.min(...outs.map(o => o.rect.x)), y0 = Math.min(...outs.map(o => o.rect.y));
    const x1 = Math.max(...outs.map(o => o.rect.x + o.rect.w)), y1 = Math.max(...outs.map(o => o.rect.y + o.rect.h));
    const k = Math.min(360 / (x1 - x0), 170 / (y1 - y0));
    body = `<div class="monmap" role="img" aria-label="Disposition des sorties : ${outs.map(o => `${o.desc} ${o.rect.w}×${o.rect.h}`).join(', ')}" style="width:${(x1 - x0) * k}px;height:${(y1 - y0) * k}px">${outs.map(o =>
      `<div class="mon${o.id === output ? ' on' : ''}" style="left:${(o.rect.x - x0) * k}px;top:${(o.rect.y - y0) * k}px;width:${o.rect.w * k}px;height:${o.rect.h * k}px"><b>${o.desc}</b><small>${o.rect.w}×${o.rect.h} · espace ${o.ws.active}</small></div>`).join('')}</div>`
      // 8z, the v2's: the second screen's form, none by default (Q-05 A), and
      // its side when there is one (Q-23: a form changed resizes it in place)
      + row('Second écran', seg('screen2', prefs.screen2, [['off', 'Aucun'], ['portrait', 'Portrait'], ['landscape', 'Paysage'], ['qhd', 'QHD']]))
      + `<p class="note">Aucun au démarrage. Portrait 1080×1920, paysage 1920×1080, QHD 2560×1440 : l’écran s’allume avec sa Bar et son Deck ; changer sa forme le redimensionne, sa main et ses fenêtres restent.</p>`
      + (prefs.screen2 !== 'off' ? row('Côté du second écran', seg('screen2Side', prefs.screen2Side, [['right', 'À droite'], ['left', 'À gauche']])) : '')
      + building(page);
  } else if (page === 'audio') {
    body = row('Volume', rng('status.volume', st.volume, 0, 100, 1, ' %', 'state')) + row('Muet', sw('status.muted', st.muted, 'state')) + building(page);
  } else if (page === 'network') {
    body = row('Wi-Fi', sw('status.wifi', !!st.wifi, 'state'), st.wifi ? `Connecté à ${st.wifi}` : 'Coupé') + building(page);
  } else if (page === 'bluetooth') {
    body = row('Bluetooth', sw('status.bt', st.bt, 'state')) + building(page);
  } else if (page === 'notifications') {
    body = row('Ne pas déranger', sw('dnd', prefs.dnd), 'Les notifications restent dans le centre, sans toast.')
      + row('Afficher les toasts', sw('toasts', prefs.toasts, 'pref', prefs.dnd))
      + row('Durée d’un toast', rng('toastMs', prefs.toastMs, 2000, 10000, 200, ' ms', 'pref', prefs.dnd || !prefs.toasts), 'Le pointeur posé dessus le retient.')
      + row('Les alertes critiques passent', sw('critThroughDnd', prefs.critThroughDnd, 'pref', !prefs.dnd), 'Une alerte critique montre son toast malgré « Ne pas déranger ».')
      + `<div class="acts"><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.notifytest" data-notifytest>Envoyer une notification d’essai</button><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.notifycrit" data-notifytest="critical">Envoyer une alerte critique</button></div>`
      + `<h3 class="grp">Par application</h3><p class="note">Silencieuse : pas de toast, gardée dans le centre. Coupée : pas gardée du tout.</p>`
      + catalogApps().map(a => row(appName(a), seg(`nr-${a}`, (prefs.notifRules || {})[a] || 'show', [['show', 'Afficher'], ['silent', 'Silencieuse'], ['off', 'Coupée']], 'nrule'))).join('')
      + building(page);
  } else if (page === 'lang') {
    body = row('Langue', seg('lang', prefs.lang, [['fr', 'Français'], ['en', 'English']]), 'Le labo change de langue immédiatement.')
      + building(page);
  } else if (page === 'behaviour') {
    // (Q-22: follow_mouse other than 1 gates the cursor; its rows stay, greyed)
    const gated = wm.cfg.followMouse !== 1;
    body = `<h3 class="grp">Le curseur</h3>`
      + row('Le curseur donne le clavier', seg('cursorScope', prefs.cursorScope, [['all', 'Tout'], ['windows', 'Fenêtres'], ['none', 'Non']], 'pref', gated), gated ? `Sans effet : follow_mouse vaut ${wm.cfg.followMouse} (Réglages › Fenêtres).` : 'Fenêtres, cartes, modules et éléments des surfaces.')
      + row('Le curseur reprend après une touche', sw('mouseRefocus', prefs.mouseRefocus, 'pref', gated), 'Sinon, seulement en entrant dans un autre élément.')
      + row('Distance de reprise', rng('retakePx', prefs.retakePx, 0, 40, 1, ' px', 'pref', gated || !prefs.mouseRefocus))
      + row('Un champ rempli garde le clavier', sw('fieldHold', prefs.fieldHold), 'Une recherche, un nom, une commande : le curseur ne le lui reprend pas ; un clic ou Échap le libère.')
      + `<h3 class="grp">Le clavier</h3>`
      + row('Les flèches atteignent la Bar et le Deck', sw('shellInGraph', prefs.shellInGraph), 'Super et une flèche, d’une fenêtre au bord : la Bar ou le Deck de ce côté ; une flèche vers l’intérieur y ramène.')
      + row('Cadre de focus sur le shell', sw('shellRing', prefs.shellRing), 'Sur la Bar et le Deck. Sans lui, l’élément choisi garde sa matière : jamais aucun signe.')
      + `<h3 class="grp">Les cartes</h3>`
      + row('Fermer les surfaces quand une carte est saisie', sw('closeOnGrab', prefs.closeOnGrab), 'Sinon, les surfaces de l’écran restent ouvertes pendant qu’on porte une carte ; seule sa fiche se ferme.')
      + row('Appui pour saisir', rng('holdMs', prefs.holdMs, 80, 600, 10, ' ms'), 'Un appui maintenu aussi longtemps soulève la carte.')
      + row('Tolérance du clic', rng('slop', prefs.slop, 2, 20, 1, ' px'), 'Un pointeur qui bouge moins reste un clic.')
      + row('Sortie du Deck', rng('breakout', prefs.breakout, 20, 160, 5, ' px'), 'Une carte qu’on range et qui sort du Deck d’autant est saisie.')
      + row('Inclinaison en vol', rng('tilt', prefs.tilt, 0, 1.5, 0.05, ''), 'Une carte portée penche dans le sens où elle va.')
      + row('Durée des vols', rng('flightMs', prefs.flightMs, 150, 1200, 10, ' ms'), 'Le tempo de tous les vols ; 320 ms : comme ils sont déclarés. Un contrat réglé dans Mouvements garde sa part.')
      + row('La carte se retourne en fenêtre', sw('flip', prefs.flip), 'Sinon, elle atterrit sans se retourner.')
      + `<h3 class="grp">Les fenêtres</h3>`
      + row('Appui sur une fenêtre', rng('winHoldMs', prefs.winHoldMs, 250, 1200, 10, ' ms'), 'Un appui maintenu sur la barre de titre prend la fenêtre en carte.');
  } else if (page === 'dictation') {
    // 8x, the shell's (DICTATION-UX-02): where the bubble stands
    body = `<h3 class="grp">La bulle</h3>`
      + row('La bulle de dictée', seg('dictBubble', prefs.dictBubble, [['companion', 'Suit le pointeur'], ['card', 'Sur la carte du micro'], ['corner', 'Dans un coin']]))
      + `<p class="note">Sur la carte, elle sort du Deck ; ancrée, elle reste sur l’écran où la dictée a commencé. Elle ne prend jamais un clic.</p>`
      + row('Distance au pointeur', rng('dictGap', prefs.dictGap, 8, 48, 4, ' px', 'pref', prefs.dictBubble !== 'companion'));
  } else if (page === 'lock') {
    // LOCK-01: the style is a paint of the same lock (gnos-lock keeps the authority)
    body = `<p class="note">Le style du verrou : un seul pour tous les outputs, la même identité partout.</p>`
      + row('Style du verrou', seg('lockStyle', prefs.lockStyle, [['veil', 'Voile'], ['panel', 'Panneau'], ['filter', 'Filtre']]), 'Voile : la matière pleine. Panneau : l’identité sur une plaque. Filtre : ce qui était derrière, flouté (le labo le floute en direct ; le shell capture au verrouillage, avec repli Voile).')
      + building(page);
  } else if (page === 'apps') {
    const hidden = prefs.hiddenApps || [];
    body = `<h3 class="grp">AppStack</h3>`
      + row('Fermer après un lancement', sw('asCloseOnLaunch', prefs.asCloseOnLaunch))
      + row('Un appui sur la main le garde ouvert', sw('asKeepOnHand', prefs.asKeepOnHand), 'Pour y glisser une carte de la main et la désarmer.')
      + row('Marquer les applications ouvertes', sw('asShowOpen', prefs.asShowOpen), 'La marque « armée » est toujours là ; celle-ci s’y ajoute. Le Deck ne montre jamais ce qui tourne.')
      + `<h3 class="grp">Montrées dans l’AppStack</h3>`
      + catalogApps().map(id => row(appName(id), sw(`as-${id}`, !hidden.includes(id), 'hide'))).join('')
      + building(page);
  } else if (page === 'advanced') {
    body = `<h3 class="grp">La matière</h3>`
      + row('Congé', rng('shapeFillet', prefs.shapeFillet, 16, 32, 1, ' px'), 'Rayon minimal des creux du contour.')
      + row('Arrondi', rng('shapeRound', prefs.shapeRound, 6, 12, 1, ' px'), 'Rayon minimal des bosses.')
      + row('Marge autour des cartes', rng('shapeMargin', prefs.shapeMargin, 4, 10, 1, ' px'))
      + row('Retrait des cartes du bord', rng('deckPad', prefs.deckPad, 4, 24, 1, ' px'), 'L’écart entre le bord de l’écran et le pied des cartes.')
      + `<h3 class="grp">L’extrusion</h3>`
      + row('Style d’extrusion', seg('extrudeStyle', prefs.extrudeStyle, [['pousse', 'Pousse'], ['tige', 'Tige'], ['nappe', 'Nappe']]), 'Comment une surface sort de son module : le col et la profondeur ensemble, la profondeur d’abord à la largeur du module, ou le col le long du bord d’abord. La fermeture refait le chemin à l’envers.')
      + row('Le contenu', seg('extrudeContent', prefs.extrudeContent, [['porte', 'Porté'], ['decouvre', 'Découvert']]), 'Porté par le bord de la matière qui pousse, ou découvert sur place. Jamais de fondu.')
      + row('Ressort de la matière', seg('matterSpring', prefs.matterSpring, [['net', 'Net'], ['souple', 'Souple'], ['vif', 'Vif'], ['lourd', 'Lourd'], ['regle', 'Réglé']]), 'Les ressorts du shell, mêmes unités. Instantané en mouvement réduit.')
      + row('Raideur', rng('matterK', prefs.matterK, 50, 1500, 10, '', 'pref', prefs.matterSpring !== 'regle'))
      + row('Amortissement', rng('matterC', prefs.matterC, 0, 120, 0.5, '', 'pref', prefs.matterSpring !== 'regle'))
      + row('Masse', rng('matterM', prefs.matterM, 0.2, 5, 0.1, '', 'pref', prefs.matterSpring !== 'regle'))
      + `<h3 class="grp">Le cadre</h3>`
      + row('Épaisseur du cadre', rng('frame', prefs.frame, 4, 24, 1, ' px'), 'La matière autour de l’écran, hors de la Bar.')
      + row('Arrondi du cadre', rng('shapeHole', prefs.shapeHole, 8, 40, 1, ' px'), 'Le rayon des coins du trou où vivent les fenêtres.')
      + row('Coins du trou', seg('holeCorner', prefs.holeCorner, [['circle', 'Circulaires'], ['continuous', 'Continus']]), 'Circulaires : un arc de cercle. Continus : une courbe de Lamé, sans cassure de courbure.')
      + row('Rendu de la matière', seg('matterRender', prefs.matterRender, [['webgl', 'WebGL'], ['svg', 'SVG']]), 'WebGL : un shader peint la matière depuis le champ du contour. SVG : le repli, un chemin découpé.');
  } else if (page === 'windows') {
    body = windowsPage(wm, prefs);
  } else if (page === 'controls') {
    body = controlsPage(controls);
  } else if (page === 'motion') {
    // the v2's page (v2:src/ui/04-panels.js:471): every contract by its two
    // ends, its duration, its path and its turn tuned here, laid over the
    // declared contract (overrides, never a redefinition); one resets it
    const ends = x => x === '*' ? 'partout' : x.replace(/\*/g, 'tout');
    const turns = [['none', 'Aucune'], ['flipX', 'Retournée'], ['flipY', 'Basculée'], ['fold', 'Pliée']];
    body = row('Retuilage au lancement', rng('retileMs', prefs.retileMs, 0, 200, 10, ' ms'), 'Les fenêtres déjà là glissent à leur place avant que la carte touche le sol ; le retuilage finit toujours 40 ms avant l’atterrissage. 0 : un saut.')
      + `<p class="note">Chaque mouvement d’un objet entre deux lieux du shell est un contrat déclaré par ses deux bouts. Il garde sa forme : jamais de fondu. Ce qui est réglé ici se pose sur le contrat déclaré.</p>`
      + flightContracts(motion).map((c, i) => {
        const key = `${c.from}->${c.to}`, o = (prefs.motion || {})[key] || {}, cur = { ...c, ...o }, id = `mot${i}`;
        return `<h3 class="grp mot"><code>${ends(c.from)} → ${ends(c.to)}</code>${Object.keys(o).length ? `<button type="button" class="btn alt" tabindex="-1" data-entity="${P}.${id}.reset" data-motreset="${key}">Rétablir</button>` : ''}</h3>`
          + row('Durée', rng(`${id}.dur`, cur.dur, 60, 1200, 10, ' ms', `mot`))
          + row('Trajet', seg(`${id}.path`, cur.path, [['straight', 'Droit'], ['arc', 'En arc']], 'mot'))
          + row('Bascule', seg(`${id}.turn`, cur.turn, turns, 'mot'));
      }).join('');
  } else if (page === 'lab') body = labPage(prefs);
  else if (page === 'about') {
    body = `<div class="about">${icon('cube')}<span><b>Gnosix 26.11 « Ardoise »</b><small>decklabv3 · laboratoire du shell</small></span></div>`
      + row('Sorties', () => `<span class="mono">${Object.values(scene.outputs).map(o => `${o.id} ${o.rect.w}×${o.rect.h}`).join(' · ')}</span>`)
      + row('Fenêtres', () => `<span class="mono">${Object.keys(wm.windows).length}</span>`);
  } else body = building(page);
  const lab = page === 'lab' ? `<p class="note">Page du labo seul : elle n’existera pas dans le shell.</p>`
    : LAB_PAGES.includes(page) ? `<p class="note">Page propre au labo : elle n’existe pas dans le shell. Proposition pour Shell › ${PAGE[page][0]}.</p>` : '';
  return `<h2 class="ptitle" id="${P}.title">${PAGE[page][0]}</h2>${lab}${body}`;
}

// Réglages › Labo (8s H6): what belongs to the lab alone (the reduced
// motion), the help, the reset and the copy of every setting, their JSON.
// No setting of another page is repeated here.
// the lab's Super, named in a sentence (9a): Alt, Ctrl+Alt or the button
export const SUPER_NAME = { ALT: 'Alt', 'CTRL+ALT': 'Ctrl+Alt', LATCH: 'le bouton Super' };
const superName = mode => SUPER_NAME[mode] || 'Alt';
const capFirst = t => t[0].toUpperCase() + t.slice(1);
const HELP = mode => [
  ['Une carte armée', 'un clic la rejoint ou la lance (un réglage par app) ; Maj+clic lance toujours.'],
  ['Saisir', 'un appui maintenu prend la carte (l’anneau) ; déposée sur une tuile ou un espace, elle s’ouvre là ; dans la main, elle s’arme ; sur l’AppStack, elle se désarme.'],
  ['Fiche', 'clic droit, ou Maj+F10 au clavier, sur une carte ou une pile de la cache.'],
  ['Cache', 'Super+Tab range la fenêtre active ; Super+Maj+Tab sort la dernière.'],
  ['Clavier', `${capFirst(superName(mode))} tient lieu de Super ; Tab et les flèches parcourent le shell, Échap revient en arrière ; Ctrl+Espace ouvre l’AppStack ; F6 passe à la barre latérale.`],
  ['Raccourcis', 'tous dans Réglages › Contrôles, qui écrit aussi le bloc de hyprland.conf.'],
];
// the settings in force as JSON: one text for the page and decklab.labJSON()
export const labJSON = (prefs, wm, scene) => JSON.stringify({ prefs: tunables(prefs), wm: Object.fromEntries(WM_OPTIONS.map(([k]) => [k, wm.cfg[k]])), rails: Object.fromEntries(Object.entries(scene.outputs).map(([o, x]) => [o, x.rail])) }, null, 2);
// the JSON is put in after the translation: tr() replaces substrings, and a
// key such as resizeOnBorder would not survive it
export function fillLab(root, { prefs, wm, scene }) {
  for (const j of root.querySelectorAll('pre.json[data-json]')) j.textContent = labJSON(prefs, wm, scene);
}
function labPage(prefs) {
  return `<h3 class="grp">Super</h3>`
    + row('Super dans le labo', seg('labMod', prefs.labMod, [['ALT', 'Alt'], ['CTRL+ALT', 'Ctrl+Alt'], ['LATCH', 'Bouton seulement']]))
    + `<p class="note">Le navigateur garde la touche Super : le labo la remplace. Le bouton « Super » de l’en-tête la tient pour un raccourci ou un appui, quel que soit ce réglage.</p>`
    + `<h3 class="grp">Tracés</h3>`
    + row('Guides de géométrie', sw('guides', prefs.guides), 'Le cadre réservé, l’aire des fenêtres, la marge de chaque carte.')
    + row('Chaleur de la marge', sw('heat', prefs.heat), 'Le contour du Deck, coloré par sa distance aux cartes : vert, assez ; orange, juste ; rouge, sous la marge.')
    + row('Graphe du focus', sw('graph', prefs.graph), 'Où mène chaque flèche, depuis ce qui a le clavier.')
    + `<h3 class="grp">Dictée</h3>` + row('Un éditeur de dictée est là', sw('dictPublisher', prefs.dictPublisher), 'Le labo simule Handy ; sans lui, la carte du micro dit qu’elle est indisponible.')
    + `<h3 class="grp">Mouvement</h3>` + row('Mouvement réduit', seg('reducedMotion', prefs.reducedMotion, [['system', 'Suivre le système'], ['always', 'Toujours']]), 'Toujours : les vols, le retuilage et les macros vont droit au but, quel que soit le système.')
    + `<h3 class="grp">Aide</h3><dl class="help">${HELP(prefs.labMod).map(([t, d]) => `<dt>${t}</dt><dd>${d}</dd>`).join('')}</dl>`
    + `<h3 class="grp">Réglages</h3><p class="note">Réinitialiser remet chaque réglage à son défaut. La langue, le mouvement réduit, le Super du labo, les tracés, « Ne pas déranger » et vos listes (règles, apps masquées, raccourcis, sorties) restent.</p>`
    + `<div class="acts"><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.labreset" data-labact="reset">${icon('restore')}<span>Réinitialiser les réglages</span></button><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.labcopy" data-labact="copy">${icon('copy')}<span>Copier les réglages</span></button><span class="labsaid" data-labcopied role="status"></span></div>`
    + `<pre class="json" data-json aria-label="Les réglages en JSON"></pre>`;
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
    // (the veil's strength without the veil: in place, greyed)
    const dis = k === 'dimStrength' && !wm.cfg.dimInactive;
    const ctl = kind === 'seg' ? seg(k, v, a[0], 'wm') : kind === 'switch' ? sw(k, v, 'wm') : rng(k, v, a[0], a[1], a[2], a[3], 'wm', dis);
    h += row(OPTION_LABELS[k], ctl, k === 'followMouse' ? `follow_mouse ${v} · ${FOLLOW_HINTS[v] || ''}` : '');
  }
  h += `<h3 class="grp">Bord</h3>` + row('Redimensionner au bord', sw('resizeOnBorder', prefs.resizeOnBorder), 'Au clavier : Super+Ctrl+flèches.');
  // the v2's focus frame (col.active_border, col.inactive_border)
  const col = (key, v) => by => `<input type="color" class="scol" tabindex="-1" value="${v}" aria-labelledby="${by}" data-entity="${P}.${key}" data-pref="${key}">`;
  h += `<h3 class="grp">Cadre de focus</h3>`
    + row('Active, première couleur', col('borderA', prefs.borderA), 'col.active_border : un dégradé de deux couleurs.')
    + row('Active, seconde couleur', col('borderB', prefs.borderB))
    + row('Angle du dégradé', rng('borderAngle', prefs.borderAngle, 0, 360, 5, '°'))
    + row('Inactive', col('borderInactive', prefs.borderInactive), 'col.inactive_border');
  h += `<h3 class="grp">Règles d’application</h3>`;
  wm.rules.forEach((r, i) => {
    const app = APPS.find(x => x[0] === r.app), noWs = r.ws == null || r.ws === '';
    h += `<div class="rule"><div class="rhead"><span class="asi" style="--app:${app?.[2] || TOKENS['ink-2']}">${app ? app[3]() : ''}</span><b id="${P}.r${i}.name">${app?.[1] || r.app}</b>`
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
  h += `<h3 class="grp">hyprland.conf</h3><pre class="conf" aria-label="Lignes écrites dans hyprland.conf">${configLines(wm.cfg, wm.rules, { resizeOnBorder: prefs.resizeOnBorder, border: { a: prefs.borderA, b: prefs.borderB, angle: prefs.borderAngle, inactive: prefs.borderInactive } }).join('\n')}</pre>`;
  return h;
}

// Réglages › Contrôles: the table of shortcuts (one registry, controls.js),
// the drift between the table and the user's hyprland.conf, and the signed
// block. c = { reg, conf, config, rec, lab } (rec: the chord being recorded;
// lab: the actions this lab runs).
const MOD_CAP = { SUPER: 'Super', CTRL: 'Ctrl', ALT: 'Alt', SHIFT: 'Shift' };
const KEY_CAP = { grave: '`', comma: ',', period: '.', equal: '=', minus: '-', slash: '/', semicolon: ';', Page_Up: 'PgUp', Page_Down: 'PgDn',
  BackSpace: '⌫', Return: '↵', Left: '←', Right: '→', Up: '↑', Down: '↓', Escape: 'Esc' };
const kbd = b => [...MOD_ORDER.filter(m => b.mods.includes(m)).map(m => MOD_CAP[m]), KEY_CAP[b.key] || b.key].map(k => `<kbd>${k}</kbd>`).join('');
const esc = t => String(t).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const STATE_LABEL = { owned: 'géré', adopted: 'adopté', external: 'externe', conflict: 'conflit', missing: 'manquant' };
function controlsPage(c) {
  const { reg, conf, config, rec, lab } = c;
  const blk = readBlock(conf), edited = blk.found && !blk.intact;
  const rows = classify(reg, parseBinds(conf)), stateOf = new Map(rows.filter(r => r.bind).map(r => [r.bind, r.state]));
  const drift = driftRows(reg, conf);
  const recNote = `<p class="recnote" role="status">${rec?.note ? esc(rec.note) : `Appuyez sur le raccourci, ${superName(c.labMod)} pour Super ; Échap annule.`}</p>`;
  let h = `<p class="note">Dans le labo, ${superName(c.labMod)} tient lieu de Super. Une ligne marquée « labo » agit ici ; les autres sont écrites pour Hyprland.</p>`;
  // the block and its signature
  h += `<h3 class="grp">Le bloc signé</h3><div class="blkst${edited ? ' bad' : ''}">${edited ? icon('alert-triangle') : icon('signature')}<span><b>${!blk.found ? 'Bloc absent' : edited ? 'Retouché à la main' : `Bloc intact · révision ${blk.rev}`}</b>`
    + `<small class="mono">sha256 ${esc((blk.sig || '').slice(0, 16))}…</small></span></div>`;
  if (edited) {
    h += `<ul class="edits" aria-label="Lignes retouchées">${handEdits(reg, conf, config).map(e => `<li class="${e.change}"><b aria-hidden="true">${e.change === 'added' ? '+' : '−'}</b><code>${esc(e.line)}</code><span class="sr">${e.change === 'added' ? 'ajoutée' : 'retirée'}</span></li>`).join('')}</ul>`
      + `<div class="acts"><button type="button" class="btn" tabindex="-1" data-entity="${P}.blk.import" data-ctl="import">Importer les retouches</button>`
      + `<button type="button" class="btn alt" tabindex="-1" data-entity="${P}.blk.rewrite" data-ctl="rewrite">Réécrire le bloc</button></div>`
      + `<p class="note">Rien n’est réécrit par-dessus une retouche : on l’importe dans la table, ou on réécrit le bloc.</p>`;
  } else h += `<div class="acts"><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.blk.hand" data-ctl="hand">Simuler une retouche</button></div>`;
  // the drift: the user's file against the table
  const count = s => rows.filter(r => r.state === s).length;
  h += `<h3 class="grp">Écarts avec hyprland.conf</h3><p class="counts">${['owned', 'adopted', 'external', 'conflict', 'missing'].map(s => `<span class="st st-${s}">${STATE_LABEL[s]} ${count(s)}</span>`).join('')}</p>`;
  if (!drift.length) h += `<p class="note">Aucun écart.</p>`;
  drift.forEach((r, j) => {
    const line = r.live ? `bind = ${modsOf(r.live.modmask).join(' ')}, ${r.live.key}, ${r.live.dispatcher}, ${r.live.arg}` : bindLine(reg, r.bind);
    const what = r.state === 'external' ? 'Une ligne de votre fichier, hors de la table.'
      : r.state === 'conflict' ? `Votre fichier lie ce raccourci autrement que la table (${esc(actionLabel(reg, r.bind.action, appName))}).` : 'Un raccourci de la table qu’Hyprland ne charge pas.';
    h += `<div class="drift"><span class="st st-${r.state}">${STATE_LABEL[r.state]}</span><code id="${P}.d${j}.line">${esc(line)}</code><small>${what}</small><div class="acts">`
      + (r.state !== 'missing' ? `<button type="button" class="btn" tabindex="-1" data-entity="${P}.d${j}.adopt" data-ctl="adopt" data-row="${j}" aria-describedby="${P}.d${j}.line">${r.state === 'conflict' ? 'Garder la vôtre' : 'Adopter'}</button>` : '')
      + (r.state === 'conflict' ? `<button type="button" class="btn alt" tabindex="-1" data-entity="${P}.d${j}.release" data-ctl="release" data-row="${j}" aria-describedby="${P}.d${j}.line">Libérer</button>` : '')
      + `</div></div>`;
  });
  // the receipts (9b, the v2's): each write of the block, read back, newest first
  const rc = c.receipts || [];
  h += `<h3 class="grp">Reçus</h3>` + (rc.length ? `<ol class="receipts" aria-label="Reçus">${rc.map(r => `<li><span class="mono">${esc(r.at)}</span><span>rév. ${r.rev} · ${r.n} raccourcis · ${r.bad} ${r.bad > 1 ? 'conflits' : 'conflit'} · ${esc(r.why)}</span></li>`).join('')}</ol>` : `<p class="note">Aucun reçu.</p>`);
  // the table, by group, and its search (the v2's, 8o): a name, an action id or keys
  h += `<h3 class="grp">La table</h3><input type="search" class="tf find" tabindex="-1" spellcheck="false" data-entity="${P}.ctlfilter" data-ctlfilter value="${esc(c.filter || '')}" aria-label="Chercher un raccourci" placeholder="Chercher : un nom, une action, des touches">`
    + `<p class="note" role="status" data-ctlnone hidden>Aucun raccourci ne correspond.</p>`;
  for (const [g, gl] of GROUPS) {
    const list = reg.binds.map((b, i) => [b, i]).filter(([b]) => reg.actions[b.action]?.group === g);
    if (!list.length) continue;
    h += `<section class="kgroup"><h3 class="grp">${gl}</h3>`;
    for (const [b, i] of list) {
      const st = stateOf.get(b), recording = rec && rec.index === i;
      h += `<div class="srow kb" data-q="${esc(`${b.action} ${chordLabel(b.mods, b.key)}`)}"><span class="sl" id="${P}.k${i}.name">${esc(actionLabel(reg, b.action, appName))}${lab.has(b.action) ? ' <i class="lab">labo</i>' : ''}${st && st !== 'owned' ? ` <span class="st st-${st}">${STATE_LABEL[st]}</span>` : ''}</span>`
        + `<span class="kbs"><button type="button" class="chord${recording ? ' rec' : ''}" tabindex="-1" data-entity="${P}.k${i}" data-ctl="record" data-bind="${i}" aria-pressed="${!!recording}" aria-label="Changer le raccourci : ${chordLabel(b.mods, b.key)}" aria-describedby="${P}.k${i}.name">${recording ? 'Appuyez…' : kbd(b)}</button>`
        + `<button type="button" class="sx" tabindex="-1" data-entity="${P}.k${i}.remove" data-ctl="unbind" data-bind="${i}" aria-label="Retirer le raccourci" aria-describedby="${P}.k${i}.name">${icon('x')}</button></span></div>`
        + (recording ? recNote : '');
    }
    h += `</section>`;
  }
  const free = Object.keys(reg.actions).filter(id => reg.actions[id].kind !== 'adopted' && !reg.binds.some(b => b.action === id));
  if (free.length) h += `<h3 class="grp">Nouveau raccourci</h3>` + row('Pour l’action', by => `<span class="addrule"><select tabindex="-1" aria-labelledby="${by}" data-entity="${P}.bindact" data-ctlact>${free.map(id => `<option value="${id}"${rec?.action === id ? ' selected' : ''}>${esc(actionLabel(reg, id, appName))}</option>`).join('')}</select>`
    + `<button type="button" class="btn" tabindex="-1" data-entity="${P}.bindadd" data-ctl="add"${rec && rec.index === -1 ? ' aria-pressed="true"' : ''}>${rec && rec.index === -1 ? 'Appuyez…' : 'Enregistrer'}</button></span>`) + (rec && rec.index === -1 ? recNote : '');
  h += macrosSection(c) + commandsSection(c);
  h += `<div class="acts"><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.ctlreset" data-ctl="reset">Rétablir la table d’origine</button></div>`;
  h += `<h3 class="grp">gnosix.conf</h3><pre class="conf blk" aria-label="Le bloc écrit dans hyprland.conf">${esc((conf.match(/^# gnosix:begin[\s\S]*?^# gnosix:end$/m) || [''])[0])}</pre>`;
  return h;
}

// The v2's macros and commands (8o, Q-16): edited here, in the one table. A
// change goes through the table: a new revision, the block written again.
const chordOf = (reg, id) => { const b = reg.binds.find(x => x.action === id); return b ? `<span class="mono">${esc(chordLabel(b.mods, b.key))}</span>` : '<em>Aucun raccourci</em>'; };
const fieldOf = (id, value, label, kind) => `<input type="text" class="tf${kind === 'ctlcmd' ? ' mono' : ''}" tabindex="-1" spellcheck="false" value="${esc(value)}" aria-label="${label}" data-entity="${P}.${id}.${kind}" data-${kind}="${id.replace(/^(mac|cmd)\./, '')}">`;
function macrosSection({ reg, hand = new Set() }) {
  const macros = Object.entries(reg.actions).filter(([, a]) => a.kind === 'macro');
  const steps = Object.keys(reg.actions).filter(id => !['macro', 'adopted'].includes(reg.actions[id].kind));
  let h = `<h3 class="grp">Macros</h3><p class="note">Une macro joue ses étapes l’une après l’autre. Son joker est une carte de la main ; déposé sur le bureau, sa première fenêtre s’ouvre là.</p>`;
  for (const [id, m] of macros) {
    const k = `mac.${id}`;
    h += `<div class="macro" role="group" aria-labelledby="${P}.${k}.title"><div class="mh"><span class="jicon" aria-hidden="true">${macroIcon(m.icon)}</span><span class="sr" id="${P}.${k}.title">Macro ${esc(m.name)}</span>`
      + fieldOf(k, m.name, 'Nom de la macro', 'ctlname')
      + `<button type="button" class="btn" tabindex="-1" data-entity="${P}.${k}.run" data-ctl="mrun" data-act="${id}">${icon('player-play')}<span>Jouer</span></button>`
      + `<span class="jk" id="${P}.${k}.jl">Joker dans le Deck</span><button type="button" class="ssw" role="switch" tabindex="-1" aria-checked="${hand.has('joker:' + id)}" aria-labelledby="${P}.${k}.jl" aria-describedby="${P}.${k}.title" data-entity="${P}.${k}.joker" data-ctl="mjoker" data-act="${id}"><i aria-hidden="true"></i></button>`
      + `<button type="button" class="sx" tabindex="-1" data-entity="${P}.${k}.del" data-ctl="mdel" data-act="${id}" aria-label="Supprimer la macro" aria-describedby="${P}.${k}.title">${icon('trash')}</button></div>`
      + `<ol class="steps" aria-label="Étapes">${m.steps.map((st, i) => `<li class="chip"><span>${esc(actionLabel(reg, st, appName))}</span><button type="button" class="sx" tabindex="-1" data-entity="${P}.${k}.s${i}" data-ctl="mstepdel" data-act="${id}" data-step="${i}" aria-label="Retirer l’étape ${i + 1}">${icon('x')}</button></li>`).join('')}</ol>`
      + `<span class="addrule"><select tabindex="-1" aria-label="Ajouter une étape" data-entity="${P}.${k}.add" data-ctlstep="${id}"><option value="">+ étape…</option>${steps.map(a => `<option value="${a}">${esc(actionLabel(reg, a, appName))}</option>`).join('')}</select></span>`
      + `<small class="note">Raccourci : ${chordOf(reg, id)}</small></div>`;
  }
  return h + `<div class="acts"><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.mac.new" data-ctl="mnew">${icon('plus')}<span>Nouvelle macro</span></button></div>`;
}
function commandsSection({ reg }) {
  let h = `<h3 class="grp">Commandes</h3><p class="note">Une commande est une ligne de shell ; son raccourci porte un repli (« || commande ») qui marche même si le shell est arrêté. Le labo ne lance rien : il ouvre l’app d’un programme connu, sinon il montre la commande.</p>`;
  for (const [id, a] of Object.entries(reg.actions).filter(([, x]) => x.kind === 'command')) {
    const k = `cmd.${id}`;
    h += `<div class="cmd" role="group" aria-labelledby="${P}.${k}.title"><span class="sr" id="${P}.${k}.title">Commande ${esc(a.name || id)}</span>` + fieldOf(k, a.name || id, 'Nom de la commande', 'ctlname') + fieldOf(k, a.cmd, 'Ligne de commande', 'ctlcmd')
      + `<button type="button" class="btn" tabindex="-1" data-entity="${P}.${k}.run" data-ctl="crun" data-act="${id}">${icon('terminal')}<span>Exécuter</span></button>`
      + `<button type="button" class="sx" tabindex="-1" data-entity="${P}.${k}.del" data-ctl="cdel" data-act="${id}" aria-label="Supprimer la commande" aria-describedby="${P}.${k}.title">${icon('trash')}</button>`
      + `<small class="note">Raccourci : ${chordOf(reg, id)}</small></div>`;
  }
  h += `<div class="acts"><button type="button" class="btn alt" tabindex="-1" data-entity="${P}.cmd.new" data-ctl="cnew">${icon('plus')}<span>Nouvelle commande</span></button></div>`;
  h += `<h3 class="grp">Lanceurs</h3>`;
  for (const [id, a] of Object.entries(reg.actions).filter(([, x]) => x.kind === 'launch'))
    h += row(actionLabel(reg, id, appName), () => fieldOf(`cmd.${id}`, a.cmd, `Commande de repli : ${actionLabel(reg, id, appName)}`, 'ctlcmd'));
  return h;
}

// The table's search, on the page as drawn (its own language): a row shows
// when its name, its action id or its keys hold the text; a group with no
// row left hides. A paint: the page keeps its size (it scrolls).
export function filterTable(root) {
  const f = root?.querySelector('[data-ctlfilter]');
  if (!f) return;
  const q = f.value.trim().toLowerCase();
  let shown = 0;
  for (const g of root.querySelectorAll('.kgroup')) {
    let any = false;
    for (const r of g.querySelectorAll('.srow.kb')) { const ok = !q || `${r.textContent} ${r.dataset.q}`.toLowerCase().includes(q); r.hidden = !ok; any ||= ok; shown += ok; }
    g.hidden = !any;
  }
  const none = root.querySelector('[data-ctlnone]');
  if (none) none.hidden = shown > 0;
}

export function settingsHTML(panelId, page, ctx) {
  const head = `<div class="sethead"><h2 id="${panelId}.name">Réglages</h2><button type="button" class="sx" tabindex="-1" data-entity="${panelId}.close" data-close aria-label="Fermer les Réglages">${icon('x')}</button></div>`;
  // a category never splits across two columns of the nav
  const nav = SET_CATS.map(([, label, pages]) => `<div class="cat"><h3>${label}</h3>${pages.map(p =>
    `<button type="button" class="nv" tabindex="-1" data-entity="${panelId}.nav.${p}" data-page="${p}" aria-current="${p === page ? 'page' : 'false'}">${PAGE[p][1]()}<span>${PAGE[p][0]}</span>${LAB_PAGES.includes(p) && p !== 'lab' ? '<i class="lab">labo</i>' : ''}</button>`).join('')}</div>`).join('');
  return `<nav class="setnav" aria-label="Pages des Réglages">${head}${nav}</nav><div class="setpage" data-page="${page}" data-voice="${pageVoice(page)}" role="region" aria-labelledby="${panelId}.title">${pageHTML(page, { ...ctx, pid: panelId })}</div>`;
}
