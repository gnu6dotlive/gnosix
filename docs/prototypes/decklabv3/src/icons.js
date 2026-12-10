// Tabler outline icons (the only icon set: gnos-icons). The build inlines every
// icon named as icon(<name>) anywhere in src/, from crates/gnos-icons, and stops
// on an unknown name. Outside the page (node tests) the table is empty.
export const ICONS = globalThis.__ICONS || {};
export function icon(name) {
  const d = ICONS[name];
  if (!d) {
    // in the page every name is inlined by the build; a miss is a bug
    if (globalThis.__ICONS) console.error(`unknown icon ${name}`);
    return '';
  }
  return `<svg class="ti" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="${d}"/></svg>`;
}
