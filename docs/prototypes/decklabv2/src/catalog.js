// Sample desktop content: apps, categories (suits), what each window shows.
// Everything here is an example; nothing is read from the machine.

export const CATEGORIES = ['internet', 'dev', 'media', 'system'];
export const SUITS = { internet: ['♦', true], dev: ['♠', false], media: ['♥', true], system: ['♣', false] };

export const APPS = [
  ['files', 'Fichiers', 'Files', 'folder', 'system', '#e7bf72'],
  ['terminal', 'Terminal', 'Terminal', 'terminal-2', 'dev', '#8bdde7'],
  ['code', 'VS Code', 'VS Code', 'brand-vscode', 'dev', '#7fb3ff'],
  ['firefox', 'Firefox', 'Firefox', 'brand-firefox', 'internet', '#ff9a57'],
  ['chrome', 'Chrome', 'Chrome', 'brand-chrome', 'internet', '#e0b93c'],
  ['discord', 'Discord', 'Discord', 'brand-discord', 'internet', '#8f9bff'],
  ['spotify', 'Spotify', 'Spotify', 'brand-spotify', 'media', '#3fbf6f'],
  ['blender', 'Blender', 'Blender', 'brand-blender', 'media', '#ff9a3c'],
  ['mail', 'Courrier', 'Mail', 'mail', 'internet', '#a5a3f5'],
  ['photos', 'Photos', 'Photos', 'photo', 'media', '#e58fc8'],
  ['calc', 'Calculatrice', 'Calculator', 'calculator', 'system', '#8d8a97'],
  ['camera', 'Caméra', 'Camera', 'camera', 'media', '#e57373'],
  ['github', 'GitHub Desktop', 'GitHub Desktop', 'brand-github', 'dev', '#b9b6c4'],
  ['games', 'Jeux', 'Games', 'device-gamepad-2', 'media', '#56b87a'],
  ['notes', 'Notes', 'Notes', 'note', 'system', '#d9b44a'],
  ['monitor', 'Moniteur', 'Monitor', 'activity', 'system', '#7fd1a9'],
].map(([id, fr, en, icon, cat, color]) => ({ id, name: { fr, en }, icon, cat, color }));
export const APP = Object.fromEntries(APPS.map(a => [a.id, a]));

// Apps that live in the tray while they run.
export const TRAY_APPS = ['discord', 'spotify'];

export const MODULE_CARDS = [
  { id: 'mod:appstack', mod: 'appstack', icon: 'layout-grid', action: 'appstack.toggle' },
  { id: 'mod:controls', mod: 'controls', icon: 'adjustments-horizontal', action: 'controls.open' },
  { id: 'mod:settings', mod: 'settings', icon: 'settings', action: 'settings.open' },
  { id: 'mod:mic', mod: 'mic', icon: 'microphone', action: 'dictation.toggle' },
];
