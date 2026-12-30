//! SURF-04A: the desktop layer.
//!
//! Each scene host opens one companion surface on its output's background
//! layer: under every window, over the wallpaper. Its input region is the
//! modules only (the whole output while one is dragged), so the desktop
//! beneath stays the compositor's. The scene owns what it shows through a
//! shared `DesktopModel`; a drop is emitted as `DesktopEvent::Placed` for the
//! scene to keep. When the scene host goes, it marks the model closed and the
//! surface removes itself.

use crate::desktop_modules::{DesktopModules, ModuleKind, ModulePlace};
use crate::notification_view::line;
use crate::product_fonts::PRODUCT_FONT_SEMIBOLD;
use crate::reference_bar::{COLOR_ON_SURFACE, COLOR_ON_SURFACE_VARIANT, COLOR_PRIMARY};
use crate::theme::rgba;
use gpui::prelude::*;
use gpui::{
    App, AppContext, Bounds, Context, Entity, EventEmitter, InteractiveElement, IntoElement,
    ParentElement, Render, RenderImage, Styled, Subscription, Window, div, point, px, size,
};
use std::sync::Arc;

pub const DESKTOP_NAMESPACE: &str = "gnosix-desktop";

pub enum DesktopEvent {
    Placed(ModuleKind, ModulePlace),
    /// BAR-02B: a press on the desktop while it takes every press.
    Pressed,
}

/// What the dictation element shows.
///
/// The state is published by an application; the element never reads the
/// microphone itself, and shows nothing when nobody publishes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DictationView {
    /// An application is recording or transcribing.
    pub active: bool,
    /// It is recording, as opposed to transcribing.
    pub recording: bool,
    /// Seconds spent in the current state.
    pub elapsed_seconds: u32,
    /// The text the model has committed to.
    pub text: String,
    /// The model's current hypothesis about the words that follow.
    pub tentative: String,
}

/// The mic patch's size (DICTATION-01).
pub const DICTATION_PATCH_SIZE: f32 = 32.0;
/// The dictation surface's width (DICTATION-01).
pub const DICTATION_SURFACE_WIDTH: f32 = 420.0;
/// The surface's inner padding, on each side (DICTATION-01).
pub const DICTATION_SURFACE_PADDING: f32 = 12.0;
/// The clear space between the mic patch and the surface above it.
pub const DICTATION_SURFACE_GAP: f32 = 8.0;
/// The surface's header: the state, and the time in it.
pub const DICTATION_HEADER_HEIGHT: f32 = 28.0;
/// The surface's padding and the gap under its header.
pub const DICTATION_SURFACE_CHROME: f32 = 20.0;
/// The width of a character of the body style, estimated.
pub const DICTATION_CHAR_WIDTH: f32 = 7.2;
/// The deck's fill: the dictation surface is the same material as the deck.
const DICTATION_FILL: u32 = 0x191d22ff;

#[derive(Default)]
pub struct DesktopModel {
    pub modules: DesktopModules,
    pub time: Option<String>,
    pub date: Option<String>,
    /// The visualiser's bands, 0..=1; empty while silent.
    pub bands: Vec<f32>,
    /// The scene host is gone: the surface removes itself.
    pub closed: bool,
    /// SET-02A: the operator turned the desktop clock off.
    pub clock_hidden: bool,
    /// What the dictation element shows; `None` when nothing publishes.
    pub dictation: Option<DictationView>,
    /// WALL-01: the wallpaper, prepared at this output's size.
    pub wallpaper: Option<std::path::PathBuf>,
    /// The output's size in device pixels, as last rendered.
    pub device_size: (u32, u32),
    /// What the shell reserves along each edge (top, right, bottom, left):
    /// the surface spans the whole output so the wallpaper reaches under the
    /// Bar, and the modules keep to the rest.
    pub inset: [f32; 4],
    /// BAR-02B: while the Bar holds the keyboard, the bare desktop takes
    /// presses too (the layer is under every window, so only presses that
    /// land on the desktop itself), and each one gives the keyboard back.
    pub takes_presses: bool,
    reported: Option<String>,
}

/// The desktop's input region: its modules, or the whole surface while it
/// takes every press (`None`, as the platform reads it).
pub fn desktop_input_region<T>(takes_presses: bool, modules: Vec<T>) -> Option<Vec<T>> {
    (!takes_presses).then_some(modules)
}

