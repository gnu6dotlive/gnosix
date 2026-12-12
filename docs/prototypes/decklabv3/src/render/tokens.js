// One material vocabulary, translated from gnosix.ds for this dark lab.
// Controls are cuts and ridges in this surface; their states never add CSS motion.
export const TOKENS = Object.freeze({
  bg: '#111418', surface: '#191d22', 'surface-slate': '#0d1218', 'surface-2': '#252b31', 'win-bar': '#20262d', win: '#171b20',
  ink: '#f7f3ed', 'ink-2': '#a1a6ad', primary: '#ff6a00', 'primary-hi': '#ff8e40', 'primary-deep': '#c95400',
  tertiary: '#8da982', info: '#87a0f4', alert: '#f26367', warn: '#f5a524',
  'on-primary': '#111418', ivory: '#f7f3ed', 'card-ink': '#111418',
  well: '#0d1013', 'well-edge': '#30373e', edge: '#454c54', 'edge-soft': '#30373e', 'edge-light': '#717a83',
  'edge-warm': '#a1a6ad', 'edge-warm-light': '#d7dadf',
  'line-soft': 'rgba(247,243,237,.08)', 'line-light': 'rgba(247,243,237,.14)',
  'overlay-lock': 'rgba(17,20,24,.88)', 'shadow-card': '0 3px 10px rgba(0,0,0,.35)',
  'shadow-held': '0 8px 20px rgba(0,0,0,.45)', 'shadow-key': 'inset 0 -2px 0 rgba(0,0,0,.3)',
  'alert-well': '#3b2224', 'info-well': '#202a3e', 'success-well': '#202e27',
  'app-files': '#7aa2f7', 'app-terminal': '#9ece6a', 'app-code': '#bb9af7', 'app-browser': '#ff9e64',
  'app-music': '#f7768e', 'app-chat': '#2ac3de', 'app-settings': '#e0af68', 'app-photos': '#f5c2e7',
  'app-notes': '#a6e3a1', 'app-mail': '#89b4fa', 'app-calc': '#fab387', 'app-appstack': '#ff8e40', 'app-joker': '#f5b2e0',
  wallpaper: '#20262d',
  // the v2's wallpaper (v2:template.html:37): warm light pools over a dark
  // ground, and a dot weave; the matter is this, blurred and tinted
  'wp-1': '#8a6a3e', 'wp-2': '#5b4426', 'wp-3': '#b08a55', 'wp-4': '#3d2e1c', 'wp-5': '#2a2016', 'wp-6': '#1b150e', 'wp-dot': 'rgba(0,0,0,.18)',
  // 8v: the red suits (♦ ♥) on an ivory face and on a dark one
  'suit-red': '#b3261e', 'suit-red-dark': '#ffb4ab',
  // a tile and a dark card face stay dark in both themes (the apps' colours
  // are their icons, and those need the dark ground)
  tile: '#252b31', 'tile-ink': '#f7f3ed', 'tile-edge': '#454c54',
  'r-card': '6px', 'r-control': '6px', 'r-surface': '20px', 'r-window': '10px',
  'r-app-icon': '8px', 'r-badge': '4px', 'r-pip': '30%', 'r-dot': '50%',
  't-xs': '11px', 't-s': '12.5px', 't-m': '14px', 't-l': '16px',
  sans: '"Space Grotesk", ui-sans-serif, system-ui, sans-serif',
  mono: '"IBM Plex Mono", ui-monospace, SFMono-Regular, Menlo, monospace',
});

