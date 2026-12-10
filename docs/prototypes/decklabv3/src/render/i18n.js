// The lab speaks French and English. The French text is the key: a string
// rendered through tr() is translated whole, and the dictionary is the only
// place a translation lives (no per-call key to invent, no key to drift).
// A phrase that is not in the dictionary stays as it is, which the QA catches
// in English by scanning the visible text for French.

const EN = {
  // applications, modules, outputs
  'Fichiers': 'Files', 'Navigateur': 'Browser', 'Musique': 'Music', 'Discussion': 'Chat',
  'Réglages': 'Settings', 'Courrier': 'Mail', 'Calculatrice': 'Calculator',
  'Applications': 'Applications', 'Photos': 'Photos', 'Notes': 'Notes',
  'Espaces de travail': 'Workspaces', 'Horloge': 'Clock', 'État du système': 'System status',
  'Moniteur principal': 'Main monitor', 'Moniteur portrait': 'Portrait monitor', 'Cache': 'Stash',
  // Bar tabs and session
  'Agenda': 'Calendar', 'Espaces': 'Workspaces', 'Réglages rapides': 'Quick settings',
  'Verrouiller': 'Lock', 'Veille': 'Sleep', 'Fermer la session': 'Log out',
  'Redémarrer': 'Reboot', 'Éteindre': 'Power off', 'Déverrouiller': 'Unlock',
  'Session verrouillée': 'Session locked', ' · simulé dans le labo': ' · simulated in the lab',
  // workspaces and status
  'Espace ': 'Workspace ', ' fenêtre': ' window', ' fenêtres': ' windows', 'vide': 'empty',
  'Connecté à ': 'Connected to ', 'Coupé': 'Off', 'Ne pas déranger': 'Do not disturb',
  'Muet': 'Muted', 'Baisser le volume': 'Volume down', 'Monter le volume': 'Volume up',
  'son coupé': 'muted', 'secteur': 'AC power', 'Bluetooth activé': 'Bluetooth on',
  'Bluetooth coupé': 'Bluetooth off', 'Wi-Fi coupé': 'Wi-Fi off', 'Aucune notification': 'No notifications',
  // sheets, cards, surfaces
  'Groupe de fenêtres': 'Window group',
  'Espace entre fenêtres': 'Gap between windows', 'Marge d’écran': 'Screen margin',
  'Garder le sens des partages': 'Preserve split direction', 'Partage au plus près du curseur': 'Split at the nearest edge',
  'Côté de la nouvelle fenêtre': 'Side of a new window', 'Part de la fenêtre maîtresse': 'Master share',
  'Place de la maîtresse': 'Master position', 'Curseur': 'Cursor', 'Centre': 'Centre', 'Bas': 'Bottom', 'Bord': 'Border',
  'Règles d’application': 'Application rules', 'Retirer la règle': 'Remove the rule', 'Flottante': 'Floating',
  'Largeur': 'Width', 'Hauteur': 'Height', 'Épinglée': 'Pinned', 'Suit l’espace affiché.': 'Follows the shown workspace.',
  'Sans y aller': 'Silently', 'Espace de travail': 'Workspace', 'Aucun': 'None', 'Spécial': 'Special', 'Nouvelle règle pour': 'New rule for', 'Ajouter': 'Add',
  'Lignes écrites dans hyprland.conf': 'Lines written in hyprland.conf', 'Redimensionner au bord': 'Resize on border',
  'Au clavier : Alt+Ctrl+flèches.': 'From the keyboard: Alt+Ctrl+arrows.',
  'Ouvrir': 'Open', 'Nouvelle fenêtre': 'New window', 'Épingler au Deck': 'Pin to the Deck',
  'Ranger dans la cache': 'Put in the stash', 'Désarmer partout': 'Disarm everywhere', 'Désarmer': 'Disarm',
  'Actions de ': 'Actions for ', 'La cache est vide': 'The stash is empty', 'Ressortir ': 'Take out ',
  'Panneaux de la Bar': 'Bar panels', 'Fermer': 'Close', 'Fermer les Réglages': 'Close Settings',
  'Pages des Réglages': 'Settings pages', 'Armer partout': 'Arm everywhere', 'Armer ici': 'Arm here',
  'Toutes les applications sont dans la main.': 'Every app is in the hand.',
  // settings: categories, pages
  'Apparence': 'Appearance', 'Connectivité': 'Connectivity', 'Système': 'System', 'À propos': 'About',
  'Fond d’écran et style': 'Wallpaper and style', 'Réseau': 'Network', 'Affichage': 'Display',
  'Alimentation': 'Power', 'Mises à jour': 'Updates', 'Langue et région': 'Language and region',
  'Verrouillage': 'Locking', 'Comportement': 'Behaviour', 'Dictée': 'Dictation', 'Extensions': 'Extensions',
  'Avancé': 'Advanced', 'Fenêtres': 'Windows', 'Mouvements': 'Motion', 'Contrôles': 'Controls',
  'Surfaces': 'Surfaces',
  // settings: controls, options, hints
  'Côté de la Bar': 'Bar side', 'Gauche': 'Left', 'Haut': 'Top', 'Droite': 'Right',
  'Délai avant de cacher': 'Delay before hiding', 'Délai de survol': 'Hover delay',
  'Panneaux des modules': 'Module panels', 'Une enveloppe': 'One envelope', 'Un par module': 'One per module',
  'Ouvrir un panneau': 'Open a panel', 'Au survol': 'On hover', 'Au clic': 'On click',
  'Réserver sa place': 'Reserve its space',
  'Au survol seulement : les fenêtres lui laissent sa bande.': 'On hover only: windows leave its band.',
  'Le curseur donne le clavier': 'The cursor gives the keyboard',
  'Le curseur reprend après une touche': 'The cursor takes back after a key',
  'Distance de reprise': 'Take-back distance',
  'Fenêtres, cartes, modules et éléments des surfaces.': 'Windows, cards, modules and surface items.',
  'Sinon, seulement en entrant dans un autre élément.': 'Otherwise, only when entering another element.',
  'Tout': 'All', 'Non': 'No', 'Toujours': 'Always',
  'La matière': 'The matter', 'Congé': 'Fillet', 'Arrondi': 'Round',
  'Rayon minimal des creux du contour.': 'Minimum radius of the outline hollows.',
  'Rayon minimal des bosses.': 'Minimum radius of the bumps.',
  'Marge autour des cartes': 'Margin around the cards', 'Disposition': 'Layout', 'sans bascule': 'no turn',
  'Page en construction dans le labo': 'Page under construction in the lab', 'Attend : ': 'Waiting for: ',
  'labo': 'lab',
  'Page propre au labo : elle n’existe pas dans le shell. Proposition pour Shell › ': 'Lab-only page: it does not exist in the shell. Proposal for Shell › ',
  'Sorties': 'Outputs',
  'Langue': 'Language', 'Le labo change de langue immédiatement.': 'The lab switches language immediately.',
  'La région et la disposition du clavier viendront avec le shell.': 'Region and keyboard layout will come with the shell.',
  'Chaque mouvement d’un objet entre deux lieux du shell est un contrat déclaré par ses deux bouts. Il garde sa forme : jamais de fondu.': 'Every motion of an object between two shell places is a contract declared by its two ends. It keeps its form: never a fade.',
  'decklabv3 · laboratoire du shell': 'decklabv3 · shell laboratory',
  'Disposition des sorties : ': 'Output layout: ', 'espace ': 'workspace ',
  // settings: what a page waits for
  'la teinte et l’opacité de la matière, la face des cartes.': 'the tint and opacity of the matter, the face of the cards.',
  'le choix du fond et des modules du bureau par sortie (comme le shell).': 'the wallpaper and desktop modules per output (as the shell).',
  'la batterie, les profils d’énergie et « rester éveillé ».': 'the battery, the power profiles and “stay awake”.',
  'ce que le labo pourrait simuler d’une mise à jour (rien pour l’instant).': 'what the lab could simulate of an update (nothing yet).',
  'le verrouillage à l’inactivité et ses délais.': 'idle locking and its delays.',
  'les applications par défaut et l’AppStack.': 'default applications and the AppStack.',
  'le bord du Deck, sa forme de cartes et la forme de la cache.': 'the Deck’s edge, its card form and the stash’s form.',
  'les politiques de fermeture de chaque surface.': 'the closing policy of each surface.',
  'la bulle simulée et ses trois formes.': 'the simulated bubble and its three forms.',
  'les mods, conçus mais pas construits ; un modèle de menace vient d’abord.': 'mods, designed but not built; a threat model comes first.',
  'la table des raccourcis et ses conflits.': 'the shortcut table and its conflicts.',
  'résolution, fréquence, échelle, rotation et position par sortie, avec « conserver ou annuler ».': 'resolution, refresh rate, scale, rotation and position per output, with “keep or revert”.',
  'la liste des réseaux simulés et leur connexion.': 'the list of simulated networks and their connection.',
  'les appareils simulés et leur appairage.': 'the simulated devices and their pairing.',
  'les sorties et entrées audio simulées.': 'the simulated audio outputs and inputs.',
  'les règles par application.': 'per-application rules.',
  // accessibility state
  'armée': 'armed', 'propre à cet écran': 'local to this screen', 'rangée': 'stashed',
  'en cours': 'running', 'épinglée': 'pinned', ' dans la pile': ' in the pile',
  // the readout
  'rév. ': 'rev. ', 'topologie ': 'topology ', 'violations ': 'violations ', 'forme ': 'shape ',
};

let lang = 'fr';

export const getLang = () => lang;
export function setLang(l) { lang = l === 'en' ? 'en' : 'fr'; }
export function tr(s) {
  if (lang !== 'en' || !s) return s;
  let out = String(s);
  // longest first so “Désarmer partout” is not caught by “Désarmer”
  for (const [fr, en] of KEYS) if (out.includes(fr)) out = out.split(fr).join(en);
  return out;
}
const KEYS = Object.entries(EN).sort((a, b) => b[0].length - a[0].length);