impl EventEmitter<DesktopEvent> for DesktopModel {}

impl DesktopModel {
    fn visualiser_shown(&self) -> bool {
        !self.bands.is_empty() || self.modules.dragging() == Some(ModuleKind::Visualiser)
    }

    /// `GNOS_UX_DESKTOP`: the modules and what they show, on change.
    ///
    /// The visualiser's peak changes on every frame while audio plays, so it
    /// is reported only when traced (`GNOS_UX_DESKTOP_TRACE=1`, the SURF-04
    /// harness); otherwise a deployed session would write a receipt per frame
    /// to the journal.
    fn report(&mut self) {
        static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let trace =
            *TRACE.get_or_init(|| std::env::var("GNOS_UX_DESKTOP_TRACE").as_deref() == Ok("1"));
        // In the surface's coordinates (the modules' own are inside the inset).
        let rect = |k| {
            let (x, y, w, h) = self.modules.rect(k);
            let (x, y) = (x + self.inset[3], y + self.inset[0]);
            format!("[{x:.1},{y:.1},{w:.1},{h:.1}]")
        };
        let peak = if trace {
            self.bands
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map_or("none".to_owned(), |(i, v)| format!("{i}:{v:.2}"))
        } else {
            "untraced".to_owned()
        };
        let line = format!(
            "GNOS_UX_DESKTOP viewport={:.0}x{:.0} clock={} time={} date={} visualiser={} shown={} bands={} peak={peak} dragging={} dictation={}",
            self.modules.viewport().0,
            self.modules.viewport().1,
            rect(ModuleKind::Clock),
            self.time.as_deref().unwrap_or("none").replace(' ', "_"),
            self.date.as_deref().unwrap_or("none").replace(' ', "_"),
            rect(ModuleKind::Visualiser),
            self.visualiser_shown(),
            self.bands.len(),
            self.modules.dragging().map_or("none", |k| k.slug()),
            rect(ModuleKind::Dictation),
        );
        if self.reported.as_deref() != Some(line.as_str()) {
            println!("{line}");
            self.reported = Some(line);
        }
    }
}

pub struct DesktopLayer {
    model: Entity<DesktopModel>,
    _observe: Subscription,
    /// PARITE-AGNOSIX: the default `lueur` ground, rasterised once per size
    /// and theme.
    fallback: Option<((u32, u32, bool), Arc<RenderImage>)>,
}

impl DesktopLayer {
    pub fn new(model: Entity<DesktopModel>, cx: &mut Context<Self>) -> Self {
        let observe = cx.observe(&model, |_, _, cx| cx.notify());
        Self {
            model,
            _observe: observe,
            fallback: None,
        }
    }

    fn pointer(&mut self, x: f32, y: f32, phase: u8, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            // L4-bis: a press the desktop hears is said, so a release that
            // does not come can be told from a press that never arrived.
            if phase == 0 {
                println!(
                    "GNOS_UX_DESKTOP press at=[{x:.0},{y:.0}] takes_presses={}",
                    model.takes_presses
                );
            }
            let (x, y) = (x - model.inset[3], y - model.inset[0]);
            if phase == 0 && model.takes_presses {
                cx.emit(DesktopEvent::Pressed);
            }
            let out = match phase {
                0 => model.modules.pointer_down(x, y),
                1 => model.modules.pointer_moved(x, y),
                _ => model.modules.pointer_up(x, y),
            };
            if let Some((kind, place)) = out.placed {
                println!(
                    "GNOS_UX_DESKTOP_DROP module={} place=[{:.4},{:.4}]",
                    kind.slug(),
                    place.x,
                    place.y
                );
                cx.emit(DesktopEvent::Placed(kind, place));
            }
            if out.changed {
                cx.notify();
            }
        });
    }
}

