//! SHELL-FIELD-01B: the frame, the Bar and the surfaces out of them painted
//! as one shape.
//!
//! The shell used to be painted in pieces: the frame's four strips and its
//! corner fillets, its inner shadow along the bare frame, then each surface's
//! own hull on top (`paint_popout_hull`). Under a translucent surface the
//! frame's shadow showed through, and every piece had its own antialiased
//! edge: the joints read as layers laid side by side.
//!
//! Here the shell is one signed distance field (`gnos_ux_surface`'s
//! `ShellField`): the frame's hollow, with every revealed surface joined to it
//! by a smooth union whose radius is the fillet. It is filled as one path (the
//! output with the hollow's edge as its hole), so there is no internal edge,
//! and its inner shadow runs along that same edge, around the surfaces too.
//! The surfaces' views then paint only their content.
//!
//! The contour is traced when the surfaces move (about 2 ms for an output
//! with four surfaces out) and reused while nothing moves.
//! Receipt: `GNOS_UX_SHELL_FIELD`.

mod material_gpu;

use crate::bar_popout_host::PopoutFrame;
use crate::product_shell_material::{ShellBorder, ShellMaterial};
use crate::rail_topology::RailSide;
use crate::surface_prefs::{MaterialPrefs, Tint};
use crate::theme::rgba;
use gnos_ux_surface::grammar::Point2;
use gnos_ux_surface::grammar::shell_field::{FieldBox, ShellField};
use gpui::{Bounds, Corners, PathBuilder, Pixels, RenderImage, Window, point, px};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// The colour the field paints this frame (0: the field is off). A surface's
/// view leaves its hull to the field when it would paint this same colour;
/// a surface with its own opacity is not in the field and paints its hull.
static FIELD_COLOUR: AtomicU32 = AtomicU32::new(0);

/// The grid the edge is traced on, in pixels.
const CELL: f32 = 4.0;
/// The mockup's one-pixel contour light: `--edge-mix = edgeLight * 22%` of
/// the ink (`edgeLight` 0.36 on the Agnosix default palette, gnu6/desk
/// `src/render/main.js`). The WebGL matter composites that line over the
/// matter and the wallpaper along the shell's contour; it paints no shadow
/// into the hollow.
pub const EDGE_LIGHT_MIX: f32 = 0.36 * 0.22;
const EDGE_INK: [u8; 3] = [0xf7, 0xf3, 0xed];
/// The fillet joining a revealed surface to the frame; ADR-001 makes it a
/// preference (Advanced › Matière › Congé), default 30 (`JOINT_FILLET`).
fn joint_fillet() -> f32 {
    joint_fillet_for(&crate::surface_prefs::current())
}

/// The joint fillet for an explicit preference set.
#[cfg(feature = "component-lab")]
pub fn joint_fillet_for(prefs: &crate::surface_prefs::SurfacePrefs) -> f32 {
    prefs.shape.joint_fillet_px as f32
}

/// Whether the shell is painted as one shape (the operator's material,
/// Settings › Shell › Surfaces).
pub fn enabled() -> bool {
    enabled_for(&crate::surface_prefs::current())
}

/// The shell-field choice for an explicit preference set.
#[cfg(feature = "component-lab")]
pub fn enabled_for(prefs: &crate::surface_prefs::SurfacePrefs) -> bool {
    prefs.material.shell_field
}

/// A revealed surface as a member of the field: its visible part, pushed
/// into the rail by its radius so its joint is all fillet.
pub fn member(frame: &PopoutFrame) -> FieldBox {
    let v = frame.visible;
    let r = v.radius().max(crate::reference_bar::border_rounding());
    let (mut l, mut t, mut rt, mut b) = (v.left(), v.top(), v.right(), v.bottom());
    match frame.side {
        RailSide::Left => l -= r,
        RailSide::Right => rt += r,
        RailSide::Top => t -= r,
        RailSide::Bottom => b += r,
    }
    FieldBox::new(l, t, rt, b, r)
}

/// A surface given as its rectangle (a drawer, Settings): each side flush
/// with the frame's hollow, or past it, reaches into the frame by its radius,
/// so the field joins it there; the other sides stay its own rounded edge.
pub fn member_flush(
    (l, t, r, b): (f32, f32, f32, f32),
    hole: crate::product_shell_material::Rect,
) -> FieldBox {
    const FLUSH: f32 = 1.5;
    let radius = crate::reference_bar::border_rounding();
    let reach = |side: f32, edge: f32, outward: f32| {
        if (side - edge) * outward >= -FLUSH {
            side + outward * radius
        } else {
            side
        }
    };
    FieldBox::new(
        reach(l, hole.x0, -1.0),
        reach(t, hole.y0, -1.0),
        reach(r, hole.x1, 1.0),
        reach(b, hole.y1, 1.0),
        radius,
    )
}

/// V-009 (ADR-023): the travelling Bar's arms as members of the shell field.
/// Each arm is clipped to the frame's hollow, exactly as the flat arm paint
/// clipped it (`frame_joint_path`), then pushed into the frame on its flush
/// sides by its radius, so the traced field joins it with the same fillet
/// and the material law paints the frame and its travelling rail as one
/// piece down to the corner.
pub fn bar_travel_members(
    arms: &[gnos_ux_surface::grammar::BarTransitionArm],
    hole: crate::product_shell_material::Rect,
) -> Vec<FieldBox> {
    arms.iter()
        .filter_map(|arm| {
            let l = arm.bounds.left().max(hole.x0);
            let t = arm.bounds.top().max(hole.y0);
            let r = arm.bounds.right().min(hole.x1);
            let b = arm.bounds.bottom().min(hole.y1);
            (r - l >= 1.0 && b - t >= 1.0).then(|| member_flush((l, t, r, b), hole))
        })
        .collect()
}

/// ADR-016: the stash drawer, attached under the Deck's handle, reaches back
/// into the Deck's base by its radius plus the gap between them, so the
/// field joins it with the same fillet as every other extrusion.
pub fn stash_drawer_member(
    drawer: blobin_ui_core::layout::Rect,
    base: blobin_ui_core::layout::Rect,
    grows_up: bool,
) -> FieldBox {
    let radius = crate::panel_rail::radius();
    let (l, t, r, b) = (
        drawer.x,
        drawer.y,
        drawer.x + drawer.width,
        drawer.y + drawer.height,
    );
    let (t, b) = if grows_up {
        let bridge = (base.y - b).max(0.0) + radius;
        (t, b + bridge)
    } else {
        let bridge = (t - (base.y + base.height)).max(0.0) + radius;
        (t - bridge, b)
    };
    FieldBox::new(l, t, r, b, radius)
}

