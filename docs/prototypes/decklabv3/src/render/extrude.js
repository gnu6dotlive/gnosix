// The extrusion of a surface out of its module (10 · M2, Q-38, Q-40).
//
// A surface is matter that grows out of where it comes from: its neck starts
// at the module's footprint and widens, its depth starts at the matter's edge
// and rises, each key on its own spring. A new target (the surface migrates to
// another module, or grows) keeps every key's motion; closing aims every key
// back at the module's footprint, and the surface is gone only once it has
// come back whole. Content is never faded: the matter carries it or uncovers
// it (the view clips it to the drawn block).
//
// The law is in.gnu6's (EXTRUDE-01, embedded under src/vendor/in-gnu6 and held
// to its lock): this module only speaks the lab's words over it — the style
// names of the setting, the shell's named springs, a side box whose depth is
// called `top`.
//
// Styles (Q-40, a setting): « pousse » neck and depth together; « tige » the
// depth first at the module's width, then the neck; « nappe » the neck along
// the edge first, then the depth. Closing runs the same style backwards.
// Pure: no DOM.

import { springConfig } from '../motion/spring.js';
import { Extrusion, contentClip as clipAlong } from '../vendor/in-gnu6/extrusion.js';

export const EXTRUDE_STYLES = Object.freeze(['pousse', 'tige', 'nappe']);
export const EXTRUDE_CONTENT = Object.freeze(['porte', 'decouvre']);
const STYLE = Object.freeze({ pousse: 'together', tige: 'depthFirst', nappe: 'alongFirst' });

// keys: { along: ['a', 'b'], depth: 'top' } — every value in px of the side frame;
// config: a named spring of the shell or { stiffness, damping, mass }
export function createExtrusion(src, dst, keys, config) {
  return new Extrusion(src, dst, springConfig(config), keys);
}

// a new place to stand (or the way home): every key keeps its motion
export function retarget(x, next = {}) { return x.retarget(next); }

// a surface that changes without moving (no glide): there at once, at rest
export function jump(x, place) { return x.jump(place); }

export function setConfig(x, config) { return x.setConfig(springConfig(config)); }

export const current = x => x.current();
export const velocity = x => x.velocity();

// one frame: the targets by the style, then every spring
export function stepExtrusion(x, dt, { style = 'pousse', reduced = false } = {}) {
  return x.step(dt, { style: STYLE[style] ?? STYLE.pousse, reduced });
}

// the content's clip: the part of the content box (its final place, or carried
// with the matter) that lies inside the drawn block, as insets from each side
// of the box, in the side frame (along a→b, across bottom→top)
export function contentClip(box, drawn, pad, carry) {
  return clipAlong(box, { a: drawn.a, b: drawn.b, depth: drawn.top }, pad, carry);
}
