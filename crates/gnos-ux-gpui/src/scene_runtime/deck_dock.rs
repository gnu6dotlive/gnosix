//! DECK-01: the Deck in the scene: its pins, its cards' measure, its
//! motion, pointer, wave and receipts.

use super::*;

/// Agnosix M6: a rounded rectangle rotated `angle` radians clockwise about
/// `(cx, cy)`, appended to a GPUI path builder (the fan's cards have no DOM
/// rotation; their faces and pips are painted in a canvas under the labels).
#[cfg(all(feature = "component-lab", feature = "r13-production-client"))]
fn add_rotated_round_rect(
    builder: &mut gpui::PathBuilder,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    radius: f32,
    angle: f32,
) {
    let hw = w / 2.0;
    let hh = h / 2.0;
    let r = radius.clamp(0.0, hw.min(hh));
    let k = 0.552_284_8 * r;
    let (sin, cos) = angle.sin_cos();
    let at = |x: f32, y: f32| {
        gpui::point(
            gpui::px(cx + x * cos - y * sin),
            gpui::px(cy + x * sin + y * cos),
        )
    };
    builder.move_to(at(-hw + r, -hh));
    builder.line_to(at(hw - r, -hh));
    builder.cubic_bezier_to(at(hw, -hh + r), at(hw - r + k, -hh), at(hw, -hh + r - k));
    builder.line_to(at(hw, hh - r));
    builder.cubic_bezier_to(at(hw - r, hh), at(hw, hh - r + k), at(hw - r + k, hh));
    builder.line_to(at(-hw + r, hh));
    builder.cubic_bezier_to(at(-hw, hh - r), at(-hw + r - k, hh), at(-hw, hh - r + k));
    builder.line_to(at(-hw, -hh + r));
    builder.cubic_bezier_to(at(-hw + r, -hh), at(-hw, -hh + r - k), at(-hw + r - k, -hh));
    builder.close();
}

/// One fan card's rotated face and pip, painted behind its upright labels.
#[cfg(all(feature = "component-lab", feature = "r13-production-client"))]
#[derive(Clone, Copy)]
struct FanBackdrop {
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    radius: f32,
    angle: f32,
    fill: gpui::Rgba,
    border: gpui::Rgba,
    pip: Option<(f32, f32, f32, f32, f32, gpui::Rgba)>,
}

#[cfg(all(feature = "component-lab", feature = "r13-production-client"))]
impl FanBackdrop {
    fn paint(&self, window: &mut gpui::Window, offset: (f32, f32)) {
        let cx = self.cx + offset.0;
        let cy = self.cy + offset.1;
        // A rounded shadow under the face, then the face and its edge.
        let mut shadow = gpui::PathBuilder::fill();
        add_rotated_round_rect(
            &mut shadow,
            cx,
            cy + 3.0,
            self.w + 3.0,
            self.h + 3.0,
            self.radius + 1.5,
            self.angle,
        );
        if let Ok(path) = shadow.build() {
            window.paint_path(path, gpui::rgba(0x00000026));
        }
        let mut fill = gpui::PathBuilder::fill();
        add_rotated_round_rect(&mut fill, cx, cy, self.w, self.h, self.radius, self.angle);
        if let Ok(path) = fill.build() {
            window.paint_path(path, self.fill);
        }
        let mut border = gpui::PathBuilder::stroke(gpui::px(1.0));
        add_rotated_round_rect(&mut border, cx, cy, self.w, self.h, self.radius, self.angle);
        if let Ok(path) = border.build() {
            window.paint_path(path, self.border);
        }
        if let Some((px_cx, px_cy, pw, ph, pr, color)) = self.pip {
            let mut pip = gpui::PathBuilder::fill();
            add_rotated_round_rect(
                &mut pip,
                px_cx + offset.0,
                px_cy + offset.1,
                pw,
                ph,
                pr,
                self.angle,
            );
            if let Ok(path) = pip.build() {
                window.paint_path(path, color);
            }
        }
    }
}

/// DECK-01B: the label tab's width: the shaped name plus its padding, never
/// narrower than a card.
#[cfg(feature = "component-lab")]
pub(super) fn deck_label_width(window: &Window, label: &str) -> f32 {
    use crate::deck::wave::{LABEL_PAD, LABEL_PX};
    (deck_text_width(window, label, LABEL_PX) + 2.0 * LABEL_PAD)
        .max(crate::deck::current_look().card_w)
}

/// The shaped width of one line of text at `size`.
#[cfg(feature = "component-lab")]
pub(super) fn deck_text_width(window: &Window, text: &str, size: f32) -> f32 {
    let run = gpui::TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color: gpui::Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .layout_line(text, px(size), &[run], None);
    f32::from(line.width)
}

/// BAR-01J: how long an interrupted leg slows down before the Bar turns, as
/// a share of a leg (60–200 ms).
pub(super) const DECELERATION_SHARE: f32 = 0.12;

/// DECK-01A: the pins store, read once at start on the native rail. A
/// malformed file is reported and treated as no pins; it is never rewritten
/// (DECK-01D: the second value says whether the store may be written).
/// ADR-015: the third value is whether no pin preference exists yet (the
/// store file is absent), so the default hand may fill the Deck.
#[cfg(feature = "component-lab")]
pub(super) fn load_deck_pins(native: bool) -> (crate::deck::DeckPins, bool, bool) {
    if !native {
        return (crate::deck::DeckPins::default(), false, false);
    }
    let Some(path) = crate::deck::DeckPins::default_path() else {
        println!("GNOS_UX_DECK_PINS status=no_state_dir count=0");
        return (crate::deck::DeckPins::default(), false, true);
    };
    let absent = !path.exists();
    match crate::deck::DeckPins::load(&path) {
        Ok(pins) => {
            println!(
                "GNOS_UX_DECK_PINS status=loaded count={}",
                pins.pinned.len()
            );
            (pins, true, absent)
        }
        Err(error) => {
            println!("GNOS_UX_DECK_PINS status=refused count=0 detail={error}");
            (crate::deck::DeckPins::default(), false, false)
        }
    }
}