/// DECK-FORM-01: a Deck of one material with the frame, as field members:
/// its base, flush with the frame (the field fills the joint with the
/// fillet), and its hump while the wave is up, a rounded box over the grown
/// cards reaching down into the base. With the AppStack out (`folded`),
/// the Deck and its grid are one box out of the frame.
pub fn deck_members(
    shape: &crate::deck::wave::DeckShape,
    folded: bool,
    hole: crate::product_shell_material::Rect,
) -> Vec<FieldBox> {
    let base = shape.base;
    let mut out = vec![member_flush(
        (base.x, base.y, base.x + base.width, base.y + base.height),
        hole,
    )];
    if folded {
        let b = shape.bounds;
        out.push(member_flush(
            (b.x, b.y, b.x + b.width, b.y + b.height),
            hole,
        ));
        return out;
    }
    // The hump rises on the side where the bounds pass the base: above or
    // below it, or beside it on a turned Deck (DECK-FORM-01D).
    let b = shape.bounds;
    let rises = [
        (base.y - b.y, HumpSide::Above),
        ((b.y + b.height) - (base.y + base.height), HumpSide::Below),
        (base.x - b.x, HumpSide::Left),
        ((b.x + b.width) - (base.x + base.width), HumpSide::Right),
    ];
    let (rise, side) = rises
        .into_iter()
        .fold((0.0_f32, HumpSide::Above), |best, r| {
            if r.0 > best.0 { r } else { best }
        });
    if rise <= 0.5 {
        return out;
    }
    let along = |c: &blobin_ui_core::layout::Rect| match side {
        HumpSide::Above | HumpSide::Below => (c.x, c.x + c.width),
        HumpSide::Left | HumpSide::Right => (c.y, c.y + c.height),
    };
    // A box from the middle of the base out to `far`, over `lo..hi` of the row.
    let (mx, my) = (base.x + base.width / 2.0, base.y + base.height / 2.0);
    let member_to = |far: f32, lo: f32, hi: f32, radius: f32| match side {
        HumpSide::Above => FieldBox::new(lo, far, hi, my, radius),
        HumpSide::Below => FieldBox::new(lo, my, hi, far, radius),
        HumpSide::Left => FieldBox::new(far, lo, mx, hi, radius),
        HumpSide::Right => FieldBox::new(mx, lo, far, hi, radius),
    };
    let mut far = match side {
        HumpSide::Above => b.y,
        HumpSide::Below => b.y + b.height,
        HumpSide::Left => b.x,
        HumpSide::Right => b.x + b.width,
    };
    // The label's tab, or the action sheet, is a member of its own where its
    // content is laid; the hump stops at the cards, under it.
    if let Some(clip) = shape.tab.as_ref().map(|t| t.clip) {
        let (near, end, depth) = match side {
            HumpSide::Above => (clip.y + clip.height, clip.y, clip.height),
            HumpSide::Below => (clip.y, clip.y + clip.height, clip.height),
            HumpSide::Left => (clip.x + clip.width, clip.x, clip.width),
            HumpSide::Right => (clip.x, clip.x + clip.width, clip.width),
        };
        far = near;
        if depth > 0.5 {
            let (lo, hi) = along(&clip);
            out.push(member_to(end, lo, hi, ((hi - lo) / 2.0).min(24.0)));
        }
    }
    let rise = match side {
        HumpSide::Above => base.y - far,
        HumpSide::Below => far - (base.y + base.height),
        HumpSide::Left => base.x - far,
        HumpSide::Right => far - (base.x + base.width),
    };
    if rise > 0.5 {
        // DECK-MOD-01: the modules' cards ride the wave too, so the hump
        // covers whatever grew, appcard or module.
        let grown_modules = shape
            .modules
            .iter()
            .map(|(_, c)| c)
            .filter(|c| c.width > crate::deck::current_look().card_w * 1.01);
        let (lo, hi) = shape
            .cards
            .iter()
            .zip(&shape.scales)
            .filter(|(_, s)| **s > 1.01)
            .map(|(c, _)| c)
            .chain(grown_modules)
            .map(along)
            .fold((f32::MAX, f32::MIN), |(l, h), (a, z)| (l.min(a), h.max(z)));
        if lo < hi {
            let pad = crate::deck::pad();
            let radius = (rise / 2.0 + pad).min(24.0);
            out.push(member_to(far, lo - pad, hi + pad, radius));
        }
    }
    out
}

/// Where the Deck's hump rises from its base.
#[derive(Clone, Copy)]
enum HumpSide {
    Above,
    Below,
    Left,
    Right,
}

/// The traced shell: the contour of its one piece.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShellShape {
    pub edge: Vec<Vec<Point2>>,
}

/// The shape, recomputed only when its inputs change.
#[derive(Debug, Default)]
pub struct ShellFieldCache {
    key: Option<String>,
    shape: ShellShape,
    /// The field behind the last traced shape, kept for the material paint.
    field: Option<ShellField>,
    /// The last material image and the look it was rendered for.
    material: Option<(String, Arc<RenderImage>)>,
    /// (members, edge loops) last receipted.
    reported: Option<(usize, usize)>,
}

impl ShellFieldCache {
    pub fn shape(
        &mut self,
        output: (f32, f32),
        border: &ShellBorder,
        members: &[FieldBox],
    ) -> &ShellShape {
        let hole = border.hole(output);
        let blend = joint_fillet();
        let key = format!(
            "{output:?}|{:.1},{:.1},{:.1},{:.1},{:.1}|{blend}|{}",
            hole.x0,
            hole.y0,
            hole.x1,
            hole.y1,
            border.radius,
            members
                .iter()
                .map(|m| format!("{:.1},{:.1},{:.1},{:.1}", m.left, m.top, m.right, m.bottom))
                .collect::<Vec<_>>()
                .join(";"),
        );
        if self.key.as_deref() != Some(key.as_str()) {
            let started = std::time::Instant::now();
            let field = ShellField {
                output,
                hollow: FieldBox::new(hole.x0, hole.y0, hole.x1, hole.y1, border.radius),
                members: members.to_vec(),
                blend,
                corner: border.corner,
            };
            let edge = field.contour(CELL);
            let continuous = edge.len() == 1;
            // One receipt per change of what the shell is made of, not per
            // frame of an extrusion.
            let summary = (members.len(), edge.len());
            if self.reported != Some(summary) {
                self.reported = Some(summary);
                println!(
                    "GNOS_UX_SHELL_FIELD output={:.0}x{:.0} members={} edge_loops={} continuous={continuous} points={} ms={:.2}",
                    output.0,
                    output.1,
                    members.len(),
                    edge.len(),
                    edge.iter().map(Vec::len).sum::<usize>(),
                    started.elapsed().as_secs_f64() * 1000.0
                );
            }
            self.shape = ShellShape { edge };
            self.field = Some(field);
            self.key = Some(key);
        }
        &self.shape
    }

    /// The material image for the current shell shape and the operator's
    /// material preferences, cached until either changes. It is the mockup's
    /// WebGL law (`gnu6/desk` `material-gl.js` / `material-law.js`) written a
    /// third time in Rust: wallpaper seen through the tint, the rim's light
    /// and glass, the grain, and the one-pixel edge line. The hollow stays
    /// transparent so the desktop layer's wallpaper shows through.
    pub fn material_image(
        &mut self,
        prefs: &MaterialPrefs,
        ivory: bool,
    ) -> Option<Arc<RenderImage>> {
        self.material_image_over(prefs, ivory, None)
    }

