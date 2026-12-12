// Accessibility from the model (review v3 · 03): one keyboard order, from the
// topology; Escape on a stack of surfaces per output; names composed from the
// entity's state; contrast measured on the design tokens. Pure: the view only
// applies what this returns.

import { KINDS } from '../scene/kinds.js';
import { isHorizontal } from '../topology/rail.js';
import { tr } from '../render/i18n.js';

// Regions in Tab order: the open surface first (it is where the action is),
// then the Bar, the Deck, the windows. Within a region the arrows move.
export const REGION_ORDER = ['surface', 'bar', 'deck', 'windows'];
const SURFACE_KINDS = Object.keys(KINDS).filter(k => KINDS[k].region === 'surface');

const sorted = list => list.sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || a.id.localeCompare(b.id));

// The surfaces open on an output, bottom to top (the order they opened in).
export function surfaceStack(scene, output) {
  return Object.values(scene.entities)
    .filter(e => e.output === output && SURFACE_KINDS.includes(e.kind))
    .sort((a, b) => (a.openedAt ?? 0) - (b.openedAt ?? 0) || a.id.localeCompare(b.id));
}

// ---- light dismiss (Q-02 A, tranche 8i) ----
// What a press closes: every open surface, on every output, that the press is
// not in (the light dismiss of the HTML popover). `ids` are the entities under
// the press, innermost first. A press on a surface's own opener is left to the
// click, which toggles or switches it: a sheet's card, the card a panel came
// out of, the Bar's modules for the envelope, the AppStack's Deck card.
export function openersOf(scene, s) {
  const all = Object.values(scene.entities);
  // (a module moved into the Deck opens the envelope too: it is its returnTo)
  if (s.kind === 'envelope') return [...all.filter(e => e.kind === 'module' && e.output === s.output).map(e => e.id), s.returnTo].filter(Boolean);
  if (s.kind === 'appstack') return all.filter(e => (e.kind === 'deckmodule' || e.kind === 'module') && e.module === 'appstack' && e.output === s.output).map(e => e.id);
  if (s.kind === 'sheet') return [s.attachedTo];
  return [s.anchor, s.returnTo].filter(Boolean);
}
export function lightDismiss(scene, ids) {
  const out = [];
  for (const o of Object.keys(scene.outputs)) for (const s of surfaceStack(scene, o)) {
    const keep = [s.id, ...openersOf(scene, s)];
    if (!ids.some(id => keep.includes(id) || id.startsWith(s.id + '.'))) out.push(s);
  }
  return out;
}

// The focusable items of each region of an output, and the axis its arrows use.
export function regions(scene, output, opts = {}) {
  const items = opts.items || {};
  const out = scene.outputs[output];
  const ents = Object.values(scene.entities).filter(e => e.output === output);
  const bar = ents.find(e => e.kind === 'bar'), deck = ents.find(e => e.kind === 'deck');
  const top = surfaceStack(scene, output).at(-1);
  const list = {
    surface: top ? (items[top.id] || []) : [],
    bar: bar ? sorted(ents.filter(e => e.within === bar.id)).map(e => e.id) : [],
    // (a module the menu token stands for is reached through its menu, Q-33)
    deck: deck ? sorted(ents.filter(e => e.within === deck.id && !e.inMenu)).map(e => e.id) : [],
    windows: items.windows || [],
  };
  const axis = {
    surface: (top && opts.axes?.[top.id]) || 'vertical',
    bar: out && isHorizontal(out.rail) ? 'horizontal' : 'vertical',
    deck: deck && (deck.edge === 'left' || deck.edge === 'right') ? 'vertical' : 'horizontal',
    windows: 'both',
  };
  return REGION_ORDER.filter(r => list[r].length).map(r => ({ region: r, items: list[r], axis: axis[r], owner: r === 'surface' ? top.id : null }));
}

const KEYS = {
  vertical: { ArrowDown: 1, ArrowUp: -1 },
  horizontal: { ArrowRight: 1, ArrowLeft: -1 },
  both: { ArrowDown: 1, ArrowUp: -1, ArrowRight: 1, ArrowLeft: -1 },
};