// The v2's ivory tint as a full light theme (Q-34): the same names, light
// values; it switches the whole lab (no fade). The apps' colours, the cards'
// ivory face and ink, and the tiles keep theirs.
export const IVORY = Object.freeze({
  bg: '#e9e4da', surface: '#f4efe6', 'surface-slate': '#e4e7e9', 'surface-2': '#e4ddd0', 'win-bar': '#e9e3d8', win: '#faf7f1',
  ink: '#1b1a20', 'ink-2': '#57534d', primary: '#a84300', 'primary-hi': '#c25200', 'primary-deep': '#8a3700',
  tertiary: '#3c6633', info: '#2f4fae', alert: '#b3261e', warn: '#855600',
  'on-primary': '#ffffff',
  well: '#ebe5da', 'well-edge': '#c9c1b3', edge: '#b3ab9d', 'edge-soft': '#d3ccbf', 'edge-light': '#958d80',
  'edge-warm': '#8f887c', 'edge-warm-light': '#6c675f',
  'line-soft': 'rgba(27,26,32,.08)', 'line-light': 'rgba(27,26,32,.14)',
  'overlay-lock': 'rgba(233,228,218,.9)', 'shadow-card': '0 3px 10px rgba(60,48,30,.22)',
  'shadow-held': '0 8px 20px rgba(60,48,30,.3)', 'shadow-key': 'inset 0 -2px 0 rgba(60,48,30,.14)',
  'alert-well': '#f6dcdb', 'info-well': '#dfe5f6', 'success-well': '#dce8d5',
  wallpaper: '#d8d0c1',
  'wp-1': '#e6c596', 'wp-2': '#cfae7c', 'wp-3': '#f1dbb3', 'wp-4': '#c2a67e', 'wp-5': '#dacbb1', 'wp-6': '#ebe3d5', 'wp-dot': 'rgba(60,48,30,.08)',
});
export const THEMES = Object.freeze({ dark: TOKENS, ivory: Object.freeze({ ...TOKENS, ...IVORY }) });

// Text uses 4.5:1; state and focus marks use 3:1 against their local material.
export const CONTRAST_PAIRS = [
  ['ink', 'surface', 4.5, 'texte de surface'],
  ['ink-2', 'surface', 4.5, 'texte secondaire'],
  ['ink', 'surface-slate', 4.5, 'texte sur la matière ardoise'],
  ['ink-2', 'surface-slate', 4.5, 'texte secondaire sur l’ardoise'],
  ['ink-2', 'surface-2', 4.5, 'texte secondaire dans un creux'],
  ['ink-2', 'win-bar', 4.5, 'titre de fenêtre'],
  ['ink', 'surface-2', 4.5, 'texte d’un contrôle creusé'],
  ['card-ink', 'ivory', 4.5, 'nom sur une carte'],
  ['suit-red', 'ivory', 4.5, 'coin rouge d’une carte'],
  ['suit-red-dark', 'tile', 4.5, 'coin rouge d’une face sombre'],
  ['tile-ink', 'tile', 4.5, 'nom sur une face sombre'],
  ['on-primary', 'primary', 4.5, 'texte sur la bosse active'],
  ['primary', 'surface', 4.5, 'texte sélectionné sur la matière'],
  ['primary', 'well', 4.5, 'texte sélectionné dans un creux'],
  ['primary', 'win', 3, 'bord actif'],
  ['tertiary', 'success-well', 4.5, 'état adopté'],
  ['info', 'info-well', 4.5, 'état externe'],
  ['alert', 'alert-well', 4.5, 'état en conflit'],
  ['alert', 'surface-2', 3, 'icône en conflit'],
  ['warn', 'surface', 4.5, 'état d’avertissement'],
  ...['files', 'terminal', 'code', 'browser', 'music', 'chat', 'settings', 'photos', 'notes', 'mail', 'calc', 'appstack', 'joker']
    .map(app => ['card-ink', `app-${app}`, 3, `icône ${app}`]),
  // a tile (8v): the app's colour is the icon, on the dark square
  ...['files', 'terminal', 'code', 'browser', 'music', 'chat', 'settings', 'photos', 'notes', 'mail', 'calc', 'appstack', 'joker']
    .map(app => [`app-${app}`, 'tile', 3, `icône ${app} sur une tuile`]),
];

export function applyTokens(root, theme = 'dark') {
  for (const [k, v] of Object.entries(THEMES[theme] || TOKENS)) root.style.setProperty('--' + k, v);
}