    /// V-009: the same material law over a prepared picture wallpaper
    /// (`photo` at the output's size, with its cache key): the picture is
    /// blurred and seen through the tint, its rim bends with the glass, the
    /// light and grain apply and the edge line is drawn; the hollow stays
    /// transparent so the desktop's picture shows through its window.
    pub fn material_image_photo(
        &mut self,
        prefs: &MaterialPrefs,
        ivory: bool,
        source_key: &str,
        photo: &image::RgbaImage,
    ) -> Option<Arc<RenderImage>> {
        self.material_image_over(prefs, ivory, Some((source_key, photo)))
    }

    fn material_image_over(
        &mut self,
        prefs: &MaterialPrefs,
        ivory: bool,
        photo: Option<(&str, &image::RgbaImage)>,
    ) -> Option<Arc<RenderImage>> {
        let field = self.field.as_ref()?;
        let key = match photo {
            Some((source, _)) => format!(
                "{}|{:?}|{ivory}|photo:{source}|gpu={}",
                self.key.as_deref().unwrap_or_default(),
                prefs,
                material_gpu::enabled()
            ),
            None => format!(
                "{}|{:?}|{ivory}|gpu={}",
                self.key.as_deref().unwrap_or_default(),
                prefs,
                material_gpu::enabled()
            ),
        };
        if let Some((cached, image)) = &self.material
            && cached == &key
        {
            return Some(image.clone());
        }
        let look = MaterialLook::derive(prefs, ivory);
        let blurred;
        let blurred_photo = match photo {
            Some((_, picture)) => {
                blurred = blurred_photo(picture, look.blur);
                Some(&blurred)
            }
            None => None,
        };
        let use_gpu = material_gpu::enabled();
        let mut rendered = None;
        if use_gpu {
            match material_gpu::render(field, &look, blurred_photo) {
                Some(gpu) => {
                    println!("GNOS_UX_MATERIAL_GPU state=used path=shader");
                    rendered = Some(gpu);
                }
                None => {
                    println!("GNOS_UX_MATERIAL_GPU state=fallback reason=unavailable");
                }
            }
        }
        let rgba = match rendered {
            Some(image) => image,
            None => render_material_rgba(field, prefs, ivory, photo.map(|(_, p)| p)),
        };
        let image = Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]));
        self.material = Some((key, image.clone()));
        Some(image)
    }
}

/// Paint the material image in the output's bounds (premultiplied BGRA).
pub fn paint_material(bounds: Bounds<Pixels>, image: Arc<RenderImage>, window: &mut Window) {
    let corners = Corners {
        top_left: px(0.0),
        top_right: px(0.0),
        bottom_right: px(0.0),
        bottom_left: px(0.0),
    };
    let _ = window.paint_image(bounds, bounds, corners, image, 0, false);
}

/// The material's derived look, in the shader's units.
#[derive(Clone, Debug, PartialEq)]
struct MaterialLook {
    tint: [f32; 3],
    opacity: f32,
    blur: f32,
    edge: f32,
    light: f32,
    light_angle: f32,
    grain: f32,
    glass: f32,
    ink: [f32; 3],
    wp: [[f32; 3]; 6],
    dot: [f32; 4],
    ivory: bool,
}

impl MaterialLook {
    fn derive(prefs: &MaterialPrefs, ivory: bool) -> Self {
        let (surface, _) = if ivory {
            Tint::Ivory.palette()
        } else {
            prefs.tint.palette()
        };
        let tint = surface.map(|v| f32::from(v) / 255.0);
        let (wp, dot) = crate::theme::wallpaper_colours();
        let f = |v: u8| f32::from(v) / 255.0;
        let wp = wp.map(|c| c.map(f));
        let dot = if ivory {
            // tokens.js IVORY --wp-dot: rgba(60, 48, 30, .08)
            [f(dot[0]), f(dot[1]), f(dot[2]), 0.08]
        } else {
            // tokens.js TOKENS --wp-dot: rgba(0, 0, 0, .18)
            [f(dot[0]), f(dot[1]), f(dot[2]), 0.18]
        };
        let ink_u8 = if ivory {
            [0x1b, 0x1a, 0x20]
        } else {
            [0xf7, 0xf3, 0xed]
        };
        Self {
            tint,
            opacity: if prefs.translucent {
                prefs.shell_opacity_pct as f32 / 100.0
            } else {
                1.0
            },
            blur: if prefs.blur {
                prefs.blur_radius_px as f32
            } else {
                0.0
            },
            edge: prefs.edge_light_bp as f32 / 100.0 * 0.22,
            light: prefs.light_pct as f32 / 100.0,
            light_angle: prefs.light_angle_deg as f32,
            grain: prefs.grain_bp as f32 / 100.0,
            glass: prefs.glass_px as f32,
            ink: ink_u8.map(f),
            wp,
            dot,
            ivory,
        }
    }
}

fn pcg(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28).wrapping_add(4))) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

