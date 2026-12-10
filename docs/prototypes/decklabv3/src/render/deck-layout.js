// The Deck's row of cards along its side, as pure geometry. Targets come from
// the pointer (the hover wave); the view eases its animated state towards them
// (a motion: the shape follows, nothing is renegotiated). Values are v2's.

export const DECK = Object.freeze({ ta: 48, na: 67, gap: 10, pad: 10, magnify: 1.5, reach: 2.5, maxRot: 9, arc: 0.6, centerLift: 12, radius: 5 });

// Each card's target { s, rot (degrees), lift } for a pointer at pointerU along
// the side (null: no hover).
export function deckTargets(n, len, pointerU, o = DECK) {
  const pitch = o.ta + o.gap, total = n * o.ta + (n - 1) * o.gap, start = (len - total) / 2;
  const mid = (n - 1) / 2;
  return Array.from({ length: n }, (_, i) => {
    const u0 = start + i * pitch + o.ta / 2;
    const d = pointerU == null ? Infinity : Math.abs(pointerU - u0) / pitch;
    const k = Math.max(0, 1 - d / o.reach);
    const t = mid ? (i - mid) / mid : 0;
    return { s: 1 + (o.magnify - 1) * k * k, rot: o.maxRot * o.arc * t, lift: o.centerLift * o.arc * (1 - t * t) };
  });
}

// Cards { u, v, a, b, r, th } in the side's frame from the animated states:
// magnified cards push their neighbours, the row stays centred.
export function deckGeometry(states, len, o = DECK) {
  const widths = states.map(st => o.ta * st.s);
  const total = widths.reduce((x, y) => x + y, 0) + (states.length - 1) * o.gap;
  let u = (len - total) / 2;
  return states.map((st, i) => {
    const a = widths[i] / 2, b = o.na * st.s / 2;
    const card = { u: u + a, v: o.pad + st.lift + b, a, b, r: o.radius * st.s, th: -st.rot * Math.PI / 180 };
    u += widths[i] + o.gap;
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