fn clock(time: &str, date: Option<&str>, rect: (f32, f32, f32, f32)) -> gpui::Div {
    let (x, y, w, h) = rect;
    let prefs = crate::surface_prefs::current();
    let scale = prefs.clock_scale_pct as f32 / 100.0;
    let show_date = prefs.clock_date;
    // The mockup's desktop clock (`render/desk-layer.js` `.dtclock`):
    // right-aligned at the top right, 2.6rem Semibold over a 14px root
    // (36.4 px), a 12.5px date line 4px under it, both at 86 % opacity.
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .flex()
        .flex_col()
        .items_end()
        .justify_start()
        .gap(px(4.0 * scale))
        .opacity(0.86)
        // SET-02D: the operator's size, and the date line or not.
        .child(
            // The mockup's `.dtc-t` sets `letter-spacing: .01em`; GPUI lays
            // glyphs out without tracking, so the digits are placed one by
            // one with the same trailing space (0.364 px at 36.4 px).
            div()
                .flex()
                .flex_row()
                .items_center()
                .relative()
                .left(px(1.0))
                .top(px(-1.5 * scale))
                .children(time.chars().map(|glyph| {
                    div()
                        .font_family(PRODUCT_FONT_SEMIBOLD)
                        .text_size(px(36.4 * scale))
                        .line_height(px(36.4 * scale))
                        .text_color(rgba(COLOR_ON_SURFACE))
                        .mr(px(0.364 * scale))
                        .child(glyph.to_string())
                })),
        )
        .children(date.filter(|_| show_date).map(|d| {
            line(d, COLOR_ON_SURFACE_VARIANT, 12.5 * scale, 16.0 * scale)
                .relative()
                .left(px(1.0))
        }))
}

fn visualiser(bands: &[f32], rect: (f32, f32, f32, f32)) -> gpui::Div {
    let (x, y, w, h) = rect;
    let n = bands.len().max(1) as f32;
    let gap = 4.0;
    let bar = ((w - gap * (n - 1.0)) / n).max(1.0);
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .children(bands.iter().enumerate().map(|(i, v)| {
            let height = (v.clamp(0.0, 1.0) * h).max(2.0);
            div()
                .absolute()
                .left(px(i as f32 * (bar + gap)))
                .top(px(h - height))
                .w(px(bar))
                .h(px(height))
                .rounded(px(bar.min(6.0) / 2.0))
                .bg(rgba(COLOR_PRIMARY))
        }))
}

/// DICTATION-01 / DICTATION-UX-02: the microphone's patch (off the Deck),
/// and the bubble at the anchor `dictation_bubble::place` gave this screen.
///
/// The bubble has one header (the state and the time in it) and the text
/// under it, the model's hypothesis greyed, the live edge where it writes.
/// It hangs from the edge `bubble` names and grows away from it, so it opens
/// toward the inside of the screen. `None`: not on this screen.
#[allow(clippy::too_many_arguments)]
pub fn dictation(
    view: &DictationView,
    rect: (f32, f32, f32, f32),
    radius: f32,
    viewport_height: f32,
    motion: crate::product_indicator::DictationMotion,
    visible_text: String,
    with_patch: bool,
    bubble: Option<DictationBubbleAt>,
    // DICTATION-UX-03: the listening dot's breath (1.0: steady).
    pulse: f32,
) -> gpui::Div {
    let (x, y, w, h) = rect;
    let patch = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius.min(w * 0.5)))
        .when(view.active, |patch| patch.bg(rgba(DICTATION_FILL)))
        .child(crate::icons::icon_element(crate::icons::IconSpec::new(
            "microphone",
            16.0,
            if view.active {
                COLOR_PRIMARY
            } else {
                COLOR_ON_SURFACE_VARIANT
            },
        )));
    let surface = bubble.map(|at| {
        use crate::dictation_bubble::{HEADER_SPAN, TEXT_SPAN, TIMER_SPAN, stagger};
        let openness = motion.extrusion.phase().clamp(0.0, 1.0);
        // DICTATION-UX-03: content clear of the rounded ends, and each part
        // entering after the surface (and leaving before it) in turn.
        let inset = crate::dictation_bubble::content_inset(radius, 2.0 * radius);
        let header_in = stagger(openness, HEADER_SPAN.0, HEADER_SPAN.1);
        let timer_in = stagger(openness, TIMER_SPAN.0, TIMER_SPAN.1);
        let text_in = stagger(openness, TEXT_SPAN.0, TEXT_SPAN.1);
        let height = motion.height.value.max(0.0) * openness;
        let state_label = if view.recording {
            "En écoute"
        } else {
            "Transcription…"
        };
        let elapsed = format!(
            "{}:{:02}",
            view.elapsed_seconds / 60,
            view.elapsed_seconds % 60
        );
        let header = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .flex_shrink_0()
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(4.0))
                    .bg(rgba(COLOR_PRIMARY))
                    .opacity(header_in * if view.recording { pulse } else { 1.0 }),
            )
            .child(div().opacity(header_in).child(crate::product_design::text(
                state_label,
                crate::product_design::ProductTextStyle::Label,
                crate::product_design::ProductDesignContext::default(),
            )))
            .child(div().flex_1())
            .child(div().opacity(timer_in).child(crate::product_design::text(
                elapsed,
                crate::product_design::ProductTextStyle::Caption,
                crate::product_design::ProductDesignContext::default(),
            )));
        // The text keeps its last lines in view: it is laid out from the
        // bottom of its box, and what does not fit leaves by the top.
        let body = div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .justify_end()
            .when(!visible_text.is_empty(), |body| {
                body.child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(6.0))
                        .opacity(text_in)
                        .child(
                            div()
                                .min_w_0()
                                .max_w(px(DICTATION_SURFACE_WIDTH - 2.0 * inset))
                                .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                                .text_size(px(14.0))
                                .line_height(px(18.0))
                                .text_color(rgba(COLOR_ON_SURFACE))
                                .child(fading_tail(&visible_text)),
                        )
                        .child(
                            div()
                                .w(px(2.0))
                                .h(px(18.0))
                                .flex_shrink_0()
                                .rounded(px(1.0))
                                .bg(rgba(COLOR_PRIMARY)),
                        ),
                )
            });
        let placed = div().absolute().left(px(at.x));
        let placed = if at.grows_down {
            placed.top(px(at.edge))
        } else {
            placed.bottom(px((viewport_height - at.edge).max(0.0)))
        };
        placed
            .w(px(DICTATION_SURFACE_WIDTH))
            .h(px(height))
            .rounded(px(radius))
            .bg(rgba(DICTATION_FILL))
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px(px(inset))
            .py(px(8.0))
            .opacity(openness)
            .child(header)
            .child(body)
    });
    // The wrapper fills the surface: a static wrapper would have no height
    // (its only child is absolute), and what a zero-height box holds is
    // clipped away.
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .when(with_patch, |wrapper| wrapper.child(patch))
        .children(surface)
}

