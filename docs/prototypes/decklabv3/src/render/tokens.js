// The design tokens: the single grammar of decision D4. The page sets them as
// CSS variables at start, so the contrast checks run on the very values drawn.
export const TOKENS = Object.freeze({
  bg: '#0b0b0e', surface: '#131317', 'surface-2': '#1c1c22', 'win-bar': '#202027', win: '#1a1a20',
  ink: '#e5e1e7', 'ink-2': '#bdb9c6', primary: '#c2c1ff', tertiary: '#f5b2e0', ivory: '#f3efe4', 'card-ink': '#3b3830', 'on-primary': '#16162a',
  'r-card': '5px', 'r-control': '8px', 'r-surface': '18px',
  't-xs': '11px', 't-s': '12.5px', 't-m': '14px', 't-l': '16px',
});
// What text sits on what, and the ratio it needs (4.5 text, 3 non-text UI).
export const CONTRAST_PAIRS = [
  ['ink', 'surface', 4.5, 'texte des surfaces'],
  ['ink-2', 'surface', 4.5, 'texte secondaire des surfaces'],
  ['ink-2', 'surface-2', 4.5, 'texte secondaire sur une sélection'],
  ['ink-2', 'win-bar', 4.5, 'titre de fenêtre'],
  ['ink', 'surface-2', 4.5, 'entrée de menu survolée'],
  ['card-ink', 'ivory', 4.5, 'nom sur une carte'],
  ['on-primary', 'primary', 4.5, 'texte sur la couleur primaire (jour courant, commutateur)'],
  ['primary', 'surface', 3, 'anneau de focus sur la matière'],
  ['primary', 'win', 3, 'bordure active'],
];
export function applyTokens(root) {
  for (const [k, v] of Object.entries(TOKENS)) root.style.setProperty('--' + k, v);
}