fn grain_at(ix: i32, iy: i32) -> f32 {
    let v = (ix as u32).wrapping_add(pcg(iy as u32));
    pcg(v) as f32 / 4_294_967_295.0 * 2.0 - 1.0
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn saturate3(c: [f32; 3]) -> [f32; 3] {
    let s = 1.2_f32;
    [
        clamp01(
            (0.213 + 0.787 * s) * c[0] + (0.715 - 0.715 * s) * c[1] + (0.072 - 0.072 * s) * c[2],
        ),
        clamp01(
            (0.213 - 0.213 * s) * c[0] + (0.715 + 0.285 * s) * c[1] + (0.072 - 0.072 * s) * c[2],
        ),
        clamp01(
            (0.213 - 0.213 * s) * c[0] + (0.715 - 0.715 * s) * c[1] + (0.072 + 0.928 * s) * c[2],
        ),
    ]
}

fn pool(
    under: [f32; 3],
    q: (f32, f32),
    at: (f32, f32),
    size: (f32, f32),
    stop: f32,
    colour: [f32; 3],
    dims: (f32, f32),
) -> [f32; 3] {
    let (w, h) = dims;
    let dx = (q.0 - at.0 * w) / (size.0 * w);
    let dy = (q.1 - at.1 * h) / (size.1 * h);
    let a = 1.0 - clamp01((dx * dx + dy * dy).sqrt() / stop);
    mix(under, colour, a)
}

/// `wallpaper(q)` of the mockup's shader, term for term.
fn wallpaper_at(q: (f32, f32), w: f32, h: f32, look: &MaterialLook) -> [f32; 3] {
    let th = 160.0_f32.to_radians();
    let (dx, dy) = (th.sin(), -th.cos());
    let line = (w * dx).abs() + (h * dy).abs();
    let t = clamp01(((q.0 - w * 0.5) * dx + (q.1 - h * 0.5) * dy) / line + 0.5);
    let mut rgb = if t < 0.6 {
        mix(look.wp[3], look.wp[4], t / 0.6)
    } else {
        mix(look.wp[4], look.wp[5], (t - 0.6) / 0.4)
    };
    rgb = pool(rgb, q, (0.55, 0.20), (0.40, 0.40), 0.70, look.wp[2], (w, h));
    rgb = pool(rgb, q, (0.80, 0.70), (0.50, 0.60), 0.65, look.wp[1], (w, h));
    rgb = pool(rgb, q, (0.18, 0.30), (0.60, 0.70), 0.60, look.wp[0], (w, h));
    let cell = (22.0_f32, 26.0_f32);
    let mx = q.0.rem_euclid(cell.0) - cell.0 * 0.5;
    let my = q.1.rem_euclid(cell.1) - cell.1 * 0.5;
    let sharp = 1.0 - clamp01(((mx * mx + my * my).sqrt() - 1.4) / 0.2);
    let mean = std::f32::consts::PI * 2.25 / (22.0 * 26.0);
    let da = look.dot[3] * mean + (sharp - mean) * clamp01(1.0 - look.blur / 3.0) * look.dot[3];
    mix(rgb, [look.dot[0], look.dot[1], look.dot[2]], da)
}

/// One pixel of the matter, premultiplied RGBA, exactly as the shader writes
/// it (before conversion to BGRA bytes).
fn material_pixel(
    field: &ShellField,
    look: &MaterialLook,
    qx: f32,
    qy: f32,
    photo: Option<&image::RgbaImage>,
) -> [f32; 4] {
    let w = 1.0_f32;
    let f = -field.distance(qx, qy);
    let cover = clamp01(0.5 + f / w);
    let line = clamp01(0.5 + (0.5 - f.abs()) / w);
    let mut out = [0.0_f32; 4];
    if cover > 0.0 {
        let mut n = (0.0_f32, 0.0_f32);
        if f < 18.0 && (look.light > 0.0 || look.glass > 0.0) {
            let gx = (field.distance(qx + 1.0, qy) - field.distance(qx - 1.0, qy)) * 0.5;
            let gy = (field.distance(qx, qy + 1.0) - field.distance(qx, qy - 1.0)) * 0.5;
            // f = -distance, so the field's outward normal toward the hole is
            // -∇f = ∇distance.
            let g = (gx * gx + gy * gy).sqrt();
            if g > 1e-9 {
                n = (gx / g, gy / g);
            }
        }
        let rim = clamp01(1.0 - f / 18.0);
        let gr = rim * rim * look.glass;
        let q = (qx + n.0 * gr, qy + n.1 * gr);
        let (ow, oh) = field.output;
        let ground = match photo {
            Some(picture) => {
                let (pw, ph) = picture.dimensions();
                let sx = (q.0.floor() as i64).clamp(0, i64::from(pw.max(1)) - 1) as u32;
                let sy = (q.1.floor() as i64).clamp(0, i64::from(ph.max(1)) - 1) as u32;
                let p = picture.get_pixel(sx, sy);
                [
                    f32::from(p[0]) / 255.0,
                    f32::from(p[1]) / 255.0,
                    f32::from(p[2]) / 255.0,
                ]
            }
            None => wallpaper_at(q, ow, oh, look),
        };
        let mut rgb = saturate3(ground);
        rgb = [
            look.tint[0] * look.opacity + rgb[0] * (1.0 - look.opacity),
            look.tint[1] * look.opacity + rgb[1] * (1.0 - look.opacity),
            look.tint[2] * look.opacity + rgb[2] * (1.0 - look.opacity),
        ];
        let th = look.light_angle.to_radians();
        let face = (n.0 * th.sin() - n.1 * th.cos()).max(0.0);
        let l = look.light * face * clamp01(1.0 - f / 8.0);
        rgb = mix(rgb, look.ink, 0.5 * l);
        let gn = grain_at(qx.floor() as i32, qy.floor() as i32) * look.grain;
        rgb = [
            clamp01(rgb[0] + gn),
            clamp01(rgb[1] + gn),
            clamp01(rgb[2] + gn),
        ];
        out = [rgb[0] * cover, rgb[1] * cover, rgb[2] * cover, cover];
    }
    if line > 0.0 {
        let ea = look.edge * line;
        let e = [look.ink[0] * ea, look.ink[1] * ea, look.ink[2] * ea, ea];
        out = [
            e[0] + out[0] * (1.0 - e[3]),
            e[1] + out[1] * (1.0 - e[3]),
            e[2] + out[2] * (1.0 - e[3]),
            e[3] + out[3] * (1.0 - e[3]),
        ];
    }
    out
}

/// A separable box blur of a picture, radius in pixels (clamped to 48, as
/// the material's own blur preference): what the matter shows of a photo
/// wallpaper (`matBlur`, CSS `.matter .wp { filter: blur(...) }`).
fn blurred_photo(photo: &image::RgbaImage, radius: f32) -> image::RgbaImage {
    let r = radius.clamp(0.0, 48.0).round() as usize;
    if r == 0 {
        return photo.clone();
    }
    let (w, h) = photo.dimensions();
    if w == 0 || h == 0 {
        return photo.clone();
    }
    let (w, h) = (w as usize, h as usize);
    let mut scratch = vec![0.0_f32; w * h * 3];
    let mut current = vec![0.0_f32; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let p = photo.get_pixel(x as u32, y as u32);
            let i = (y * w + x) * 3;
            current[i] = f32::from(p[0]) / 255.0;
            current[i + 1] = f32::from(p[1]) / 255.0;
            current[i + 2] = f32::from(p[2]) / 255.0;
        }
    }
    let pass = |src: &[f32], dst: &mut [f32], horizontal: bool| {
        let line = if horizontal { h } else { w };
        let len = if horizontal { w } else { h };
        for l in 0..line {
            let mut sums = [0.0_f64; 3];
            let at = |k: usize, sums: &mut [f64; 3], add: bool| {
                let (x, y) = if horizontal { (k, l) } else { (l, k) };
                let i = (y * w + x) * 3;
                for c in 0..3 {
                    if add {
                        sums[c] += f64::from(src[i + c]);
                    } else {
                        sums[c] -= f64::from(src[i + c]);
                    }
                }
            };
            for k in 0..=r.min(len - 1) {
                at(k, &mut sums, true);
            }
            for k in 0..len {
                let (x, y) = if horizontal { (k, l) } else { (l, k) };
                let i = (y * w + x) * 3;
                let span = (r.min(k) + r.min(len - 1 - k) + 1) as f64;
                for c in 0..3 {
                    dst[i + c] = (sums[c] / span) as f32;
                }
                // Sliding window: remove the element that left, add the one
                // that entered (clamping keeps edge pixels solid).
                let old_left = k.saturating_sub(r);
                let new_left = (k + 1).saturating_sub(r);
                if new_left > old_left {
                    at(old_left, &mut sums, false);
                }
                let old_right = (k + r).min(len - 1);
                let new_right = (k + 1 + r).min(len - 1);
                if new_right > old_right {
                    at(new_right, &mut sums, true);
                }
            }
        }
    };
    pass(&current, &mut scratch, true);
    pass(&scratch, &mut current, false);
    let mut out = image::RgbaImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 3;
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            out.put_pixel(
                x as u32,
                y as u32,
                image::Rgba([q(current[i]), q(current[i + 1]), q(current[i + 2]), 255]),
            );
        }
    }
    out
}

