// in.gnu6 src/topology/extrusion.ts at bc7b91d3342c67b13034994dd263dafff5e66670, types stripped, imports to siblings. Do not edit: re-vendor (tools/vendor-in-gnu6.mjs).
import { AnalyticSpring, validSpring } from './spring-analytic.js';
                                                  

/**
 * The extrusion of a surface out of where it comes from.
 *
 * A surface (a panel, a sheet, a menu) is matter that grows out of its source:
 * its neck starts at the source's footprint along the side and widens, its
 * depth starts at the matter's edge and rises, each on its own analytic spring.
 * A new target (the surface moves to another source, or grows) keeps every
 * key's motion; closing aims every key back at the footprint, and the surface
 * is gone only once it has come back whole. Content is never faded: the matter
 * carries it or uncovers it (`contentClip`).
 *
 * Styles: `together` moves the neck and the depth at once; `depthFirst` raises
 * the depth at the source's width, then widens the neck; `alongFirst` widens the
 * neck along the edge, then raises the depth. Closing runs the style backwards.
 *
 * An extrusion is one more contributor of the matter (`extrusionContributor`):
 * the matter engine draws it, the oracle checks it.
 *
 * Donor: the decklab prototype (`decklabv3/src/render/extrude.js`), receipt in
 * `docs/provenance/donor-decklab-extrusion-20261211.md`.
 */

                                                                      
export const EXTRUSION_STYLES                            = ["together", "depthFirst", "alongFirst"];

/** Which keys run along the side, and which one runs into the frame. */
                                                  
                      
           
 

/** A place: one number per key. */
                                                        

/** The simplest place along one side: the neck spans [a, b], the depth runs into the frame. */
                                                        
export const NECK_KEYS                                     = { along: ["a", "b"], depth: "depth" };

                                                                                 
                   
                              
                 
                                                     
                
  

/** A staged group starts once the leading one has come this far, from 0 to 1. */
export const EXTRUSION_STAGE = 0.6;
/** Every key lands within a quarter pixel, then exactly. */
export const EXTRUSION_EPSILON = 0.25;
/** A target that moves less than this is the same target: it does not restart the staging. */
const SAME_TARGET = 0.25;

const copy =                   (keys              , place          )           => {
  const out = {}            ;
  for (const k of keys) out[k] = place[k];
  return out;
};

/**
 * An extrusion over any keys: a surface with a neck at its source and a body
 * farther along (an envelope) has four keys along the side and one depth.
 */
export class Extrusion                                         {
           keys                  ;
                   all              ;
                   springs                           ;
  src          ;
  dst          ;
  closing = false;
          from          ;

  constructor(src          , dst          , config              , keys                   ) {
    this.keys = keys ?? (NECK_KEYS                               );
    this.all = [...this.keys.along, this.keys.depth];
    if (new Set(this.all).size !== this.all.length)
      throw new RangeError("an extrusion's keys are distinct");
    this.springs = {}                             ;
    for (const k of this.all)
      this.springs[k] = new AnalyticSpring(config, src[k], EXTRUSION_EPSILON);
    this.src = copy(this.all, src);
    this.dst = copy(this.all, dst);
    this.from = copy(this.all, src);
  }

  current()           {
    const out = {}            ;
    for (const k of this.all) out[k] = this.springs[k].value;
    return out;
  }

  velocity()           {
    const out = {}            ;
    for (const k of this.all) out[k] = this.springs[k].velocity;
    return out;
  }

  /** A new place to stand, a new footprint, or the way home: every key keeps its motion. */
  retarget(next                                                       )       {
    const src = next.src ?? this.src;
    const dst = next.dst ?? this.dst;
    const closing = next.closing ?? this.closing;
    const goalBefore = this.closing ? this.src : this.dst;
    const goalAfter = closing ? src : dst;
    const turned =
      closing !== this.closing ||
      this.all.some((k) => Math.abs(goalAfter[k] - goalBefore[k]) > SAME_TARGET);
    this.src = copy(this.all, src);
    this.dst = copy(this.all, dst);
    if (turned) this.from = this.current();
    this.closing = closing;
    return this;
  }

  /** Stand at a place at once, at rest: a surface that changes without moving (no glide). */
  jump(place          )       {
    for (const k of this.all) this.springs[k].snap(place[k]);
    this.from = copy(this.all, place);
    return this;
  }

  setConfig(config              )       {
    if (!validSpring(config)) throw new RangeError("a spring needs positive stiffness and mass");
    for (const k of this.all) this.springs[k].config = config;
    return this;
  }

  /** How far a group of keys has come from where it turned, toward `to`, from 0 to 1. */
          progress(keys              , to          )         {
    let left = 0;
    let whole = 0;
    for (const k of keys) {
      left += Math.abs(this.springs[k].value - to[k]);
      whole += Math.abs(this.from[k] - to[k]);
    }
    return whole < 0.5 ? 1 : Math.max(0, Math.min(1, 1 - left / whole));
  }

  /** One frame: the targets by the style, then every spring by `dt` seconds. */
  step(dt        , options                                                = {})                    {
    const style = options.style ?? "together";
    const reduced = options.reduced ?? false;
    const goal = this.closing ? this.src : this.dst;
    const home = this.closing ? this.dst : this.src;
    const { along, depth } = this.keys;
    // opening, the leading group goes first; closing, the other one leads back
    const lead =
      style === "depthFirst"
        ? this.closing
          ? "along"
          : "depth"
        : style === "alongFirst"
          ? this.closing
            ? "depth"
            : "along"
          : null;
    let alongTo = goal;
    let depthTo = goal;
    if (lead === "depth" && this.progress([depth], goal) < EXTRUSION_STAGE) alongTo = home;
    if (lead === "along" && this.progress(along, goal) < EXTRUSION_STAGE) depthTo = home;
    for (const k of along) this.springs[k].aim(alongTo[k]);
    this.springs[depth].aim(depthTo[depth]);
    for (const k of this.all) this.springs[k].advance(dt, reduced);
    const settled = this.all.every(
      (k) => this.springs[k].settled && this.springs[k].value === goal[k],
    );
    return {
      ...this.current(),
      settled,
      grown: !this.closing && settled,
      gone: this.closing && settled,
    };
  }
}

/** The extrusion as one more contributor of the matter, for the side it grows from. */
export function extrusionContributor(place                )                    {
  const u0 = Math.min(place.a, place.b);
  const u1 = Math.max(place.a, place.b);
  return { u0, u1, edge: Math.max(0, place.depth) };
}

/** A content box in the side's frame: [a, b] along the side, `bottom` to `top` across it (top is farther in). */
                          
            
            
                 
              
 

                              
                                                                                     
                
                                                                                         
            
            
              
                 
 

/**
 * The content's clip: the part of the content box (at its final place, or carried
 * with the matter's edge) that lies inside the drawn matter, `pad` in from it.
 * Carried, the content never passes below its own foot, the edge it comes out of.
 */
export function contentClip(
  box         ,
  drawn                ,
  pad        ,
  carry         ,
)              {
  const shift = carry ? drawn.depth - pad - box.top : 0;
  const top = box.top + shift;
  return {
    shift,
    a: Math.max(0, drawn.a + pad - box.a),
    b: Math.max(0, box.b - (drawn.b - pad)),
    top: Math.max(0, top - (drawn.depth - pad)),
    bottom: Math.max(0, -shift),
  };
}
