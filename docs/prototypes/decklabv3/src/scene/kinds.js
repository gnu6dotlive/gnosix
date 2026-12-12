// The kinds of entity in the lab's scene, in in.gnu6's vocabulary (entities,
// containment, attachment, occlusion, safe regions). What follows from a kind
// is declared here once: its accessible role, its keyboard region, its minimal
// target (the safe region the topology protects), where it may live (within)
// and what it may come out of (attachedTo). A renderer projects these; it never
// decides them (in.gnu6 CONTRACT §3).

export const KINDS = Object.freeze({
  bar:      { role: 'toolbar',  region: 'bar',      minTarget: 0,  within: null },
  module:   { role: 'button',   region: 'bar',      minTarget: 32, within: 'bar' },
  // a running app's icon in the Bar (the v2's tray): its menu shows, mutes, quits
  trayitem: { role: 'button',   region: 'bar',      minTarget: 32, within: 'bar' },
  deck:     { role: 'toolbar',  region: 'deck',     minTarget: 0,  within: null },
  card:     { role: 'button',   region: 'deck',     minTarget: 32, within: 'deck' },
  deckmodule: { role: 'button', region: 'deck',     minTarget: 32, within: 'deck' },
  stash:    { role: 'button',   region: 'deck',     minTarget: 32, within: 'deck' },
  // the modules' menu token (Q-33, the v2's « bouton + menu »): it stands for
  // the Deck's modules, which it lists in a sheet; it is not a module itself
  modmenu:  { role: 'button',   region: 'deck',     minTarget: 32, within: 'deck' },
  sheet:    { role: 'menu',     region: 'surface',  minTarget: 24, within: null, attachedTo: ['card', 'stash', 'modmenu'] },
  envelope: { role: 'dialog',   region: 'surface',  minTarget: 24, within: null, attachedTo: ['bar'] }, // the panel of the module it follows (no tabs, Q-04 B)
  panel:    { role: 'dialog',   region: 'surface',  minTarget: 24, within: null, attachedTo: ['bar', 'deck', 'module'] },
  appstack: { role: 'dialog',   region: 'surface',  minTarget: 24, within: null, attachedTo: ['deck'] },
  // a toast: a new notification, out of the Bar's rail for a while; it is no
  // keyboard surface (the notification centre keeps it, and a live region says it)
  toast:    { role: null,       region: 'notice',   minTarget: 0,  within: null, attachedTo: ['bar'] },
  window:   { role: null,       region: 'windows',  minTarget: 0,  within: null },
});

// The fields that never change the topology: a transaction touching only these
// is a paint (review v3 · 04, minimal transactions). Every other field counts
// as topological, so a forgotten field costs a recomputation, never a stale shape.
// A panel's page is paint: its size is measured once, over every page, at open.
export const PAINT_FIELDS = Object.freeze(['title', 'icon', 'armed', 'badge', 'label', 'state', 'page']);

export function entityErrors(e, entities) {
  const k = KINDS[e.kind];
  if (!k) return [`${e.id}: unknown kind ${e.kind}`];
  const errors = [];
  if (typeof e.output !== 'string') errors.push(`${e.id}: no output`);
  if (k.within) {
    const host = entities[e.within];
    if (!host || host.kind !== k.within) errors.push(`${e.id}: must be within a ${k.within}`);
    else if (host.output !== e.output) errors.push(`${e.id}: within ${host.id} on another output`);
  }
  if (k.attachedTo) {
    const host = entities[e.attachedTo];
    if (!host || !k.attachedTo.includes(host.kind)) errors.push(`${e.id}: must come out of a ${k.attachedTo.join(' or ')}`);
    else if (host.output !== e.output) errors.push(`${e.id}: attached to ${host.id} on another output`);
  }
  return errors;
}