fn render_material_rgba(
    field: &ShellField,
    prefs: &MaterialPrefs,
    ivory: bool,
    photo: Option<&image::RgbaImage>,
) -> image::RgbaImage {
    let (w, h) = (field.output.0.max(1.0), field.output.1.max(1.0));
    let (iw, ih) = (w.round() as u32, h.round() as u32);
    let look = MaterialLook::derive(prefs, ivory);
    let blurred;
    let photo = match photo {
        Some(picture) => {
            blurred = blurred_photo(picture, look.blur);
            Some(&blurred)
        }
        None => None,
    };
    let mut bytes = Vec::with_capacity(iw as usize * ih as usize * 4);
    for iy in 0..ih {
        for ix in 0..iw {
            let qx = ix as f32 + 0.5;
            let qy = iy as f32 + 0.5;
            let p = material_pixel(field, &look, qx, qy, photo);
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            // GPUI's image atlas wants straight BGRA: undo the shader's
            // premultiplication before storing.
            let a = p[3].clamp(0.0, 1.0);
            let straight = |c: f32| {
                if a > 0.0 {
                    (c / a).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            };
            bytes.extend_from_slice(&[
                q(straight(p[2])),
                q(straight(p[1])),
                q(straight(p[0])),
                q(a),
            ]);
        }
    }
    image::RgbaImage::from_raw(iw, ih, bytes).expect("material buffer has its exact size")
}

/// Paint the shell as one path (the output with the edge's loops as holes),
/// then its one-pixel contour light (the mockup's WebGL matter edge line).
pub fn paint(
    bounds: Bounds<Pixels>,
    shape: &ShellShape,
    material: &ShellMaterial,
    window: &mut Window,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let at = |p: &Point2| point(px(ox + p.x()), px(oy + p.y()));
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let mut builder = PathBuilder::fill();
    builder.add_polygon(
        &[
            point(px(ox), px(oy)),
            point(px(ox + w), px(oy)),
            point(px(ox + w), px(oy + h)),
            point(px(ox), px(oy + h)),
        ],
        true,
    );
    for lp in &shape.edge {
        let points: Vec<_> = lp.iter().map(at).collect();
        builder.add_polygon(&points, true);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgba(u32::from_be_bytes(material.surface.to_u8())));
    }
    let mut builder = PathBuilder::stroke(px(1.0));
    for lp in &shape.edge {
        let points: Vec<_> = lp.iter().map(at).collect();
        builder.add_polygon(&points, true);
    }
    if let Ok(path) = builder.build() {
        // The compositor/path fallback (a picture wallpaper or a Bar
        // transition): the stored edge light and theme ink; the full
        // material law (light, grain, glass) rides the material image.
        let prefs = crate::surface_prefs::current();
        let mix = prefs.material.edge_light_bp as f32 / 100.0 * 0.22;
        let ink = if crate::theme::is_ivory() {
            [0x1b, 0x1a, 0x20]
        } else {
            EDGE_INK
        };
        let alpha = (mix * 255.0).round() as u8;
        window.paint_path(
            path,
            rgba(u32::from_be_bytes([ink[0], ink[1], ink[2], alpha])),
        );
    }
}

/// The colour the field paints this frame, or `None` when it is off.
pub fn set_field_colour(colour: Option<u32>) {
    FIELD_COLOUR.store(colour.unwrap_or(0), Ordering::Relaxed);
}

/// Whether the field already paints a hull of this colour.
pub fn paints(colour: gpui::Rgba) -> bool {
    let field = FIELD_COLOUR.load(Ordering::Relaxed);
    field != 0 && u32::from(colour) == field
}

#[cfg(test)]
mod tests {
    use super::*;
    use gnos_ux_surface::grammar::GeometryRect;

    #[test]
    fn the_edge_light_is_the_mockups_ink_mix() {
        // gnu6/desk: --edge-mix = edgeLight * 22 %, ink 8 % on the default
        // 0.36 edge light, painted as a one-pixel line on the contour.
        assert!((EDGE_LIGHT_MIX - 0.0792).abs() < 1e-6);
        assert_eq!((EDGE_LIGHT_MIX * 255.0).round() as u8, 20);
        assert_eq!(EDGE_INK, [0xf7, 0xf3, 0xed]);
    }

    #[test]
    fn a_drawer_reaches_into_the_frame_on_its_flush_sides_only() {
        let hole = crate::product_shell_material::Rect {
            x0: 10.0,
            y0: 60.0,
            x1: 990.0,
            y1: 790.0,
        };
        // A toast drawer in the bottom-right corner.
        let m = member_flush((560.0, 690.0, 990.0, 790.0), hole);
        assert_eq!((m.left, m.top), (560.0, 690.0), "free sides stay");
        assert_eq!((m.right, m.bottom), (1015.0, 815.0), "flush sides reach");
    }

    #[test]
    fn a_surface_out_of_a_top_bar_reaches_into_it() {
        let frame = PopoutFrame {
            rect: GeometryRect::try_new(100.0, 60.0, 400.0, 300.0, 25.0).unwrap(),
            visible: GeometryRect::try_new(100.0, 60.0, 400.0, 300.0, 25.0).unwrap(),
            openness: 1.0,
            hull: None,
            side: RailSide::Top,
        };
        let m = member(&frame);
        assert_eq!(
            (m.left, m.top, m.right, m.bottom),
            (100.0, 35.0, 400.0, 300.0)
        );
    }

    #[test]
    fn the_decks_hump_covers_a_magnified_module() {
        use blobin_ui_core::layout::Rect;
        let mut shape = crate::deck::wave::deck_shape(
            &[],
            500.0,
            700.0,
            true,
            (16.0, 1264.0),
            &crate::deck::wave::WaveInput::default(),
        );
        let module = Rect::new(520.0, 680.0, 70.0, 70.0);
        shape.modules = vec![(crate::deck::modules::DeckModuleId::AppStack, module)];
        shape.bounds = Rect::new(shape.base.x, 670.0, shape.base.width, 98.0);
        let hole = crate::product_shell_material::Rect {
            x0: 10.0,
            y0: 10.0,
            x1: 1270.0,
            y1: 768.0,
        };
        let members = deck_members(&shape, false, hole);
        assert_eq!(members.len(), 2, "a hump for the module alone");
        assert!(members[1].left <= module.x && members[1].right >= module.x + module.width);
    }