/// DICTATION-UX-03: the live text, its last characters still fading in.
fn fading_tail(text: &str) -> gpui::StyledText {
    let tail = crate::dictation_bubble::FADING_TAIL;
    let starts: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    let mut highlights = Vec::new();
    // The newest character the most transparent, the oldest of the tail
    // nearly opaque.
    for (k, &start) in starts.iter().rev().take(tail).enumerate() {
        let end = text[start..]
            .chars()
            .next()
            .map_or(start, |c| start + c.len_utf8());
        let fade = 0.6 * (tail - k) as f32 / tail as f32;
        highlights.push((
            start..end,
            gpui::HighlightStyle {
                fade_out: Some(fade),
                ..Default::default()
            },
        ));
    }
    highlights.sort_by_key(|(range, _)| range.start);
    gpui::StyledText::new(text.to_owned()).with_highlights(highlights)
}

/// DICTATION-UX-02: where the bubble hangs on this screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DictationBubbleAt {
    pub x: f32,
    /// The edge it hangs from: its top when it grows down, its bottom
    /// otherwise.
    pub edge: f32,
    pub grows_down: bool,
}

impl Render for DesktopLayer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.model.read(cx).closed {
            window.remove_window();
            return div();
        }
        let ivory = {
            #[cfg(feature = "component-lab")]
            {
                crate::surface_prefs::current().material.tint == crate::surface_prefs::Tint::Ivory
            }
            #[cfg(not(feature = "component-lab"))]
            {
                false
            }
        };
        crate::theme::set_ivory(ivory);
        let viewport = window.viewport_size();
        let viewport = (f32::from(viewport.width), f32::from(viewport.height));
        let scale = window.scale_factor();
        let (rects, clock_el, vis_el, dict_el, wallpaper, inset, takes_presses) =
            self.model.update(cx, |model, _cx| {
                // The modules live in what the shell leaves free; the wallpaper
                // covers the whole output.
                let [top, right, bottom, left] = model.inset;
                model.modules.set_viewport((
                    (viewport.0 - left - right).max(0.0),
                    (viewport.1 - top - bottom).max(0.0),
                ));
                let shifted = |(x, y, w, h): (f32, f32, f32, f32)| (x + left, y + top, w, h);
                model.device_size = (
                    (viewport.0 * scale).round() as u32,
                    (viewport.1 * scale).round() as u32,
                );
                model.report();
                let mut rects = model.modules.input_rects();
                // MODS-01: a module the hull did not boot is not on the desktop.
                let clock_on = !model.clock_hidden && crate::modules::on_desktop(ModuleKind::Clock);
                let vis_on = crate::modules::on_desktop(ModuleKind::Visualiser);
                if !clock_on && model.modules.dragging() != Some(ModuleKind::Clock) {
                    let clock = model.modules.rect(ModuleKind::Clock);
                    rects.retain(|r| *r != clock);
                }
                if !(model.visualiser_shown() && vis_on) && model.modules.dragging().is_none() {
                    let vis = model.modules.rect(ModuleKind::Visualiser);
                    rects.retain(|r| *r != vis);
                }
                let clock_el = model.time.as_deref().filter(|_| clock_on).map(|t| {
                    clock(
                        t,
                        model.date.as_deref(),
                        shifted(model.modules.rect(ModuleKind::Clock)),
                    )
                });
                let vis_el = (vis_on && !model.bands.is_empty()).then(|| {
                    visualiser(
                        &model.bands,
                        shifted(model.modules.rect(ModuleKind::Visualiser)),
                    )
                });
                // DICTATION-01: the mic patch is a button, so it stays clickable
                // even when it is dark; the surface above it joins the input
                // region only while it is showing.
                let dictation_on = crate::modules::on_desktop(ModuleKind::Dictation);
                let dictation_rect = shifted(model.modules.rect(ModuleKind::Dictation));
                if dictation_on {
                    rects.push(dictation_rect);
                }
                // DICTATION-01: the element is painted by the scene, on the
                // surface that stands above the windows. The desktop layer
                // keeps its place in the input region, so the element stays
                // draggable.
                let dict_el: Option<gpui::Div> = None;
                (
                    rects,
                    clock_el,
                    vis_el,
                    dict_el,
                    model.wallpaper.clone(),
                    model.inset,
                    model.takes_presses,
                )
            });
        let [top, _, _, left] = inset;
        let bounds: Vec<Bounds<gpui::Pixels>> = rects
            .iter()
            .map(|(x, y, w, h)| {
                Bounds::new(point(px(*x + left), px(*y + top)), size(px(*w), px(*h)))
            })
            .collect();
        window.set_input_region(desktop_input_region(takes_presses, bounds).as_deref());
        let mut root = div()
            .id("gnosix-desktop")
            .size_full()
            .relative()
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                    this.pointer(f32::from(e.position.x), f32::from(e.position.y), 0, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                this.pointer(f32::from(e.position.x), f32::from(e.position.y), 1, cx);
            }))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| {
                    this.pointer(f32::from(e.position.x), f32::from(e.position.y), 2, cx);
                }),
            );
        if let Some(c) = clock_el {
            root = root.child(c);
        }
        if let Some(v) = vis_el {
            root = root.child(v);
        }
        if let Some(d) = dict_el {
            root = root.child(d);
        }
        let base = div().size_full().relative();
        let base = match wallpaper {
            // WALL-01: under the modules; it takes no input (the input
            // region is the modules only). Cover, not fill: while the surface
            // takes its final size, a picture prepared for the previous one is
            // cropped a little rather than stretched.
            Some(path) => base.child(
                gpui::img(path)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            ),
            // PARITE-AGNOSIX: the mockup's default ground when no picture is
            // chosen: its radial pools, ground gradient and dot weave, exact.
            None => {
                let (w, h) = (
                    viewport.0.round().max(1.0) as u32,
                    viewport.1.round().max(1.0) as u32,
                );
                if self
                    .fallback
                    .as_ref()
                    .is_none_or(|((fw, fh, fivory), _)| (*fw, *fh, *fivory) != (w, h, ivory))
                {
                    let pixels = agnosix_wallpaper_image(w, h);
                    let image = Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]));
                    if let Some((_, old)) = self.fallback.replace(((w, h, ivory), image)) {
                        cx.drop_image(old, None);
                    }
                }
                let image = self
                    .fallback
                    .as_ref()
                    .expect("fallback image was just prepared")
                    .1
                    .clone();
                base.child(gpui::img(image).absolute().top_0().left_0().size_full())
            }
        };
        base.child(root.absolute().top_0().left_0())
    }
}