// One key on the keyboard model. state: { region, index, memory: { region: index } }.
// Returns { state, focus (entity id or null), intents (to dispatch) }.
export function key(scene, output, state, k, opts = {}) {
  const regs = regions(scene, output, opts);
  const memory = { ...(state.memory || {}) };
  let ri = regs.findIndex(r => r.region === state.region);
  const res = (region, index, intents = []) => {
    const r = regs.find(x => x.region === region);
    if (!r) return { state: { region: null, index: 0, memory }, focus: null, intents };
    const i = Math.max(0, Math.min(r.items.length - 1, index));
    memory[region] = i;
    return { state: { region, index: i, memory }, focus: r.items[i], intents };
  };
  if (k === 'Tab' || k === 'Shift+Tab') {
    if (!regs.length) return { state, focus: null, intents: [] };
    const d = k === 'Tab' ? 1 : -1;
    const next = regs[ri < 0 ? (d > 0 ? 0 : regs.length - 1) : (ri + d + regs.length) % regs.length];
    return res(next.region, memory[next.region] ?? 0);
  }
  if (k === 'Escape') {
    const top = surfaceStack(scene, output).at(-1);
    if (top) {
      // close the top surface, and give the focus back to what it came out of
      const back = (top.returnTo && scene.entities[top.returnTo]) ? top.returnTo : top.attachedTo;
      const host = regs.find(r => r.items.includes(back));
      const after = host ? res(host.region, host.items.indexOf(back), [{ type: 'entity.remove', id: top.id }]) : { state: { region: null, index: 0, memory }, focus: null, intents: [{ type: 'entity.remove', id: top.id }] };
      after.focus = back || null;
      return after;
    }
    return { state: { region: null, index: 0, memory }, focus: null, intents: [] };
  }
  if (ri < 0) return { state, focus: null, intents: [] };
  // the region may have shrunk since the last key (a card disarmed): the
  // place is clamped first, so an arrow moves from where the focus can be
  const r = regs[ri], d = KEYS[r.axis][k], at = Math.min(state.index, r.items.length - 1);
  if (d) return res(r.region, (at + d + r.items.length) % r.items.length);
  if (k === 'Home') return res(r.region, 0);
  if (k === 'End') return res(r.region, r.items.length - 1);
  return { state: { ...state, index: at }, focus: r.items[at], intents: [] };
}

// ---- names -------------------------------------------------------------------
// The accessible name of an entity, composed from its state (R2, R3).
export function accessibleName(e) {
  const mod = e.kind === 'module' || e.kind === 'deckmodule';
  if (mod && e.module === 'status' && e.state) {
    const s = e.state, parts = [];
    if ('wifi' in s) parts.push(s.wifi ? `Wi-Fi ${s.wifi}` : 'Wi-Fi coupé');
    if (s.bt !== undefined) parts.push(s.bt ? 'Bluetooth activé' : 'Bluetooth coupé');
    if (s.volume !== undefined) parts.push(s.muted ? 'son coupé' : `volume ${s.volume} %`);
    if (s.power) parts.push(s.power);
    return tr(parts.join(', '));
  }
  if (mod && e.module === 'notifs') {
    const n = e.state?.count || 0;
    return tr(`${e.label}, ${n ? `${n} ${n > 1 ? 'notifications' : 'notification'}` : 'aucune'}${e.state?.dnd ? ', ne pas déranger' : ''}`);
  }
  if (mod && e.module === 'clock' && e.title) return tr(`${e.label}, ${e.title}`);
  // a joker says it is one (8o)
  if (e.kind === 'card' && e.macro) return tr(`${e.label}, joker`);
  // a pile of the cache names its app, or « Autres » (8q)
  if (e.kind === 'stash' && e.title) return tr(`${e.label}, ${e.title}`);
  return tr(e.label || e.title || e.id);
}
export function accessibleDescription(e) {
  const s = e.state || {}, parts = [];
  if (s.armed) parts.push('armée');
  if (s.local) parts.push('propre à cet écran');
  if (s.stashed) parts.push('rangée');
  if (s.count > 1) parts.push(`${s.count} dans la pile`);
  if (s.running) parts.push('en cours');
  if (s.pinned) parts.push('épinglée');
  return tr(parts.join(', '));
}

// ---- contrast (WCAG 2.1) ---------------------------------------------------
const lin = c => { c /= 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
export function luminance(hex) {
  const h = hex.replace('#', ''), n = h.length === 3 ? h.split('').map(x => x + x).join('') : h;
  const [r, g, b] = [0, 2, 4].map(i => parseInt(n.slice(i, i + 2), 16));
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}
export function contrast(a, b) {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}
