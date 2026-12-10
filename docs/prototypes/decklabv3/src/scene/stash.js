// The cache's piles, pure (tranche 8q, Q-15).
//
// Ported from the v2, not reinvented (`v2:src/ui/02-deck.js` `stashItems`):
//   pile    one pack, always one card wide (the v3 until 8q)
//   perApp  one pile per app, in the order of their first fold, capped at
//           `cap` piles: past the cap, the last pile is « + » and holds the rest
// The v2's other forms (sleeve, spines, row) are not ported (Q-15). A pile is a
// card of the Deck; the windows it holds are listed by its own sheet.

export const STASH_FORMS = ['pile', 'perApp'];
export const STASH_CAP = { min: 2, max: 8, def: 4 };

// items: [{ id, app }] in fold order (the last folded last). Returns the piles
// [{ key, ids, top, count }] in Deck order; key is 'all', an app, or '+'.
// An empty cache is one empty pile: the card that says it is empty, and where
// a window card is dropped.
export function stashPiles(items, form = 'pile', cap = STASH_CAP.def) {
  if (form !== 'perApp' || !items.length) return [pileOf('all', items)];
  const c = Math.max(STASH_CAP.min, Math.min(STASH_CAP.max, Math.round(+cap) || STASH_CAP.def));
  const apps = [...new Set(items.map(o => o.app))];
  const keep = apps.length > c ? apps.slice(0, Math.max(1, c - 1)) : apps;
  const piles = keep.map(a => pileOf(a, items.filter(o => o.app === a)));
  const rest = items.filter(o => !keep.includes(o.app));
  if (rest.length) piles.push(pileOf('+', rest));
  return piles;
}
function pileOf(key, list) {
  return { key, ids: list.map(o => o.id), top: list.length ? list[list.length - 1].app : null, count: list.length };
}

// A pile's entity id on an output: the one pack keeps the cache's id.
export const pileId = (output, key) => key === 'all' ? `stash.${output}` : `stash.${output}.${key === '+' ? 'more' : key}`;

// The pile that holds (or would hold) an app's window.
export function pileFor(piles, app) {
  return piles.find(p => p.key === app) || piles.find(p => p.key === '+' || p.key === 'all') || piles[0] || null;
}