impl SceneHost {
    /// ADR-018/V-006: whether the stacked tokens want to be spread: a
    /// surface in use, the pointer near their row, or the keyboard on a
    /// Deck module (the mockup's `used || near || kbOn`).
    pub(super) fn module_spread_target(&self) -> bool {
        if self.settings.is_open() || self.stack.is_visible() || self.deck_keys_active() {
            return true;
        }
        self.deck_last_pointer.is_some_and(|(px, py)| {
            self.deck_shape.as_ref().is_some_and(|shape| {
                shape.modules.iter().any(|(_, r)| {
                    px >= r.x - 24.0
                        && px <= r.x + r.width + 24.0
                        && py >= r.y - 24.0
                        && py <= r.y + r.height + 24.0
                })
            })
        })
    }

    /// V-006: whether the spread still has to move toward its target.
    pub(super) fn deck_spread_needs_driver(&self) -> bool {
        let target = if self.module_spread_target() {
            1.0
        } else {
            0.0
        };
        self.deck_spread_moving || (self.deck_spread - target).abs() > 0.0005
    }

    /// V-006: advance the tokens' spread exponentially toward its target
    /// (`approach(..., 70 / tempo, reduced)` in the mockup); true while it
    /// still moves.
    pub(super) fn tick_deck_spread(&mut self, now: Instant, reduced: bool) -> bool {
        let target = if self.module_spread_target() {
            1.0
        } else {
            0.0
        };
        let previous = self.deck_spread;
        let was_moving = self.deck_spread_moving;
        if reduced {
            let changed = (previous - target).abs() > 0.0005;
            self.deck_spread = target;
            self.deck_spread_at = None;
            if changed || was_moving {
                println!(
                    "GNOS_UX_DECK_SPREAD state=settled value={:.3} frames=0",
                    self.deck_spread
                );
            }
            self.deck_spread_moving = false;
            self.deck_spread_frames = 0;
            return false;
        }
        let dt = self
            .deck_spread_at
            .map_or(1.0 / 60.0, |last| {
                now.saturating_duration_since(last).as_secs_f32()
            })
            .clamp(1.0e-4, 0.1);
        self.deck_spread_at = Some(now);
        let next = crate::deck::spread_approach(previous, target, dt, self.motion_tempo(), false);
        let moving = (next - target).abs() > 0.0005;
        self.deck_spread = if moving { next } else { target };
        if moving {
            self.deck_spread_frames += 1;
            self.deck_spread_moving = true;
        } else {
            if was_moving {
                println!(
                    "GNOS_UX_DECK_SPREAD state=settled value={:.3} frames={}",
                    self.deck_spread, self.deck_spread_frames
                );
            }
            self.deck_spread_moving = false;
            self.deck_spread_frames = 0;
            self.deck_spread_at = None;
        }
        moving
    }

    /// DECK-01B: advances the magnification wave (DECK-01D: and a drag's
    /// gaps); true while either moves.
    pub(super) fn tick_deck(&mut self) -> bool {
        #[cfg(feature = "component-lab")]
        if self.review_native_rail {
            if self.deck_wave.needs_frame() {
                self.deck_wave_frames += 1;
            }
            let now = Instant::now();
            let reduced = self.effective_reduced_motion();
            let wave = self.deck_wave.tick(now, reduced);
            let drag = self
                .deck_drag
                .as_mut()
                .is_some_and(|drag| drag.tick(now, reduced));
            let hide = self.tick_deck_hide();
            let spread = self.tick_deck_spread(now, reduced);
            return wave || drag || hide || spread;
        }
        false
    }