    #[test]
    fn a_sheet_is_painted_where_its_content_is_laid() {
        use crate::deck::wave::{TabInput, WaveInput, deck_shape};
        let input = WaveInput {
            pointer: 20.0,
            amount: 1.0,
            tab: Some(TabInput {
                center: 640.0,
                width: 300.0,
                extrusion: 180.0,
                height: 180.0,
                across: false,
            }),
            ..WaveInput::default()
        };
        let turn = crate::deck::wave::DeckTurn {
            quarter: 1,
            pivot: (640.0, 434.0),
            at: (640.0, 434.0),
        };
        for (grows_up, turned) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut shape = deck_shape(&[], 500.0, 400.0, grows_up, (16.0, 1264.0), &input);
            if turned {
                shape = shape.turned(turn);
            }
            let clip = shape.tab.as_ref().unwrap().clip;
            let hole = crate::product_shell_material::Rect {
                x0: 10.0,
                y0: 10.0,
                x1: 1270.0,
                y1: 790.0,
            };
            let covered = deck_members(&shape, false, hole).iter().any(|m| {
                m.left <= clip.x + 0.01
                    && m.right >= clip.x + clip.width - 0.01
                    && m.top <= clip.y + 0.01
                    && m.bottom >= clip.y + clip.height - 0.01
            });
            assert!(covered, "grows_up={grows_up} turned={turned}");
        }
    }

    #[test]
    fn a_stash_drawer_reaches_back_into_the_deck() {
        use blobin_ui_core::layout::Rect;
        let base = Rect::new(280.0, 722.0, 340.0, 68.0);
        for grows_up in [true, false] {
            let drawer = crate::product_stash::drawer_rect(base, grows_up, 2);
            let m = stash_drawer_member(drawer, base, grows_up);
            assert_eq!((m.left, m.right), (drawer.x, drawer.x + drawer.width));
            if grows_up {
                assert!(m.bottom > base.y, "reaches into the Deck base");
                assert_eq!(m.top, drawer.y);
            } else {
                assert!(m.top < base.y + base.height, "reaches into the Deck base");
                assert_eq!(m.bottom, drawer.y + drawer.height);
            }
        }
    }

    #[test]
    fn a_fused_deck_and_its_stash_drawer_are_one_field_piece() {
        use crate::product_shell_material::Rect;
        let hole = Rect {
            x0: 10.0,
            y0: 10.0,
            x1: 890.0,
            y1: 790.0,
        };
        let shape = crate::deck::wave::deck_shape(
            &[],
            300.0,
            790.0 - crate::deck::HEIGHT,
            true,
            (16.0, 884.0),
            &crate::deck::wave::WaveInput::default(),
        );
        let drawer = crate::product_stash::drawer_rect(shape.base, true, 2);
        let mut members = deck_members(&shape, false, hole);
        members.push(stash_drawer_member(drawer, shape.base, true));
        let field = ShellField {
            output: (900.0, 800.0),
            hollow: FieldBox::new(10.0, 10.0, 890.0, 790.0, 25.0),
            members,
            blend: 30.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        assert_eq!(
            field.topology(4.0),
            gnos_ux_surface::grammar::shell_field::FieldTopology {
                components: 1,
                holes: 1,
            },
            "the drawer extrudes from the Deck and the frame as one material"
        );
        assert_eq!(field.contour(4.0).len(), 1);
    }

    #[test]
    fn a_deck_action_sheet_is_one_field_piece_with_the_frame() {
        use crate::deck::wave::{TabInput, WaveInput, deck_shape};
        let input = WaveInput {
            pointer: 20.0,
            amount: 1.0,
            tab: Some(TabInput {
                center: 640.0,
                width: 300.0,
                extrusion: 180.0,
                height: 180.0,
                across: false,
            }),
            ..WaveInput::default()
        };
        let hole = crate::product_shell_material::Rect {
            x0: 10.0,
            y0: 10.0,
            x1: 1270.0,
            y1: 790.0,
        };
        let shape = deck_shape(
            &[],
            500.0,
            790.0 - crate::deck::HEIGHT,
            true,
            (16.0, 1264.0),
            &input,
        );
        let field = ShellField {
            output: (1280.0, 800.0),
            hollow: FieldBox::new(10.0, 10.0, 1270.0, 790.0, 25.0),
            members: deck_members(&shape, false, hole),
            blend: 30.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        assert_eq!(
            field.topology(4.0),
            gnos_ux_surface::grammar::shell_field::FieldTopology {
                components: 1,
                holes: 1,
            },
            "the action sheet is part of the shell's one piece"
        );
        assert_eq!(field.contour(4.0).len(), 1);
    }

    #[test]
    fn a_bar_popout_joins_the_frame_as_one_field_piece() {
        let frame = PopoutFrame {
            rect: GeometryRect::try_new(60.0, 300.0, 400.0, 520.0, 10.0).unwrap(),
            visible: GeometryRect::try_new(60.0, 300.0, 400.0, 520.0, 10.0).unwrap(),
            openness: 1.0,
            hull: None,
            side: RailSide::Left,
        };
        let field = ShellField {
            output: (900.0, 800.0),
            hollow: FieldBox::new(60.0, 10.0, 890.0, 790.0, 25.0),
            members: vec![member(&frame)],
            blend: 30.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        assert_eq!(
            field.topology(4.0),
            gnos_ux_surface::grammar::shell_field::FieldTopology {
                components: 1,
                holes: 1,
            }
        );
        assert_eq!(field.contour(4.0).len(), 1);
    }

    #[test]
    fn a_settings_drawer_flush_with_the_frame_joins_it_and_an_inset_one_does_not() {
        let hole = crate::product_shell_material::Rect {
            x0: 60.0,
            y0: 10.0,
            x1: 890.0,
            y1: 790.0,
        };
        let field = |rect: (f32, f32, f32, f32)| ShellField {
            output: (900.0, 800.0),
            hollow: FieldBox::new(60.0, 10.0, 890.0, 790.0, 25.0),
            members: vec![member_flush(rect, hole)],
            blend: 30.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        let flushed = field((500.0, 200.0, 890.0, 700.0));
        assert_eq!(
            flushed.topology(4.0),
            gnos_ux_surface::grammar::shell_field::FieldTopology {
                components: 1,
                holes: 1,
            }
        );
        assert_eq!(flushed.contour(4.0).len(), 1);
        let inset = field((500.0, 200.0, 860.0, 700.0));
        assert_eq!(
            inset.topology(4.0).components,
            2,
            "a surface that leaves the frame's edge paints disowned"
        );
    }
    fn field() -> ShellField {
        ShellField {
            output: (120.0, 80.0),
            hollow: FieldBox::new(20.0, 10.0, 110.0, 70.0, 8.0),
            members: Vec::new(),
            blend: 0.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        }
    }

    fn wide_field() -> ShellField {
        ShellField {
            output: (200.0, 100.0),
            hollow: FieldBox::new(60.0, 20.0, 140.0, 80.0, 8.0),
            members: Vec::new(),
            blend: 0.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        }
    }

    #[test]
    fn the_material_is_transparent_in_the_hole_and_opaque_on_the_shell() {
        let field = field();
        let look = MaterialLook::derive(&MaterialPrefs::DEFAULT, false);
        let hole = material_pixel(&field, &look, 60.5, 40.5, None);
        assert_eq!(hole, [0.0, 0.0, 0.0, 0.0]);
        let shell = material_pixel(&field, &look, 8.5, 40.5, None);
        assert!((shell[3] - 1.0).abs() < 1e-4);
        assert!(shell[0] > 0.0 && shell[0] < 0.5);
    }

    #[test]
    fn the_edge_light_and_ink_follow_the_theme_and_stored_hundredths() {
        let default = MaterialPrefs::DEFAULT;
        let dark = MaterialLook::derive(&default, false);
        assert!((dark.edge - 0.36 * 0.22).abs() < 1e-6);
        assert_eq!(dark.ink, [247.0 / 255.0, 243.0 / 255.0, 237.0 / 255.0]);
        let mut brighter = default.clone();
        brighter.edge_light_bp = 80;
        let look = MaterialLook::derive(&brighter, true);
        assert!((look.edge - 0.8 * 0.22).abs() < 1e-6);
        assert_eq!(
            look.ink,
            [
                0x1b as f32 / 255.0,
                0x1a as f32 / 255.0,
                0x20 as f32 / 255.0
            ]
        );
        // At the boundary the edge line carries the ink alpha; higher edge
        // light gives a stronger line, and Ivory uses dark ink.
        let field = field();
        let a0 = material_pixel(
            &field,
            &MaterialLook::derive(&default, false),
            20.5,
            40.5,
            None,
        );
        let a1 = material_pixel(&field, &look, 20.5, 40.5, None);
        assert!(a1[3] > a0[3], "edge light raised alpha");
        assert!(a1[0] < a0[0], "Ivory ink is darker than the dark theme's");
    }

    #[test]
    fn the_light_rim_faces_its_direction_and_glass_bends_the_rim_only() {
        let field = wide_field();
        let mut prefs = MaterialPrefs::DEFAULT;
        prefs.edge_light_bp = 0;
        prefs.shell_opacity_pct = 100;
        prefs.light_pct = 100;
        // Right frame pixel just beside the hollow: its normal points left
        // (toward the hole); a light from the left (270 deg) lights it, a
        // light from the right (90 deg) does not.
        let from_left = MaterialLook::derive(
            &MaterialPrefs {
                light_angle_deg: 270,
                ..prefs.clone()
            },
            false,
        );
        let from_right = MaterialLook::derive(
            &MaterialPrefs {
                light_angle_deg: 90,
                ..prefs.clone()
            },
            false,
        );
        let lit = material_pixel(&field, &from_left, 140.5, 50.5, None);
        let unlit = material_pixel(&field, &from_right, 140.5, 50.5, None);
        assert!(lit[0] > unlit[0] + 0.02, "{lit:?} vs {unlit:?}");
        // Glass shifts what the rim shows, but leaves the deep matter alone.
        // Keep the default translucency so the wallpaper shows through the
        // tint and the rim's bent sample is visible.
        let mut translucent = prefs.clone();
        translucent.shell_opacity_pct = 84;
        let glass = MaterialLook::derive(
            &MaterialPrefs {
                glass_px: 12,
                ..translucent.clone()
            },
            false,
        );
        let flat = MaterialLook::derive(&translucent, false);
        let rim_glass = material_pixel(&field, &glass, 140.5, 50.5, None);
        let rim_flat = material_pixel(&field, &flat, 140.5, 50.5, None);
        assert!(
            (rim_glass[0] - rim_flat[0]).abs() > 1e-4,
            "glass bends the rim"
        );
        let deep_glass = material_pixel(&field, &glass, 30.5, 50.5, None);
        let deep_flat = material_pixel(&field, &flat, 30.5, 50.5, None);
        assert_eq!(deep_glass, deep_flat);
    }

    #[test]
    fn grain_is_a_fixed_pixel_noise_bounded_by_its_preference() {
        assert_eq!(grain_at(0, 0), grain_at(0, 0));
        let field = wide_field();
        let mut prefs = MaterialPrefs::DEFAULT;
        prefs.edge_light_bp = 0;
        prefs.shell_opacity_pct = 100;
        let mut grainy = prefs.clone();
        grainy.grain_bp = 6;
        let flat = MaterialLook::derive(&prefs, false);
        let loud = MaterialLook::derive(&grainy, false);
        let base = material_pixel(&field, &flat, 30.5, 50.5, None);
        let mut changed = false;
        for x in 25..40 {
            let p = material_pixel(&field, &loud, x as f32 + 0.5, 50.5, None);
            assert!((p[0] - base[0]).abs() <= 0.06 + 1e-3);
            if (p[0] - base[0]).abs() > 1e-4 {
                changed = true;
            }
        }
        assert!(changed, "grain must vary between pixels");
    }

    #[test]
    fn ivory_tints_the_material_light_and_wallpaper() {
        let field = wide_field();
        let prefs = MaterialPrefs::DEFAULT;
        let dark = MaterialLook::derive(&prefs, false);
        let light = MaterialLook::derive(&prefs, true);
        assert_eq!(
            light.tint,
            [
                0xf4 as f32 / 255.0,
                0xef as f32 / 255.0,
                0xe6 as f32 / 255.0
            ]
        );
        let dark_px = material_pixel(&field, &dark, 30.5, 50.5, None);
        let light_px = material_pixel(&field, &light, 30.5, 50.5, None);
        assert!(
            light_px[0] > dark_px[0] + 0.3,
            "Ivory matter is light: {light_px:?} vs {dark_px:?}"
        );
    }

    #[test]
    fn a_photo_wallpaper_takes_the_same_material_law() {
        let field = wide_field();
        let photo = image::RgbaImage::from_fn(200, 100, |x, y| {
            image::Rgba([(x * 2) as u8, (y * 2) as u8, 180, 255])
        });
        let mut prefs = MaterialPrefs::DEFAULT;
        prefs.edge_light_bp = 0;
        prefs.shell_opacity_pct = 84;
        let look = MaterialLook::derive(&prefs, false);
        let shell = material_pixel(&field, &look, 30.5, 50.5, Some(&photo));
        let procedural = material_pixel(&field, &look, 30.5, 50.5, None);
        assert_ne!(
            shell, procedural,
            "the picture replaces the procedural ground"
        );
        assert!((shell[3] - 1.0).abs() < 1e-4);
        // The hollow stays transparent even over a picture.
        assert_eq!(
            material_pixel(&field, &look, 60.5, 40.5, Some(&photo)),
            [0.0, 0.0, 0.0, 0.0]
        );
        // Fully opaque matter hides the picture under its tint.
        let opaque = MaterialPrefs {
            shell_opacity_pct: 100,
            light_pct: 0,
            glass_px: 0,
            grain_bp: 0,
            edge_light_bp: 0,
            blur_radius_px: 0,
            ..prefs.clone()
        };
        let opaque_look = MaterialLook::derive(&opaque, false);
        let hidden = material_pixel(&field, &opaque_look, 30.5, 50.5, Some(&photo));
        for c in 0..3 {
            assert!((hidden[c] - opaque_look.tint[c]).abs() < 1e-4);
        }
        // Light, glass and grain still act on the picture.
        let mut lit = opaque.clone();
        lit.shell_opacity_pct = 50;
        lit.light_pct = 100;
        lit.glass_px = 12;
        lit.grain_bp = 6;
        let lit_look = MaterialLook::derive(&lit, false);
        let rim = material_pixel(&field, &lit_look, 140.5, 50.5, Some(&photo));
        let mut flat = lit.clone();
        flat.light_pct = 0;
        flat.glass_px = 0;
        let flat_look = MaterialLook::derive(&flat, false);
        let flat_rim = material_pixel(&field, &flat_look, 140.5, 50.5, Some(&photo));
        assert_ne!(rim, flat_rim);
        let blurred = blurred_photo(&photo, 8.0);
        assert_eq!(blurred.dimensions(), (200, 100));
        // Blurred edges soften the first pixels toward their neighbours.
        assert!(blurred.get_pixel(0, 0)[1] > photo.get_pixel(0, 0)[1]);
    }

    #[test]
    fn the_travelling_rails_arms_join_the_frame_as_one_material_piece() {
        use gnos_ux_surface::envelope::SurfaceEdge;
        use gnos_ux_surface::grammar::{BarTransitionArm, GeometryRect};
        let output = (300.0, 150.0);
        let radius = crate::reference_bar::border_rounding();
        let border = crate::product_shell_material::ShellBorder::for_output(None, 10.0, radius);
        let hole = border.hole(output);
        let arms = vec![
            BarTransitionArm {
                edge: SurfaceEdge::Left,
                bounds: GeometryRect::try_new(0.0, 60.0, 30.0, 140.0, 8.0).unwrap(),
            },
            BarTransitionArm {
                edge: SurfaceEdge::Bottom,
                bounds: GeometryRect::try_new(60.0, 120.0, 200.0, 150.0, 8.0).unwrap(),
            },
        ];
        let members = bar_travel_members(&arms, hole);
        assert_eq!(members.len(), 2);
        let field = ShellField {
            output,
            hollow: FieldBox::new(hole.x0, hole.y0, hole.x1, hole.y1, radius),
            members,
            blend: 20.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        assert_eq!(
            field.topology(2.0),
            gnos_ux_surface::grammar::shell_field::FieldTopology {
                components: 1,
                holes: 1,
            },
            "both travelling arms join the frame, not each other"
        );
        assert_eq!(field.contour(2.0).len(), 1);
        let look = MaterialLook::derive(&MaterialPrefs::DEFAULT, false);
        // Inside each arm (clipped inside the hollow) the material is shell.
        assert!((material_pixel(&field, &look, 20.5, 100.5, None)[3] - 1.0).abs() < 1e-4);
        assert!((material_pixel(&field, &look, 150.5, 130.5, None)[3] - 1.0).abs() < 1e-4);
        // The hollow above the arms stays transparent.
        assert_eq!(
            material_pixel(&field, &look, 150.5, 60.5, None),
            [0.0, 0.0, 0.0, 0.0]
        );
        // An arm wholly outside the hollow paints no member.
        let outside = vec![BarTransitionArm {
            edge: SurfaceEdge::Bottom,
            bounds: GeometryRect::try_new(60.0, 150.0, 200.0, 170.0, 8.0).unwrap(),
        }];
        assert!(bar_travel_members(&outside, hole).is_empty());
    }

    #[test]
    fn the_field_material_cache_follows_the_travelling_arms() {
        use gnos_ux_surface::envelope::SurfaceEdge;
        use gnos_ux_surface::grammar::{BarTransitionArm, GeometryRect};
        let output = (120.0, 80.0);
        let radius = crate::reference_bar::border_rounding();
        let border = crate::product_shell_material::ShellBorder::for_output(None, 10.0, radius);
        let hole = border.hole(output);
        let arm_at = |left: f32| {
            vec![BarTransitionArm {
                edge: SurfaceEdge::Bottom,
                bounds: GeometryRect::try_new(left, 55.0, left + 40.0, 90.0, 6.0).unwrap(),
            }]
        };
        let mut cache = ShellFieldCache::default();
        let prefs = MaterialPrefs::DEFAULT;
        let shape = cache.shape(output, &border, &bar_travel_members(&arm_at(35.0), hole));
        assert_eq!(shape.edge.len(), 1);
        let first = cache.material_image(&prefs, false).expect("material image");
        let again = cache.material_image(&prefs, false).expect("cached image");
        assert!(Arc::ptr_eq(&first, &again), "same shape reuses the image");
        let shape = cache.shape(output, &border, &bar_travel_members(&arm_at(25.0), hole));
        assert_eq!(shape.edge.len(), 1);
        let moved = cache.material_image(&prefs, false).expect("moved image");
        assert!(
            !Arc::ptr_eq(&first, &moved),
            "a moving arm invalidates the material image"
        );
    }

    #[test]
    fn the_appstack_panel_joins_the_fused_deck_field() {
        use gnos_ux_surface::grammar::shell_field::{FieldBox, FieldTopology, ShellField};
        let hole = crate::product_shell_material::Rect {
            x0: 10.0,
            y0: 10.0,
            x1: 890.0,
            y1: 790.0,
        };
        let shape = crate::deck::wave::deck_shape(
            &[],
            300.0,
            790.0 - crate::deck::HEIGHT,
            true,
            (16.0, 884.0),
            &crate::deck::wave::WaveInput::default(),
        );
        let mut members = deck_members(&shape, false, hole);
        let width = 400.0;
        let x = shape.base.x + (shape.base.width - width) / 2.0;
        let bottom = shape.base.y + 24.0;
        members.push(FieldBox::new(x, bottom - 320.0, x + width, bottom, 10.0));
        let field = ShellField {
            output: (900.0, 800.0),
            hollow: FieldBox::new(10.0, 10.0, 890.0, 790.0, 25.0),
            members,
            blend: 30.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        assert_eq!(
            field.topology(4.0),
            FieldTopology {
                components: 1,
                holes: 1,
            },
            "the AppStack panel overlaps the Deck base and is one material"
        );
        assert_eq!(field.contour(4.0).len(), 1);
    }

    #[test]
    fn gpu_material_matches_the_cpu_law_or_falls_back() {
        // ADR-026: the optional GPU shader must compute the same material law
        // as the default CPU image (or report itself unavailable so the caller
        // keeps the CPU path).
        if !material_gpu::available() {
            eprintln!("GNOS_UX_MATERIAL_GPU state=unavailable (CPU fallback tested)");
            return;
        }
        let output = (64.0, 48.0);
        let radius = crate::reference_bar::border_rounding();
        let border = crate::product_shell_material::ShellBorder::for_output(None, 10.0, radius);
        let hole = border.hole(output);
        let field = ShellField {
            output,
            hollow: FieldBox::new(hole.x0, hole.y0, hole.x1, hole.y1, radius),
            members: Vec::new(),
            blend: 20.0,
            corner: gnos_ux_surface::grammar::shell_field::CornerShape::Circular,
        };
        let prefs = MaterialPrefs::DEFAULT;
        let look = MaterialLook::derive(&prefs, false);
        let cpu = render_material_rgba(&field, &prefs, false, None);
        let gpu = material_gpu::render(&field, &look, None).expect("gpu material render");
        assert_eq!(cpu.dimensions(), gpu.dimensions());
        let mut max = 0_u8;
        let mut sum = 0_u64;
        for (a, b) in cpu.pixels().zip(gpu.pixels()) {
            for c in 0..4 {
                let d = a[c].abs_diff(b[c]);
                max = max.max(d);
                sum += u64::from(d);
            }
        }
        let mean = sum as f64 / (cpu.pixels().len() as f64 * 4.0);
        assert!(
            max <= 4,
            "GPU differs from CPU by at most 4/255 (max={max}, mean={mean:.3})"
        );
        assert!(
            mean <= 0.6,
            "mean GPU/CPU difference stays tiny ({mean:.3})"
        );
    }
}
