// The dictation (8x): the microphone's card, its states and its bubble, as
// pure functions. The place of the bubble is the shell's, ported as is
// (shell:crates/gnos-ux-gpui/src/dictation_bubble.rs, DICTATION-UX-02); its
// motion is Q-21: it grows, its parts are uncovered by a cut, the dot
// breathes by its scale. Nothing here fades.

// The bubble's forms (Réglages › Dictée), the shell's order: the companion
// follows the pointer (the default), the other two are anchored.
export const BUBBLE_FORMS = ['companion', 'card', 'corner'];
// Space kept between the bubble and what it stands beside.
export const BUBBLE_GAP = 12;
// The companion's distance from the pointer's tip (the shell's tunable).
export const POINTER_GAP = [8, 48];
// The surface (shell:desktop_layer.rs:49): its width, padding and header.
export const BUBBLE = Object.freeze({ w: 420, pad: 12, header: 28, lines: 3, line: 20 });

// The card's states (HANDY-03): the card shows only what a publisher
// published; with none, a click is refused and a notice says why.
export const FACES = ['unavailable', 'idle', 'recording', 'transcribing'];
export const dictFace = (publisher, state) => !publisher ? 'unavailable' : state === 'recording' || state === 'transcribing' ? state : 'idle';
export const isLive = face => face === 'recording' || face === 'transcribing';
// what a click asks: a toggle, or nothing (and why)
export const activation = face => face === 'unavailable' ? { refused: 'no_publisher' } : { toggle: true };
// the toggle's next state: idle → recording → transcribing; a toggle while
// transcribing is the publisher's to decide (Handy cancels it): back to idle
export const nextState = state => state === 'recording' ? 'transcribing' : state === 'transcribing' ? 'idle' : 'recording';

// Where the bubble stands on one output, or null when it is not there.
// input: { form, free: [l, t, r, b], pointer: [x, y] | null, startedHere,
// card: [x, y, w, h] | null, deckOnTop, deckBeside: true (left) | false
// (right) | null, size: [w, h], pointerGap, sides: [right, below] | null }
// → { x, y, growsDown, rightOfPointer }
export function place(i) {
  const [left, top, right, bottom] = i.free, [w, h] = i.size;
  const clampX = x => Math.max(Math.min(x, right - BUBBLE_GAP - w), left + BUBBLE_GAP);
  const clampY = y => Math.max(Math.min(y, bottom - BUBBLE_GAP - h), top + BUBBLE_GAP);
  const at = (x, y, growsDown, rightOfPointer = true) => ({ x, y, growsDown, rightOfPointer });
  const corner = () => {
    // beside a Deck on a side edge: the top corner away from it
    if (i.deckBeside != null) return at(clampX(i.deckBeside ? right - BUBBLE_GAP - w : left + BUBBLE_GAP), clampY(top + BUBBLE_GAP), true);
    const x = right - BUBBLE_GAP - w;
    return i.deckOnTop ? at(clampX(x), clampY(bottom - BUBBLE_GAP - h), false) : at(clampX(x), clampY(top + BUBBLE_GAP), true);
  };
  if (i.form === 'card' || i.form === 'corner') {
    if (!i.startedHere) return null;
    if (i.form === 'corner' || !i.card) return corner();
    const [cx, cy, cw, ch] = i.card;
    if (i.deckBeside != null) return at(clampX(i.deckBeside ? cx + cw + BUBBLE_GAP : cx - BUBBLE_GAP - w), clampY(cy), true);
    const x = clampX(cx + cw / 2 - w / 2);
    return i.deckOnTop ? at(x, Math.max(cy + ch + BUBBLE_GAP, top + BUBBLE_GAP), true) : at(x, Math.min(cy - BUBBLE_GAP - h, bottom - BUBBLE_GAP - h), false);
  }
  // the companion: below and right of the tip by default; a side that does
  // not fit gives way to the other; a side already taken is kept while it fits
  if (!i.pointer) return null;
  const [px, py] = i.pointer, gap = i.pointerGap;
  const fitsRight = px + gap + w <= right - BUBBLE_GAP, fitsLeft = px - gap - w >= left + BUBBLE_GAP;
  const fitsBelow = py + gap + h <= bottom - BUBBLE_GAP, fitsAbove = py - gap - h >= top + BUBBLE_GAP;
  const [wasRight, wasBelow] = i.sides || [true, true];
  const onRight = wasRight ? fitsRight || !fitsLeft : !fitsLeft && fitsRight;
  const below = wasBelow ? fitsBelow || !fitsAbove : !fitsAbove && fitsBelow;
  return at(clampX(onRight ? px + gap : px - gap - w), clampY(below ? py + gap : py - gap - h), below, onRight);
}

// The typewriter (the shell's): a steady pace that speeds up with the
// backlog; a shorter target (the publisher replacing its text) is taken at
// once, and so is everything under reduced motion.
export const TYPE_MIN_CPS = 45;
export const TYPE_CATCH_UP_S = 0.35;
export function typewriterStep(shown, target, dt, instant) {
  if (instant || !Number.isFinite(shown) || target <= shown) return target;
  const rate = Math.max(TYPE_MIN_CPS, (target - shown) / TYPE_CATCH_UP_S);
  return Math.min(shown + rate * Math.max(0, dt), target);
}

// The listening dot's breath (Q-21: its scale, not its opacity): one cycle
// every 1.4 s between full size and 55 %; still under reduced motion.
export const PULSE_PERIOD_S = 1.4;
export function breath(seconds, reduced) {
  if (reduced || !Number.isFinite(seconds)) return 1;
  const phase = ((seconds / PULSE_PERIOD_S) % 1 + 1) % 1;
  return 0.55 + 0.45 * (0.5 + 0.5 * Math.cos(2 * Math.PI * phase));
}

// The parts' turns in the opening (the shell's spans): the header, then the
// timer, then the text; closing retraces them, the text leaving first. Q-21:
// the value is how much of the part is uncovered, never an opacity.
export const SPANS = Object.freeze({ header: [0.15, 0.5], timer: [0.3, 0.5], text: [0.45, 0.55] });
export function stagger(openness, start, span) {
  if (span <= 0) return openness >= start ? 1 : 0;
  return Math.min(1, Math.max(0, (openness - start) / span));
}

// The content's inset in a rounded surface (concentric rule): five eighths
// of the effective radius, at least 16 px.
export const contentInset = (radius, height) => Math.max(Math.max(0, Math.min(radius, height / 2)) * 0.625, 16);

// The simulated publisher's text (the lab has no Handy): phrases published
// about once a second, as Handy does.
export const SCRIPT = {
  fr: ['Bonjour à toutes et à tous,', ' voici le point de la semaine.', ' Le Deck porte maintenant la carte du micro,', ' et la bulle suit le pointeur', ' sans jamais couvrir la Bar.'],
  en: ['Hello everyone,', ' here is this week’s update.', ' The Deck now carries the microphone card,', ' and the bubble follows the pointer', ' without ever covering the Bar.'],
};
// the text published after n ticks
export const scriptText = (lang, n) => (SCRIPT[lang] || SCRIPT.fr).slice(0, Math.max(0, n)).join('');
// the timer, m:ss
export const elapsed = s => `${Math.floor(Math.max(0, s) / 60)}:${String(Math.floor(Math.max(0, s)) % 60).padStart(2, '0')}`;