/// The Agnosix default desktop ground: the `lueur` wallpaper of `gnu6/desk`
/// `index.html` (`radial-gradient(60% 70% at 18% 30%, …)`, the 160° ground
/// gradient, and the 22×26 dot weave at `rgba(0,0,0,.18)`). Rasterised once
/// per output size into BGRA, as GPUI's `RenderImage` expects.
fn agnosix_wallpaper_image(width: u32, height: u32) -> image::RgbaImage {
    let (wf, hf) = (width.max(1) as f32, height.max(1) as f32);
    let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            let [r, g, b] = agnosix_wallpaper_rgb(x as f32 + 0.5, y as f32 + 0.5, wf, hf);
            bytes.extend_from_slice(&[b, g, r, 255]);
        }
    }
    image::RgbaImage::from_raw(width, height, bytes)
        .expect("the wallpaper buffer has exactly width × height × 4 bytes")
}

/// One pixel of the `lueur` ground, composited in the wallpaper's CSS order
/// (the first radial gradient list entry is on top): ground gradient, wp-3
/// pool, wp-2 pool, wp-1 pool, then the dot weave.
pub(crate) fn agnosix_wallpaper_rgb(x: f32, y: f32, width: f32, height: f32) -> [u8; 3] {
    let (wp, dot) = crate::theme::wallpaper_colours();
    let f = |c: u8| f32::from(c);
    let wp1 = [f(wp[0][0]), f(wp[0][1]), f(wp[0][2])];
    let wp2 = [f(wp[1][0]), f(wp[1][1]), f(wp[1][2])];
    let wp3 = [f(wp[2][0]), f(wp[2][1]), f(wp[2][2])];
    let wp4 = [f(wp[3][0]), f(wp[3][1]), f(wp[3][2])];
    let wp5 = [f(wp[4][0]), f(wp[4][1]), f(wp[4][2])];
    let wp6 = [f(wp[5][0]), f(wp[5][1]), f(wp[5][2])];
    let lerp = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    let over = |dst: [f32; 3], src: [f32; 3], alpha: f32| -> [f32; 3] {
        [
            dst[0] * (1.0 - alpha) + src[0] * alpha,
            dst[1] * (1.0 - alpha) + src[1] * alpha,
            dst[2] * (1.0 - alpha) + src[2] * alpha,
        ]
    };
    // linear-gradient(160deg, wp-4, wp-5 60%, wp-6): CSS angles run clockwise
    // from up, so 160° points down and a little right.
    let theta = 160.0_f32.to_radians();
    let (dx, dy) = (theta.sin(), -theta.cos());
    let line = (width * dx).abs() + (height * dy).abs();
    let t = (((x - width / 2.0) * dx + (y - height / 2.0) * dy) / line + 0.5).clamp(0.0, 1.0);
    let mut rgb = if t <= 0.6 {
        lerp(wp4, wp5, t / 0.6)
    } else {
        lerp(wp5, wp6, (t - 0.6) / 0.4)
    };
    // radial-gradient(Rx Ry at Cx Cy, colour 0, transparent stop).
    struct Pool {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        stop: f32,
        colour: [f32; 3],
    }
    let pools = [
        Pool {
            cx: 0.55,
            cy: 0.20,
            rx: 0.40,
            ry: 0.40,
            stop: 0.70,
            colour: wp3,
        },
        Pool {
            cx: 0.80,
            cy: 0.70,
            rx: 0.50,
            ry: 0.60,
            stop: 0.65,
            colour: wp2,
        },
        Pool {
            cx: 0.18,
            cy: 0.30,
            rx: 0.60,
            ry: 0.70,
            stop: 0.60,
            colour: wp1,
        },
    ];
    for pool in pools {
        let nx = (x - pool.cx * width) / (pool.rx * width);
        let ny = (y - pool.cy * height) / (pool.ry * height);
        let distance = (nx * nx + ny * ny).sqrt();
        let alpha = (1.0 - distance / pool.stop).clamp(0.0, 1.0);
        if alpha > 0.0 {
            rgb = over(rgb, pool.colour, alpha);
        }
    }
    // The dot weave: radial-gradient(rgba(0,0,0,.18) 1.4px, transparent
    // 1.6px), background-size: 22px 26px; at 1× the tile paints a 2×4 px
    // dot (ellipse rx 1, ry 2 around the 11,13 tile centre).
    let tx = (x.rem_euclid(22.0) - 11.0) / 1.0;
    let ty = (y.rem_euclid(26.0) - 13.0) / 2.0;
    if tx * tx + ty * ty <= 1.0 {
        rgb = over(
            rgb,
            [f(dot[0]), f(dot[1]), f(dot[2])],
            f32::from(dot[3]) / 255.0,
        );
    }
    [
        rgb[0].round().clamp(0.0, 255.0) as u8,
        rgb[1].round().clamp(0.0, 255.0) as u8,
        rgb[2].round().clamp(0.0, 255.0) as u8,
    ]
}

