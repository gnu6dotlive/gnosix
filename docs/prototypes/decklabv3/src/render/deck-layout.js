// The Deck's row of cards along its side, as pure geometry. Targets come from
// the pointer (the hover wave); the view eases its animated state towards them
// (a motion: the shape follows, nothing is renegotiated). Values are v2's.

// A row by default (Q-20, the v2's and the shell's): `fan` turns the hand
// into the v2's fan (arc, maxRot, centerLift).
export const DECK = Object.freeze({ ta: 48, na: 67, gap: 10, pad: 10, magnify: 1.5, reach: 2.5, fan: false, maxRot: 9, arc: 0.6, centerLift: 12, radius: 5 });

// The card's forms (8v, the v2's `cardDims`): a tile is square, a card 1.4
// times as tall, a tarot card 1.75 times; the size is the card's width.
export const CARD_FORMS = ['tile', 'playing', 'tarot'];
export const CARD_SIZE = [36, 72];
export function cardDims(form = 'playing', size = DECK.ta) {
  return form === 'tile' ? [size, size] : [size, Math.round(size * (form === 'tarot' ? 1.75 : 1.4))];
}
// The row's options from the settings (Réglages › Deck): the form, the size,
// the wave's magnification and the composition with its fan.
// On a left or right edge the cards stay upright (v2:src/ui/02-deck.js:109):
// their height runs along the side, their width across it.
export function deckOptions(p = {}, vert = false) {
  const [w, h] = cardDims(p.cardForm, p.cardSize ?? DECK.ta), [ta, na] = vert ? [h, w] : [w, h];
  return { ...DECK, ta, na, pad: p.deckPad ?? DECK.pad, magnify: p.magnify ?? DECK.magnify, reach: p.reach ?? DECK.reach, fan: p.composition === 'fan', arc: p.fanArc ?? DECK.arc, maxRot: p.fanRot ?? DECK.maxRot, centerLift: p.fanLift ?? DECK.centerLift, radius: p.cardForm === 'tile' ? 12 : DECK.radius };
}

// ---- the modules' form (Q-33, the v2's `moduleForm`) ----
// tokens (round, the default), cards (the hand's size), one menu token that
// lists them, or « selon la place »: tokens while the Deck has room, the menu
// once the hand and the cache take more than `ctxShare` of its length.
export const MODULE_FORMS = ['tokens', 'cards', 'menu', 'context'];
export const TOKEN_MIN = 32;   // the deckmodule's minimum target (scene/kinds.js)
export function moduleForm(p = {}, crowd = 0, len = Infinity, o = DECK) {
  const f = p.moduleForm || 'tokens';
  if (f !== 'context') return f;
  return crowd * (o.ta + o.gap) > len * (p.ctxShare ?? 0.55) ? 'menu' : 'tokens';
}
// a token is round: v2 0.66 of the card's smaller side, never under the
// minimum target (a v3 guard-rail)
export function tokenSize(p = {}, o = DECK) {
  return Math.max(TOKEN_MIN, Math.round(Math.min(o.ta, o.na) * (p.tokScale ?? 0.66)));
}

// Each card's target { s, rot (degrees), lift } for a pointer at pointerU along
// the side (null: no hover). `fanned` says which cards the fan takes (the
// hand: the modules and the cache stay straight, v2 `02-deck.js:167`).
// `o.sizes` gives an item its own size [along, across, round] (a module's
// token, v2 `itemSize`); the others take the row's.
const along = (o, i) => o.sizes?.[i]?.[0] ?? o.ta;
export function deckTargets(n, len, pointerU, o = DECK, gaps = null, fanned = null) {
  const gap = i => gaps?.[i] ?? o.gap, pitch = o.ta + o.gap;
  let total = 0; for (let i = 0; i < n; i++) total += along(o, i); for (let i = 0; i < n - 1; i++) total += gap(i);
  const start = (len - total) / 2;
  const fan = Array.from({ length: n }, (_, i) => !!o.fan && (!fanned || !!fanned[i]));
  const order = fan.map((f, i) => f ? i : -1).filter(i => i >= 0), mid = (order.length - 1) / 2;
  let at = start;
  return Array.from({ length: n }, (_, i) => {
    const u0 = at + along(o, i) / 2;
    at += along(o, i) + gap(i);
    const d = pointerU == null ? Infinity : Math.abs(pointerU - u0) / pitch;
    const k = Math.max(0, 1 - d / o.reach);
    if (!fan[i]) return { s: 1 + (o.magnify - 1) * k * k, rot: 0, lift: 0 };
    const t = mid ? (order.indexOf(i) - mid) / mid : 0;
    return { s: 1 + (o.magnify - 1) * k * k, rot: o.maxRot * o.arc * t, lift: o.centerLift * o.arc * (1 - t * t) };
  });
}

// Cards { u, v, a, b, r, th } in the side's frame from the animated states:
// magnified cards push their neighbours, the row stays centred.
export function deckGeometry(states, len, o = DECK, gaps = null) {
  const gap = i => gaps?.[i] ?? o.gap;
  const widths = states.map((st, i) => along(o, i) * st.s);
  let total = widths.reduce((x, y) => x + y, 0); for (let i = 0; i < states.length - 1; i++) total += gap(i);
  let u = (len - total) / 2;
  return states.map((st, i) => {
    const z = o.sizes?.[i], a = widths[i] / 2, b = (z?.[1] ?? o.na) * st.s / 2;
    const card = { u: u + a, v: o.pad + st.lift + b, a, b, r: z?.[2] ? Math.min(a, b) : o.radius * st.s, th: -st.rot * Math.PI / 180 };
    u += widths[i] + gap(i);
    return card;
  });
}

// Which card the pointer is over (index or -1), on the side's frame.
export function cardAt(cards, u, v) {
  for (let i = cards.length - 1; i >= 0; i--) {
    const c = cards[i];
    if (Math.abs(u - c.u) <= c.a && v >= c.v - c.b && v <= c.v + c.b) return i;
  }
  return -1;
}

// ---- between the Deck's groups (Q-10 C, tranche 8l) ----
// The hand, the module cards and the cache are groups. No line separates them
// (the v2's `sep` is gone): either a named space, a wider gap the matter still
// bridges (the profile's closing fills it), or a groove, a gap wide enough
// that the closing leaves a shallow valley in the matter's top: about 10 px
// at the default fillet. Both come out of the one shape; neither is drawn.
export const DECK_GROUPS = ['space', 'groove'];
export const GROUP_SPACE = 8;
const groupOf = kind => kind === 'card' ? 'hand' : kind === 'stash' ? 'stash' : 'modules';
export function groupGaps(kinds, mode, { fillet, margin }, o = DECK) {
  const wide = mode === 'groove' ? 1.3 * fillet + 2 * margin : o.gap + GROUP_SPACE;
  return kinds.slice(0, -1).map((k, i) => groupOf(k) !== groupOf(kinds[i + 1]) ? wide : o.gap);
}