    /// DECK-01A/B: the Deck's content: appcards at their wave size,
    /// separators, the AppStack control's slot and the label tab's text,
    /// placed from this frame's `DeckShape` (relative to the Deck's base).
    /// `origin` is where the Dock's own element stands; `control` fills the
    /// control slot (the AppStack button, or the search field while the
    /// AppStack is out, DECK-01C).
    // Called only from the product Dock, which the R13 client builds.
    #[cfg(all(feature = "component-lab", feature = "r13-production-client"))]
    pub(super) fn deck_dock(
        &mut self,
        dock: gpui::Div,
        origin: (f32, f32),
        affordance: Option<gpui::AnyElement>,
        field_painted: bool,
        window: &Window,
        cx: &gpui::App,
    ) -> gpui::Div {
        use crate::deck::MAX_DOTS;
        use crate::reference_bar::{
            COLOR_CARD_INK, COLOR_ON_SURFACE, COLOR_ON_SURFACE_VARIANT, COLOR_OUTLINE_VARIANT,
            COLOR_PRIMARY, COLOR_SURFACE_CONTAINER_HIGHEST,
        };
        let Some(shape) = self.deck_shape.clone() else {
            return dock;
        };
        let cards = self.deck_cards.clone();
        // DECK-01D: a card being carried is the ghost, not a card.
        let carried = self
            .deck_drag
            .as_ref()
            .filter(|drag| matches!(drag.source, crate::deck::drag::DragSource::Card { .. }))
            .map(|drag| drag.key.clone());
        let mut dock = dock;
        let prefs = crate::surface_prefs::current();
        let deck_prefs = prefs.deck_look.clone();
        let look = self.deck_look;
        use crate::surface_prefs::{CardFace, CardForm, ModuleForm};
        let form = deck_prefs.card_form;
        let tile = form == CardForm::Tile;
        let dark = tile || deck_prefs.card_face == CardFace::Dark;
        let radius_base = if tile { 12.0 } else { 5.0 };
        let face_bg = || {
            if dark {
                crate::theme::fixed(0x252b31ff)
            } else {
                crate::theme::fixed(0xf7f3edff)
            }
        };
        let face_border = || {
            if dark {
                crate::theme::fixed(0x454c54ff)
            } else {
                crate::theme::fixed(crate::theme::edge_warm())
            }
        };
        let face_ink = || {
            if dark {
                crate::theme::fixed(0xf7f3edff)
            } else {
                crate::theme::fixed(0x111418ff)
            }
        };
        let suit_red = |red: bool, dark_face: bool| {
            if !red {
                face_ink()
            } else if dark_face {
                crate::theme::fixed(0xffb4abff)
            } else {
                crate::theme::fixed(0xb3261eff)
            }
        };
        let card_name = |name: &str, unit: f32, card_w: f32, ink: gpui::Rgba| -> gpui::Div {
            if form == CardForm::Tarot {
                div()
                    .absolute()
                    .left(px(2.0 * unit))
                    .bottom(px(5.0 * unit))
                    .w(px((card_w - 4.0 * unit).max(4.0)))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(div().w_full().h(px(1.0)).bg(ink))
                    .child(
                        div()
                            .mt(px(2.0 * unit))
                            .w_full()
                            .flex()
                            .justify_center()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_family(crate::product_fonts::PRODUCT_FONT_SEMIBOLD)
                            .text_size(px(8.0 * unit))
                            .line_height(px(10.0 * unit))
                            .text_color(ink)
                            .child(name.to_uppercase()),
                    )
            } else {
                div()
                    .absolute()
                    .left(px(1.0))
                    .bottom(px(4.0 * unit))
                    .w(px((card_w - 2.0).max(8.0)))
                    .flex()
                    .justify_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                    .text_size(px(11.0 * unit))
                    .line_height(px(12.0 * unit))
                    .text_color(ink)
                    .child(name.to_owned())
            }
        };
        // Agnosix M6: a fanned hand's cards are turned about their centres;
        // GPUI lays out axis-aligned boxes, so the rotated faces, edges and
        // pip plates are painted in one canvas under the upright labels.
        let fan_backdrops: Vec<FanBackdrop> = cards
            .iter()
            .zip(shape.cards.iter().zip(&shape.scales))
            .enumerate()
            .filter_map(|(i, (card, (rect, scale)))| {
                if carried.as_deref() == Some(card.key.as_str()) {
                    return None;
                }
                let angle = shape.rotations.get(i).copied().unwrap_or(0.0);
                if angle.abs() <= 0.001 {
                    return None;
                }
                let unit = *scale;
                let card_w = rect.width;
                let card_h = rect.height;
                let pip_base = if tile {
                    (look.card_w - 2.0) * 0.64
                } else {
                    (look.card_w - 2.0) * 0.52
                };
                let pip = pip_base * unit;
                let cx = rect.x - origin.0 + card_w / 2.0;
                let cy = rect.y - origin.1 + card_h / 2.0;
                let pip = if tile {
                    None
                } else {
                    let offset = if form == CardForm::Tarot {
                        -8.0 * unit
                    } else {
                        0.0
                    };
                    Some((
                        cx,
                        cy + offset,
                        pip,
                        pip,
                        pip * 0.30,
                        crate::theme::fixed(crate::deck::stack_view::pip_colour(&card.key)),
                    ))
                };
                Some(FanBackdrop {
                    cx,
                    cy,
                    w: card_w,
                    h: card_h,
                    radius: radius_base * unit,
                    angle,
                    fill: face_bg(),
                    border: face_border(),
                    pip,
                })
            })
            .collect();
        if !fan_backdrops.is_empty() {
            let layer = gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let offset = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    for backdrop in &fan_backdrops {
                        backdrop.paint(window, offset);
                    }
                },
            )
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .w(px(shape.base.width))
            .h(px(shape.base.height));
            dock = dock.child(layer);
        }
        for (i, (card, (rect, scale))) in cards
            .iter()
            .zip(shape.cards.iter().zip(&shape.scales))
            .enumerate()
        {
            if carried.as_deref() == Some(card.key.as_str()) {
                continue;
            }
            let rotated = shape.rotations.get(i).copied().unwrap_or(0.0).abs() > 0.001;
            let unit = *scale;
            let card_w = rect.width;
            let card_h = rect.height;
            let ink = face_ink();
            let pip_base = if tile {
                (look.card_w - 2.0) * 0.64
            } else {
                (look.card_w - 2.0) * 0.52
            };
            let pip = pip_base * unit;
            let joker = crate::macros::joker_macro(&card.key).and_then(crate::macros::get);
            let glyph = match joker {
                Some(def) => crate::icons::icon(
                    def.icon,
                    pip * 0.70,
                    if tile {
                        crate::macros::JOKER_COLOUR
                    } else {
                        0x111418ff
                    },
                )
                .into_any_element(),
                None => match card.icon.as_deref().and_then(|name| self.app_icon(name)) {
                    Some(path) => gpui::img(path)
                        .w(px(pip * 0.70))
                        .h(px(pip * 0.70))
                        .rounded(px(4.0 * unit))
                        .into_any_element(),
                    None => div()
                        .size(px(pip * 0.70))
                        .rounded(px(if tile { 6.0 * unit } else { 7.0 * unit }))
                        .bg(if tile {
                            crate::theme::fixed(0x252b31ff)
                        } else {
                            crate::theme::fixed(0x111418ff)
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                        .text_size(px((if tile { 14.0 } else { 12.0 }) * unit))
                        .text_color(if tile {
                            crate::theme::fixed(0xf7f3edff)
                        } else {
                            crate::theme::fixed(0x111418ff)
                        })
                        .child(card.badge())
                        .into_any_element(),
                },
            };
            let pip_colour = if joker.is_some() {
                (crate::macros::JOKER_COLOUR << 8) | 0xff
            } else {
                crate::deck::stack_view::pip_colour(&card.key)
            };
            let pip_el = if tile {
                div()
                    .absolute()
                    .left(px((card_w - pip) / 2.0))
                    .top(px((card_h - pip) / 2.0))
                    .w(px(pip))
                    .h(px(pip))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph)
            } else {
                div()
                    .absolute()
                    .left(px((card_w - pip) / 2.0))
                    .top(px(if form == CardForm::Tarot {
                        (card_h - pip) / 2.0 - 8.0 * unit
                    } else {
                        (card_h - pip) / 2.0
                    }))
                    .w(px(pip))
                    .h(px(pip))
                    .rounded(px(pip * 0.30))
                    .when(!rotated, |d| d.bg(crate::theme::fixed(pip_colour)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph)
            };
            let mut face = div()
                .absolute()
                .left(px(rect.x - origin.0))
                .top(px(rect.y - origin.1))
                .w(px(card_w))
                .h(px(card_h))
                .rounded(px(radius_base * unit))
                .when(!rotated, |d| {
                    d.bg(face_bg())
                        .border_1()
                        .border_color(face_border())
                        .shadow(vec![
                            gpui::BoxShadow::new(px(0.0), px(3.0 * unit), rgba(0x00000059).into())
                                .blur_radius(px(10.0 * unit)),
                        ])
                })
                .child(pip_el);
            if !tile {
                let red = card.suit == "♦" || card.suit == "♥";
                let idx_ink = suit_red(red, dark);
                let initial = card
                    .name
                    .chars()
                    .find(|c| c.is_alphanumeric())
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_default();
                face = face
                    .child(
                        div()
                            .absolute()
                            .left(px(3.0 * unit))
                            .top(px(3.0 * unit))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .font_family(crate::product_fonts::PRODUCT_FONT_BOLD)
                                    .text_size(px(10.0 * unit))
                                    .line_height(px(10.0 * unit))
                                    .text_color(idx_ink)
                                    .child(initial),
                            )
                            .child(
                                div()
                                    .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                                    .text_size(px(9.0 * unit))
                                    .line_height(px(9.0 * unit))
                                    .text_color(idx_ink)
                                    .child(card.suit),
                            ),
                    )
                    .child(card_name(&card.name, unit, card_w, ink));
            }
            // Running indicator: at most three dots under the face.
            if !card.windows.is_empty() {
                let dot = if card.focused {
                    crate::theme::rgba(COLOR_PRIMARY)
                } else {
                    crate::theme::rgba(COLOR_ON_SURFACE_VARIANT)
                };
                let dots = (0..card.windows.len().min(MAX_DOTS))
                    .map(move |_| div().w(px(4.0)).h(px(4.0)).rounded_full().bg(dot));
                let mut dots = div()
                    .absolute()
                    .left(px(0.0))
                    .w(px(card_w))
                    .flex()
                    .justify_center()
                    .gap(px(3.0))
                    .children(dots);
                dots = if shape.grows_up && form != CardForm::Tarot {
                    dots.bottom(px(2.0 * unit))
                } else {
                    dots.top(px(2.0 * unit))
                };
                face = face.child(dots);
            }
            dock = dock.child(face);
        }
        for rect in &shape.separators {
            dock = dock.child(
                div()
                    .absolute()
                    .left(px(rect.x - origin.0))
                    .top(px(rect.y - origin.1))
                    .w(px(rect.width))
                    .h(px(rect.height))
                    .bg(rgba(COLOR_OUTLINE_VARIANT)),
            );
        }
        // The label rides the tab's outer edge and shows only where the tab
        // has extruded.
        if let (Some(tab), Some(label)) = (&shape.tab, self.deck_wave.label()) {
            let clip = tab.clip;
            let text = tab.text_box;
            // DECK-01D: a sheet's rows are uncovered under the label as the
            // tab extrudes; they ride its crest with it.
            let rows = self
                .deck_sheet_rows()
                .map(|(rows, lines, _)| self.deck_sheet_children(rows, lines, (clip.x, clip.y)))
                .unwrap_or_default();
            dock = dock.child(
                div()
                    .absolute()
                    .left(px(clip.x - origin.0))
                    .top(px(clip.y - origin.1))
                    .w(px(clip.width))
                    .h(px(clip.height))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(text.x - clip.x))
                            .top(px(text.y - clip.y))
                            .w(px(text.width))
                            .h(px(text.height))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                            .text_size(px(crate::deck::wave::LABEL_PX))
                            .text_color(rgba(COLOR_ON_SURFACE))
                            .whitespace_nowrap()
                            .child(label.to_owned()),
                    )
                    .children(rows),
            );
        }
        // DECK-MOD-01 / Agnosix M6: the modules are 32 px round ivory tokens
        // at the row's bottom (the mockup's `moduleForm: tokens`): the same
        // edge and shadow as the cards, a 13 px darker glyph.
        let stack_out = self.stack.is_visible()
            && self.stack.content() == crate::deck::stack::PanelContent::AppStack;
        let settings_open = self.settings.is_open();
        let dictation = self.dictation_face();
        let module_cards = deck_prefs.module_form == ModuleForm::Cards;
        let module_base = if module_cards {
            look.card_w
        } else {
            look.module_w
        };
        for (module, rect) in &shape.modules {
            use crate::deck::modules::{DeckModuleId, DictationFace};
            let scale = rect.width / module_base;
            let (glyph_color, opacity) = match module {
                DeckModuleId::Settings if settings_open => (COLOR_PRIMARY, 1.0),
                DeckModuleId::Dictation => match dictation {
                    DictationFace::Recording => (COLOR_PRIMARY, 1.0),
                    DictationFace::Transcribing => (COLOR_PRIMARY, 1.0),
                    DictationFace::Idle => (COLOR_CARD_INK, 1.0),
                    DictationFace::Unavailable => (COLOR_CARD_INK, 0.55),
                },
                _ => (COLOR_CARD_INK, 1.0),
            };
            if module_cards {
                let pip_base = if tile {
                    (look.card_w - 2.0) * 0.64
                } else {
                    (look.card_w - 2.0) * 0.52
                };
                let pip = pip_base * scale;
                let module_colour = match module {
                    DeckModuleId::Dictation => 0xa1a6adff,
                    DeckModuleId::Settings => 0xe0af68ff,
                    DeckModuleId::AppStack => 0xff8e40ff,
                };
                let glyph_tint = if tile { module_colour } else { 0x111418ff };
                let glyph = crate::icons::icon(module.icon(), pip * 0.70, glyph_tint);
                let pip_el = if tile {
                    div()
                        .absolute()
                        .left(px((rect.width - pip) / 2.0))
                        .top(px((rect.height - pip) / 2.0))
                        .w(px(pip))
                        .h(px(pip))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glyph)
                } else {
                    div()
                        .absolute()
                        .left(px((rect.width - pip) / 2.0))
                        .top(px(if form == CardForm::Tarot {
                            (rect.height - pip) / 2.0 - 8.0 * scale
                        } else {
                            (rect.height - pip) / 2.0
                        }))
                        .w(px(pip))
                        .h(px(pip))
                        .rounded(px(pip * 0.30))
                        .bg(crate::theme::fixed(module_colour))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glyph)
                };
                let label = match module {
                    DeckModuleId::Dictation => Some(gnos_i18n::t("Dictation").to_owned()),
                    DeckModuleId::Settings => Some(gnos_i18n::t("Settings").to_owned()),
                    DeckModuleId::AppStack => Some(gnos_i18n::t("Applications").to_owned()),
                };
                let mut card = div()
                    .absolute()
                    .left(px(rect.x - origin.0))
                    .top(px(rect.y - origin.1))
                    .w(px(rect.width))
                    .h(px(rect.height))
                    .rounded(px(radius_base * scale))
                    .bg(face_bg())
                    .border_1()
                    .border_color(face_border())
                    .shadow(vec![
                        gpui::BoxShadow::new(px(0.0), px(3.0 * scale), rgba(0x00000059).into())
                            .blur_radius(px(10.0 * scale)),
                    ])
                    .opacity(opacity)
                    .child(pip_el);
                if !tile && let Some(label) = label {
                    card = card.child(card_name(&label, scale, rect.width, face_ink()));
                }
                if settings_open && *module == DeckModuleId::Settings {
                    card = card.border_color(crate::theme::rgba(COLOR_PRIMARY));
                }
                dock = dock.child(card);
            } else {
                let glyph = crate::icons::icon(module.icon(), 13.0 * scale, glyph_color);
                dock = dock.child(
                    div()
                        .absolute()
                        .left(px(rect.x - origin.0))
                        .top(px(rect.y - origin.1))
                        .w(px(rect.width))
                        .h(px(rect.height))
                        .rounded(px(rect.width / 2.0))
                        .bg(rgba(crate::reference_bar::COLOR_IVORY))
                        .border_1()
                        .border_color(crate::theme::fixed(crate::theme::edge_warm()))
                        .shadow(vec![
                            gpui::BoxShadow::new(px(0.0), px(3.0 * scale), rgba(0x00000059).into())
                                .blur_radius(px(10.0 * scale)),
                        ])
                        .opacity(opacity)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(glyph),
                );
            }
        }
        // V-006: the keyboard's deck focus ring (Tab from the Bar), on the
        // module token the keyboard stands on.
        let key_module = self.deck_key_focus_module();
        let key_menu = self.deck_key_focus_menu();
        if let Some((_, rect)) = key_module
            .and_then(|focused| shape.modules.iter().find(|(module, _)| *module == focused))
        {
            let radius = if module_cards {
                radius_base * (rect.width / module_base)
            } else {
                rect.width / 2.0
            };
            dock = dock.child(
                div()
                    .absolute()
                    .left(px(rect.x - origin.0 - 3.0))
                    .top(px(rect.y - origin.1 - 3.0))
                    .w(px(rect.width + 6.0))
                    .h(px(rect.height + 6.0))
                    .rounded(px(radius + 3.0))
                    .border_2()
                    .border_color(rgba(COLOR_PRIMARY)),
            );
        }
        // ADR-018: the modules as one « Modules » token opening their sheet.
        if let Some(rect) = shape.menu {
            let scale = rect.width / look.module_w.max(1.0);
            let hot = self.deck_menu_sheet_open();
            let glyph = crate::icons::icon("category", 13.0 * scale, COLOR_CARD_INK);
            dock = dock.child(
                div()
                    .absolute()
                    .left(px(rect.x - origin.0))
                    .top(px(rect.y - origin.1))
                    .w(px(rect.width))
                    .h(px(rect.height))
                    .rounded(px(rect.width / 2.0))
                    .bg(rgba(crate::reference_bar::COLOR_IVORY))
                    .border_1()
                    .border_color(if hot || key_menu {
                        crate::theme::rgba(COLOR_PRIMARY)
                    } else {
                        crate::theme::fixed(crate::theme::edge_warm())
                    })
                    .shadow(vec![
                        gpui::BoxShadow::new(px(0.0), px(3.0 * scale), rgba(0x00000059).into())
                            .blur_radius(px(10.0 * scale)),
                    ])
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph),
            );
            if key_menu {
                dock = dock.child(
                    div()
                        .absolute()
                        .left(px(rect.x - origin.0 - 3.0))
                        .top(px(rect.y - origin.1 - 3.0))
                        .w(px(rect.width + 6.0))
                        .h(px(rect.height + 6.0))
                        .rounded(px(rect.width / 2.0 + 3.0))
                        .border_2()
                        .border_color(rgba(COLOR_PRIMARY)),
                );
            }
        }
        // ADR-011/V-006: the stash handle just right of the Deck row: a
        // faint grip when empty, up to five coloured slices for the windows
        // put away (`+n` past them in the receipt).
        let stash_entries = self.sync_stash_entries();
        let stash = crate::product_stash::handle_from_entries(&stash_entries);
        let handle_rect = crate::product_stash::handle_rect(shape.base);
        let stash_hot = self
            .deck_drag
            .as_ref()
            .is_some_and(|drag| drag.target() == crate::deck::drag::DropTarget::Stash);
        let mut handle_el = div()
            .absolute()
            .left(px(handle_rect.x - origin.0))
            .top(px(handle_rect.y - origin.1))
            .w(px(handle_rect.width))
            .h(px(handle_rect.height))
            .rounded(px(radius_base))
            .border_1()
            .border_color(if stash_hot {
                rgba(COLOR_PRIMARY)
            } else if dark {
                crate::theme::fixed(0x454c54ff)
            } else {
                crate::theme::fixed(crate::theme::edge_warm())
            })
            .bg(if dark {
                crate::theme::fixed(0x252b31ff)
            } else {
                crate::theme::fixed(0xf7f3edff)
            })
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(3.0));
        if stash.count == 0 {
            // the empty handle is the faint card itself
        } else {
            handle_el = handle_el.children(stash.slices.iter().map(|colour| {
                div()
                    .w(px(10.0))
                    .h(px(3.0))
                    .rounded(px(2.0))
                    .bg(rgba((*colour << 8) | 0xff))
            }));
        }
        dock = dock.child(handle_el);
        // ADR-012/V-006: the stash drawer, attached to the handle, holds
        // the put-away windows as titled cards with the Deck's form and face,
        // in a wrapping grid in the order they were put away (ADR-020); a
        // press on a card draws that window back.
        if self.global_stash.is_open()
            && self.deck_turn.is_none()
            && !self.settings.is_open()
            && !self.stack.is_visible()
        {
            let drawer =
                crate::product_stash::drawer_rect(shape.base, shape.grows_up, stash_entries.len());
            let face_h = crate::product_stash::drawer_face_height(form);
            let card_h = crate::product_stash::drawer_card_height(face_h);
            let mut drawer_icons: Vec<Option<std::path::PathBuf>> =
                Vec::with_capacity(stash_entries.len());
            for entry in &stash_entries {
                drawer_icons.push(entry.icon.as_deref().and_then(|name| self.app_icon(name)));
            }
            let dragging = self.stash_drag.as_ref().filter(|drag| drag.moved);
            let card_items: Vec<gpui::AnyElement> = if stash_entries.is_empty() {
                vec![
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(crate::product_stash::DRAWER_WIDTH
                            - 2.0 * crate::product_stash::DRAWER_PAD))
                        .h(px(30.0))
                        .text_size(px(12.5))
                        .text_color(rgba(COLOR_ON_SURFACE_VARIANT))
                        .child(gnos_i18n::t("The stash is empty"))
                        .into_any_element(),
                ]
            } else {
                stash_entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| {
                        let held = crate::deck::held_card(
                            form,
                            deck_prefs.card_face,
                            crate::product_stash::DRAWER_FACE_W,
                            face_h,
                        );
                        let badge = entry.badge();
                        let red = entry.suit == "♦" || entry.suit == "♥";
                        let idx_ink = suit_red(red, held.dark);
                        let glyph_size = held.pip * 0.70;
                        let glyph = match drawer_icons.get(index).and_then(|p| p.as_ref()) {
                            Some(path) => gpui::img(path.clone())
                                .w(px(glyph_size))
                                .h(px(glyph_size))
                                .rounded(px(4.0))
                                .into_any_element(),
                            None => div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                                .text_size(px(12.0))
                                .text_color(if held.tile {
                                    crate::theme::fixed((entry.colour << 8) | 0xff)
                                } else {
                                    crate::theme::fixed(0x111418ff)
                                })
                                .child(badge.clone())
                                .into_any_element(),
                        };
                        let mut pip = div()
                            .w(px(held.pip))
                            .h(px(held.pip))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(glyph);
                        if !held.tile {
                            pip = pip
                                .rounded(px(held.pip * 0.30))
                                .bg(crate::theme::fixed((entry.colour << 8) | 0xff));
                        }
                        let mut face = div()
                            .relative()
                            .flex_none()
                            .w(px(crate::product_stash::DRAWER_FACE_W))
                            .h(px(face_h))
                            .rounded(px(held.radius))
                            .bg(face_bg())
                            .border_1()
                            .border_color(face_border())
                            .shadow(vec![
                                gpui::BoxShadow::new(px(0.0), px(3.0), rgba(0x00000059).into())
                                    .blur_radius(px(10.0)),
                            ])
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(pip);
                        if held.corners {
                            let corner = |top_left: bool| {
                                div()
                                    .absolute()
                                    .when(top_left, |d| d.left(px(3.0)).top(px(3.0)))
                                    .when(!top_left, |d| d.right(px(3.0)).bottom(px(3.0)))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .child(
                                        div()
                                            .font_family(crate::product_fonts::PRODUCT_FONT_BOLD)
                                            .text_size(px(10.0))
                                            .line_height(px(10.0))
                                            .text_color(idx_ink)
                                            .child(badge.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                                            .text_size(px(9.0))
                                            .line_height(px(9.0))
                                            .text_color(idx_ink)
                                            .child(entry.suit),
                                    )
                            };
                            face = face.child(corner(true));
                            if form != CardForm::Tarot {
                                face = face.child(corner(false));
                            }
                        }
                        let title = div()
                            .w(px(80.0))
                            .h(px(crate::product_stash::DRAWER_TITLE_H))
                            .overflow_hidden()
                            .text_center()
                            .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                            .text_size(px(11.0))
                            .line_height(px(14.0))
                            .text_color(rgba(COLOR_ON_SURFACE))
                            .child(entry.label().to_owned());
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_center()
                            .gap(px(crate::product_stash::DRAWER_CARD_GAP))
                            .w(px(crate::product_stash::DRAWER_CARD_W))
                            .h(px(card_h))
                            .p(px(crate::product_stash::DRAWER_CARD_PAD))
                            .rounded(px(crate::product_design::ProductRadius::control()))
                            .when(dragging.is_some_and(|drag| drag.from == index), |card| {
                                card.opacity(0.4)
                            })
                            .when(
                                dragging.is_some_and(|drag| {
                                    drag.target == index && drag.target != drag.from
                                }),
                                |card| card.border_2().border_color(rgba(COLOR_PRIMARY)),
                            )
                            .child(face)
                            .child(title)
                            .into_any_element()
                    })
                    .collect()
            };
            let mut drawer_el = div()
                .absolute()
                .left(px(drawer.x - origin.0))
                .top(px(drawer.y - origin.1))
                .w(px(drawer.width))
                .h(px(drawer.height))
                .rounded(px(crate::panel_rail::radius()))
                .p(px(crate::product_stash::DRAWER_PAD))
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(crate::product_stash::DRAWER_GAP));
            // ADR-016: when the shell field paints this shape, the drawer only
            // carries its cards; otherwise it keeps its own hull.
            if !field_painted {
                drawer_el = drawer_el
                    .border_1()
                    .border_color(rgba(COLOR_OUTLINE_VARIANT))
                    .bg(rgba(COLOR_SURFACE_CONTAINER_HIGHEST));
            }
            dock = dock.child(drawer_el.children(card_items));
        }
        // Agnosix M6: the AppStack's search field is the floating panel's
        // own field (top of the panel); beside a turned Deck it is the
        // panel's top row too. The Deck row keeps its modules and cards.
        let control = match self.stack.frame() {
            Some(frame) if stack_out => frame.control,
            _ => shape.control,
        };
        let field = if stack_out {
            let search: gpui::AnyView = self.appstack_search.clone().into();
            let focused = self.appstack_search.read(cx).focused_in(window);
            let mut shell = div()
                .size_full()
                .rounded(px(crate::deck::stack::FIELD_RADIUS))
                .bg(rgba(0x0d1013ff))
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(10.0))
                .overflow_hidden();
            shell = if focused {
                shell.border_2().border_color(rgba(COLOR_PRIMARY))
            } else {
                shell.border_1().border_color(rgba(0x30373eff))
            };
            Some(
                shell
                    .child(crate::icons::icon(
                        "search",
                        18.0,
                        crate::reference_bar::COLOR_ON_SURFACE_VARIANT,
                    ))
                    .child(div().flex_1().min_w_0().h_full().child(search))
                    .child(
                        div()
                            .flex_none()
                            .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                            .text_size(px(11.0))
                            .line_height(px(14.0))
                            .text_color(rgba(crate::reference_bar::COLOR_ON_SURFACE_VARIANT))
                            .child(gnos_i18n::t("Ctrl Space")),
                    )
                    .into_any_element(),
            )
        } else {
            // DECK-MOD-01: at rest the AppStack is a module card, painted
            // with the other modules above, not the labelled button.
            let _ = affordance;
            None
        };
        dock.when_some(field, |dock, field| {
            dock.child(
                div()
                    .absolute()
                    .left(px(control.x - origin.0))
                    .top(px(control.y - origin.1))
                    .w(px(control.width))
                    .h(px(control.height))
                    .child(field),
            )
        })
    }

    /// DECK-01B: the pointer moved (`Some`) or left the surface (`None`).
    /// Over the Deck's shape it drives the wave; the card under it gets the
    /// label tab. Settings and the open AppStack take the pointer first.
    #[cfg(feature = "component-lab")]
    pub(super) fn deck_pointer(&mut self, pointer: Option<(f32, f32)>, cx: &mut Context<Self>) {
        // BAR-04B: the hidden Deck answers this pointer.
        self.deck_hover_pointer = pointer;
        // DECK-01D: a drag carries its ghost; a press may become one; an
        // open sheet holds the wave while the pointer is above the row.
        if let Some((x, y)) = pointer {
            self.deck_last_pointer = Some((x, y));
            if let Some(drag) = self.stash_drag.as_mut() {
                drag.pointer = (x, y);
                if (x - drag.start.0).hypot(y - drag.start.1) > crate::deck::drag::DRAG_SLOP {
                    drag.moved = true;
                }
                if let Some(shape) = self.deck_shape.as_ref() {
                    let count = self.product_runtime.stashed_applications().len();
                    if count > 0 {
                        let face_h = crate::product_stash::drawer_face_height(
                            crate::surface_prefs::current().deck_look.card_form,
                        );
                        let drawer =
                            crate::product_stash::drawer_rect(shape.base, shape.grows_up, count);
                        drag.target =
                            crate::product_stash::drawer_target_index(drawer, count, face_h, x, y);
                    }
                }
                cx.notify();
                return;
            }
            if self.deck_drag.is_some() {
                self.deck_drag_moved(Some((x, y)), cx);
            } else {
                self.deck_press_moved(x, y, cx);
            }
            if self.deck_sheet_hold(x, y, cx) {
                return;
            }
        }
        let covered = self.settings.is_open() || self.stack.is_visible() || self.bar_panel_open();
        let dragging = self.deck_drag.is_some();
        let over = pointer.filter(|_| !covered).and_then(|(x, y)| {
            let shape = self.deck_shape.as_ref()?;
            shape.bounds.contains(x, y).then(|| {
                // DECK-FORM-01D: a turned Deck's wave runs along its own
                // row, asked unturned (its label stands upright).
                let card = shape
                    .card_at(x, y)
                    .filter(|_| !dragging)
                    .and_then(|i| self.deck_cards.get(i).map(|c| (i, c.name.clone())));
                let (_, (lx, _)) = shape.localised((x, y));
                (lx - self.deck_rest_left, card)
            })
        });
        let (rest_x, card) = match over {
            Some((rest_x, card)) => (Some(rest_x), card),
            None => (None, None),
        };
        let key = card
            .as_ref()
            .and_then(|(i, _)| self.deck_cards.get(*i).map(|c| c.key.clone()));
        let moved = self.deck_wave.pointer(rest_x);
        // ADR-018: while the modules' menu sheet is out, the wave keeps its
        // label on that sheet instead of a card under the pointer.
        let menu_sheet = self.deck_menu_sheet_open();
        // « Nom au survol » off: the wave still follows the pointer, no tab.
        let wave_card = if menu_sheet {
            Some((usize::MAX, gnos_i18n::t("Modules").to_owned()))
        } else if crate::deck::current_look().card_tab {
            card
        } else {
            None
        };
        let hovered = self.deck_wave.hover(wave_card);
        if hovered {
            println!(
                "GNOS_UX_DECK_HOVER card={} pointer={}",
                key.as_deref().unwrap_or("None"),
                pointer.map_or("exit".to_owned(), |(x, y)| format!("{x:.1},{y:.1}"))
            );
            if menu_sheet {
                // The menu sheet is closed by a press outside it, its token
                // again, or Escape; not by the pointer leaving.
            } else if !dragging && self.deck_turn.is_none() {
                // A turned Deck shows its label, not yet its sheet.
                self.deck_sheet_hover(key.as_deref(), cx);
            }
        }
        if moved || hovered {
            if self.effective_reduced_motion() {
                self.tick_deck();
            }
            self.start_motion_driver(cx);
            cx.notify();
        }
    }

    /// DECK-01B: `GNOS_UX_DECK_WAVE` when the shape a settled wave paints
    /// changes (a settle, or a pointer that moves without motion), with the
    /// frames stepped since the previous receipt.
    #[cfg(feature = "component-lab")]
    pub(super) fn report_deck_wave(&mut self) {
        let Some(shape) = &self.deck_shape else {
            return;
        };
        let r = |r: &blobin_ui_core::layout::Rect| {
            format!("[{:.1},{:.1},{:.1},{:.1}]", r.x, r.y, r.width, r.height)
        };
        let input = self.deck_wave.input();
        let cards = self
            .deck_cards
            .iter()
            .zip(shape.cards.iter().zip(&shape.scales))
            .map(|(card, (rect, scale))| {
                format!("{{{} scale={scale:.3} rect={}}}", card.key, r(rect))
            })
            .collect::<Vec<_>>()
            .join(";");
        let hovered = self
            .deck_wave
            .hovered()
            .and_then(|i| self.deck_cards.get(i))
            .map_or("None", |c| c.key.as_str());
        let line = format!(
            "amount={:.3} hovered={hovered} label={:?} grows_up={} base={} bounds={} tab={} cards=[{cards}]",
            input.amount,
            self.deck_wave.label().unwrap_or(""),
            shape.grows_up,
            r(&shape.base),
            r(&shape.bounds),
            shape.tab.as_ref().map_or("None".to_owned(), |t| r(&t.clip)),
        );
        if self.deck_wave_reported.as_deref() == Some(line.as_str()) {
            return;
        }
        let (head, tail) = line.split_once(' ').unwrap_or((line.as_str(), ""));
        println!(
            "GNOS_UX_DECK_WAVE state=settled {head} frames={} {tail}",
            self.deck_wave_frames
        );
        self.deck_wave_frames = 0;
        self.deck_wave_reported = Some(line);
    }

    /// DECK-01A: activate an appcard. A running application focuses its
    /// first window that does not have focus (else its first window); a
    /// pinned application that is not running launches.
    #[cfg(feature = "component-lab")]
    pub(super) fn activate_deck_card(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = &window;
        self.refresh_product_runtime();
        let Some(card) = self.deck_cards.iter().find(|c| c.key == key).cloned() else {
            return;
        };
        if let Some(macro_id) = crate::macros::joker_macro(&card.key) {
            self.run_macro(macro_id, None, window, cx);
            cx.notify();
            return;
        }
        let target = card
            .windows
            .iter()
            .find(|w| !self.product_runtime.application_is_focused(w))
            .or(card.windows.first())
            .cloned();
        if let Some(target) = target {
            #[cfg(feature = "r13-production-client")]
            {
                let record = self
                    .product_controller
                    .focus_application(&mut self.product_runtime, target.clone());
                println!(
                    "GNOS_UX_DECK_ACTIVATE key={key} action=focus pid={} outcome={}",
                    target.process_id,
                    record.terminal.map_or("NONE", |t| t.as_str())
                );
            }
            #[cfg(not(feature = "r13-production-client"))]
            println!(
                "GNOS_UX_DECK_ACTIVATE key={key} action=focus pid={} outcome=NO_CLIENT",
                target.process_id
            );
            cx.notify();
            return;
        }
        let Some((entry, generation)) = card.entry else {
            return;
        };
        let selected = self
            .product_runtime
            .installed_applications()
            .into_iter()
            .find(|c| c.reference.entry() == &entry && c.reference.generation() == &generation);
        let Some(selected) = selected else {
            println!(
                "GNOS_UX_DECK_LAUNCH entry={} outcome=STALE detail=catalog_changed",
                entry.as_str()
            );
            return;
        };
        let record =
            crate::product_launch::launch_application(&mut self.product_runtime, &selected);
        // CURSOR-01B: the pointer says it is starting until its window is
        // there.
        #[cfg(feature = "component-lab")]
        self.note_launch(&record, cx);
        let launched = record.terminal.as_ref().is_some_and(|t| t.is_launched());
        println!(
            "GNOS_UX_DECK_LAUNCH entry={} outcome={} detail={}",
            record.entry.as_str(),
            record.terminal.as_ref().map_or("NONE", |t| t.code()),
            record.detail
        );
        if launched {
            self.stack.record_launch(&entry);
        }
        cx.notify();
    }

    /// DECK-01A: `GNOS_UX_DECK` when the Deck's geometry or appcards change.
    #[cfg(feature = "component-lab")]
    pub(super) fn report_deck(&mut self, deck: GeometryRect) {
        let spacing = crate::deck::DeckSpacing {
            modules: Some(self.deck_pins.modules.order().to_vec()),
            ..Default::default()
        };
        let mut layout = crate::deck::deck_layout_spaced_with_look(
            &self.deck_cards,
            &spacing,
            deck.left(),
            deck.top(),
            &self.deck_look,
        );
        // DECK-FORM-01D: a turned Deck reports where it stands, turned.
        if let Some(turn) = self.deck_turn {
            let m = |r: &mut blobin_ui_core::layout::Rect| *r = turn.rect(*r);
            m(&mut layout.deck);
            m(&mut layout.control);
            layout.cards.iter_mut().for_each(m);
            layout.modules.iter_mut().for_each(|(_, r)| m(r));
            if let Some(menu) = layout.menu.as_mut() {
                m(menu);
            }
        }
        let r = |r: &blobin_ui_core::layout::Rect| {
            format!("[{:.1},{:.1},{:.1},{:.1}]", r.x, r.y, r.width, r.height)
        };
        let cards = self
            .deck_cards
            .iter()
            .zip(&layout.cards)
            .map(|(card, rect)| {
                format!(
                    "{{{} pinned={} windows={} focused={} rect={}}}",
                    card.key,
                    card.pinned,
                    card.windows.len(),
                    card.focused,
                    r(rect)
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        let modules = layout
            .modules
            .iter()
            .map(|(module, rect)| format!("{{{} rect={}}}", module.manifest_id(), r(rect)))
            .collect::<Vec<_>>()
            .join(";");
        let line = format!(
            "GNOS_UX_DECK deck={} control={} separators={} cards=[{cards}] modules=[{modules}] menu={}{}",
            r(&layout.deck),
            r(&layout.control),
            layout.separators.len(),
            layout.menu.as_ref().map_or("None".to_owned(), &r),
            self.deck_turn
                .map_or(String::new(), |t| format!(" turn={}", t.quarter))
        );
        if self.deck_reported.as_deref() != Some(line.as_str()) {
            println!("{line}");
            self.deck_reported = Some(line);
        }
        let entries = self.sync_stash_entries();
        let stash = crate::product_stash::handle_from_entries(&entries);
        let shape = self.deck_shape.clone();
        let base = shape.as_ref().map_or(layout.deck, |s| s.base);
        let grows_up = shape.as_ref().is_some_and(|s| s.grows_up);
        let rect = crate::product_stash::handle_rect(base);
        let stash_line = format!(
            "GNOS_UX_STASH state=observed count={} slices={} rect={}",
            stash.count,
            stash.slices.len(),
            r(&rect)
        );
        if self.stash_reported.as_deref() != Some(stash_line.as_str()) {
            println!("{stash_line}");
            self.stash_reported = Some(stash_line);
        }
        let drawer_line = if self.global_stash.is_open() {
            let face_h = crate::product_stash::drawer_face_height(
                crate::surface_prefs::current().deck_look.card_form,
            );
            let drawer = crate::product_stash::drawer_rect(base, grows_up, entries.len());
            let cards = entries
                .iter()
                .enumerate()
                .map(|(index, entry)| {
                    format!(
                        "{{{index} class={} title={:?} rect={}}}",
                        entry.class,
                        entry.title,
                        r(&crate::product_stash::drawer_card_rect(
                            drawer,
                            index,
                            entries.len(),
                            face_h,
                        ))
                    )
                })
                .collect::<Vec<_>>()
                .join(";");
            let field = self.review_native_rail
                && self.deck_fused()
                && crate::shell_field_paint::enabled()
                && self.deck_turn.is_none()
                && !self.settings.is_open()
                && !self.stack.is_visible();
            format!(
                "GNOS_UX_STASH_DRAWER state=open count={} rect={} cards=[{cards}] extrusion={}",
                entries.len(),
                r(&drawer),
                if field { "field" } else { "own" }
            )
        } else {
            "GNOS_UX_STASH_DRAWER state=closed".to_owned()
        };
        if self.stash_drawer_reported.as_deref() != Some(drawer_line.as_str()) {
            println!("{drawer_line}");
            self.stash_drawer_reported = Some(drawer_line);
        }
    }
}