/// Open the desktop surface for one output and return its model.
pub fn open_desktop_layer(
    cx: &mut App,
    display_id: Option<gpui::DisplayId>,
) -> Option<Entity<DesktopModel>> {
    let model = cx.new(|_| DesktopModel::default());
    let for_window = model.clone();
    cx.open_window(
        gpui::WindowOptions {
            titlebar: None,
            window_bounds: Some(gpui::WindowBounds::Windowed(Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(0.0), px(0.0)),
            })),
            display_id,
            app_id: Some(DESKTOP_NAMESPACE.to_owned()),
            window_background: gpui::WindowBackgroundAppearance::Transparent,
            kind: gpui::WindowKind::LayerShell(gpui::layer_shell::LayerShellOptions {
                namespace: DESKTOP_NAMESPACE.to_owned(),
                layer: gpui::layer_shell::Layer::Background,
                anchor: gpui::layer_shell::Anchor::TOP
                    | gpui::layer_shell::Anchor::RIGHT
                    | gpui::layer_shell::Anchor::BOTTOM
                    | gpui::layer_shell::Anchor::LEFT,
                // Under the shell's own reservation too: the wallpaper is the
                // whole output's, what a translucent Bar shows through.
                exclusive_zone: Some(px(-1.0)),
                keyboard_interactivity: gpui::layer_shell::KeyboardInteractivity::None,
                ..Default::default()
            }),
            ..Default::default()
        },
        move |_, cx| cx.new(|cx| DesktopLayer::new(for_window, cx)),
    )
    .map_err(|e| eprintln!("GNOS_UX_DESKTOP open failed={e}"))
    .ok()?;
    println!("GNOS_UX_DESKTOP state=opened namespace={DESKTOP_NAMESPACE}");
    Some(model)
}

#[cfg(test)]
mod wallpaper_tests {
    use super::*;

    #[test]
    fn the_default_ground_matches_the_mockup_pools_and_dot_weave() {
        // Samples from the maquette's `lueur` background at 916×1042.
        for (x, y, expected) in [
            (200.5, 150.5, [106u8, 81, 48]),
            (450.5, 50.5, [106, 83, 51]),
            (100.5, 500.5, [96, 73, 44]),
            (800.5, 500.5, [62, 46, 28]),
            (800.5, 800.5, [75, 56, 32]),
        ] {
            let got = agnosix_wallpaper_rgb(x, y, 916.0, 1042.0);
            for c in 0..3 {
                assert!(
                    (i32::from(got[c]) - i32::from(expected[c])).abs() <= 2,
                    "({x},{y}) channel {c}: {got:?} vs {expected:?}"
                );
            }
        }
        // A dot cell (x 10..11 mod 22, y 11..14 mod 26) is darker than its
        // neighbour outside the dot.
        let dot = agnosix_wallpaper_rgb(120.5, 141.5, 916.0, 1042.0);
        let plain = agnosix_wallpaper_rgb(124.5, 141.5, 916.0, 1042.0);
        assert!(dot[0] + dot[1] + dot[2] < plain[0] + plain[1] + plain[2]);
    }

    #[test]
    fn the_wallpaper_image_is_bgra_of_the_requested_size() {
        let image = agnosix_wallpaper_image(22, 26);
        assert_eq!(image.dimensions(), (22, 26));
        let [r, g, b] = agnosix_wallpaper_rgb(0.5, 0.5, 22.0, 26.0);
        assert_eq!(&image.as_raw()[..4], &[b, g, r, 255]);
    }
}
