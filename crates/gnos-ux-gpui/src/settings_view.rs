//! UXE-05B: GPUI view of the Settings surface.
//!
//! The panel is the envelope's fused hull: its revealed part joined to the
//! top border (or a top or bottom Bar) with concave joints, painted in shell
//! material and masked at that inner edge so it extrudes out of it. Navigation,
//! title, close control and page lines are painted at the rectangles
//! `SettingsHost` hit-tests. Lines shared with the Bar popouts reuse their
//! row painter.

use crate::bar_status_popout_view::info_row_element;
use crate::bar_status_popouts::{InfoRow, InfoRowKind};
use crate::notification_view::{line, mono_line, with_alpha};
use crate::reference_bar::{
    COLOR_ON_SURFACE, COLOR_ON_SURFACE_VARIANT, COLOR_OUTLINE_VARIANT, COLOR_PRIMARY,
    COLOR_SURFACE_CONTAINER_HIGHEST,
};
use crate::settings_pages::{PageId, SettingsLine};
use crate::settings_panel::{LinePaint, SettingsFrame, Target};
use crate::theme::rgba;
use blobin_ui_core::layout::Rect;
use gnos_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Rgba, Styled, div, px,
};

const COLOR_OUTLINE: u32 = 0x918f9aff;
/// SET-04: the state layer over a hovered control, and over a held one.
const HOVER_ALPHA: u8 = 0x14;
const PRESSED_ALPHA: u8 = 0x29;

fn placed(rect: Rect, origin: (f32, f32)) -> Div {
    div()
        .absolute()
        .left(px(rect.x - origin.0))
        .top(px(rect.y - origin.1))
        .w(px(rect.width))
        .h(px(rect.height))
}

fn line_element(paint: LinePaint, origin: (f32, f32), instrument: bool) -> Div {
    let rect = paint.rect;
    let label_font = if instrument {
        crate::product_fonts::PRODUCT_MONO_REGULAR
    } else {
        crate::product_fonts::PRODUCT_FONT_REGULAR
    };
    let as_row = |kind: InfoRowKind, label: String| {
        info_row_element(InfoRow {
            kind,
            label,
            x: rect.x - origin.0,
            y: rect.y - origin.1,
            width: rect.width,
            height: rect.height,
        })
    };
    match paint.line {
        SettingsLine::Header(text) => as_row(InfoRowKind::Header, text),
        SettingsLine::Caption(text) => as_row(InfoRowKind::Caption, text),
        SettingsLine::State { label, on } => as_row(InfoRowKind::State { on }, label),
        SettingsLine::Info { kind, label } => as_row(kind, label),
        SettingsLine::Value { label, value } => placed(rect, origin)
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(line(&label, COLOR_ON_SURFACE, 13.0, 18.0).flex_1())
            .child(mono_line(&value, COLOR_ON_SURFACE_VARIANT, 13.0, 18.0).flex_none()),
        SettingsLine::Choice { label, value, .. } => {
            let (button, _) = paint.buttons[0];
            placed(rect, origin)
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .h(px(rect.height))
                        .w(px(rect.width - button.width - 12.0))
                        .flex()
                        .items_center()
                        .child(line_family(
                            &label,
                            COLOR_ON_SURFACE,
                            13.0,
                            18.0,
                            label_font,
                        )),
                )
                .child(
                    placed(button, (rect.x, rect.y))
                        .rounded_full()
                        .bg(with_alpha(COLOR_ON_SURFACE, 0x14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(mono_line(&value, COLOR_PRIMARY, 13.0, 18.0)),
                )
        }
        SettingsLine::Shortcut {
            label,
            chord,
            state,
            ..
        } => {
            let (button, _) = paint.buttons[0];
            let text = match state {
                Some(st) => format!("{chord} · {st}"),
                None => chord.clone(),
            };
            placed(rect, origin)
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .h(px(rect.height))
                        .w(px(rect.width - button.width - 12.0))
                        .flex()
                        .items_center()
                        .child(line_family(
                            &label,
                            COLOR_ON_SURFACE,
                            13.0,
                            18.0,
                            label_font,
                        )),
                )
                .child(
                    placed(button, (rect.x, rect.y))
                        .rounded_full()
                        .bg(with_alpha(COLOR_ON_SURFACE, 0x14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(mono_line(&text, COLOR_PRIMARY, 12.0, 18.0)),
                )
        }
        SettingsLine::TextField {
            label,
            value,
            action,
        } => {
            let field_w = if action.is_some() {
                paint
                    .buttons
                    .first()
                    .map_or(rect.width * 0.4, |(b, _)| b.width)
            } else {
                rect.width * 0.4
            };
            let field_x = rect.x + rect.width - field_w;
            placed(rect, origin)
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .h(px(rect.height))
                        .w(px(rect.width - field_w - 12.0))
                        .flex()
                        .items_center()
                        .child(line_family(
                            &label,
                            COLOR_ON_SURFACE,
                            13.0,
                            18.0,
                            label_font,
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(field_x - rect.x))
                        .top(px((rect.height - 28.0) / 2.0))
                        .w(px(field_w))
                        .h(px(28.0))
                        .rounded(px(6.0))
                        .bg(with_alpha(COLOR_ON_SURFACE, 0x0d))
                        .flex()
                        .items_center()
                        .px(px(8.0))
                        .child(mono_line(
                            value.as_str(),
                            COLOR_ON_SURFACE_VARIANT,
                            12.0,
                            18.0,
                        )),
                )
        }
        SettingsLine::BlockStatus { intact, rev, sig } => {
            let title = if !intact && rev == 0 {
                t("No block").to_owned()
            } else if intact {
                format!("{} · {} {rev}", t("Block intact"), t("revision"))
            } else {
                t("Edited by hand").to_owned()
            };
            let sub = if sig.is_empty() {
                String::new()
            } else {
                format!("sha256 {}…", &sig[..sig.len().min(16)])
            };
            let glyph_colour = if intact { 0x8da982ff } else { 0xf26367ff };
            placed(Rect::new(rect.x, rect.y, rect.width, 54.0), origin)
                .rounded(px(6.0))
                .bg(rgba(0x0d1013ff))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(10.0))
                .child(crate::icons::icon("signature", 20.0, glyph_colour))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(text_line(
                            &title,
                            COLOR_ON_SURFACE,
                            14.0,
                            18.0,
                            crate::product_fonts::PRODUCT_FONT_BOLD,
                        ))
                        .child(mono_line(&sub, COLOR_ON_SURFACE_VARIANT, 12.5, 18.0)),
                )
        }
        SettingsLine::Counts { counts } => placed(
            Rect::new(rect.x + 1.0, rect.y - 1.0, rect.width, rect.height),
            origin,
        )
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(6.0))
        .children(counts.iter().map(|(label, n)| {
            let (bg, ink) = match label.as_str() {
                l if l == t("adopted") => (0x202e27ff, 0x8da982ff),
                l if l == t("external") => (0x202a3eff, 0x87a0f4ff),
                l if l == t("conflict") || l == t("missing") => (0x3b2224ff, 0xf26367ff),
                _ => (0x0d1013ff, 0xa1a6adff),
            };
            div().rounded(px(4.0)).bg(rgba(bg)).px(px(7.0)).child(line(
                &format!("{label} {n}"),
                ink,
                11.0,
                14.0,
            ))
        })),
        SettingsLine::DriftCard {
            state,
            line: code,
            detail,
            primary,
            secondary,
            ..
        } => {
            let (chip_bg, chip_ink) = match state.as_str() {
                s if s == t("conflict") || s == t("missing") => (0x3b2224ff, 0xf26367ff),
                s if s == t("external") => (0x202a3eff, 0x87a0f4ff),
                s if s == t("adopted") => (0x202e27ff, 0x8da982ff),
                _ => (0x0d1013ff, 0xa1a6adff),
            };
            let button = |text: &str, alt: bool| {
                div()
                    .rounded(px(6.0))
                    .bg(if alt {
                        rgba(0x0d1013ff)
                    } else {
                        rgba(COLOR_PRIMARY)
                    })
                    .px(px(12.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .child(line(
                        text,
                        if alt { COLOR_ON_SURFACE } else { 0x111418ff },
                        12.5,
                        18.0,
                    ))
            };
            placed(
                Rect::new(rect.x, rect.y, rect.width, (rect.height - 8.0).max(0.0)),
                origin,
            )
            .rounded(px(6.0))
            .border_1()
            .border_color(rgba(0x30373eff))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.0))
            .px(px(9.0))
            .py(px(9.0))
            .child(
                div()
                    .rounded(px(3.0))
                    .bg(rgba(chip_bg))
                    .px(px(5.0))
                    .child(line(&state, chip_ink, 11.0, 14.0)),
            )
            .child(mono_line(&code, COLOR_ON_SURFACE, 11.0, 16.0))
            .child(wrapped_line(
                &detail,
                COLOR_ON_SURFACE_VARIANT,
                12.5,
                16.0,
                (rect.width - 20.0).max(60.0),
            ))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(button(&primary, false))
                    .when_some(secondary.as_ref(), |d, s| d.child(button(s, true))),
            )
        }
        SettingsLine::Receipt { at, text } => placed(rect, origin)
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(mono_line(&at, COLOR_ON_SURFACE, 12.5, 18.0))
            .child(line(&text, COLOR_ON_SURFACE, 12.5, 18.0)),
        SettingsLine::Spacer { .. } => placed(rect, origin),
        SettingsLine::Search { value } => placed(rect, origin)
            .h(px(32.0))
            .w(px(rect.width))
            .rounded(px(6.0))
            .bg(rgba(0x0d1013ff))
            .border_1()
            .border_color(rgba(0x30373eff))
            .flex()
            .items_center()
            .px(px(8.0))
            .child(line(&value, COLOR_ON_SURFACE_VARIANT, 12.5, 18.0)),
        SettingsLine::Button { label, alt, .. } => {
            let top = if alt { -13.0 } else { 1.0 };
            let bg = if alt {
                rgba(0x0d1013ff)
            } else {
                rgba(COLOR_PRIMARY)
            };
            let ink = if alt { COLOR_ON_SURFACE } else { 0x111418ff };
            placed(rect, origin).child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(top))
                    .h(px(30.0))
                    .rounded(px(6.0))
                    .bg(bg)
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .child(line(&label, ink, 12.5, 18.0)),
            )
        }
        SettingsLine::Toggle { label, on, .. } => {
            let (button, _) = paint.buttons[0];
            let track = if on { 0x0d1013ff } else { 0x30373eff };
            let thumb = if on { COLOR_PRIMARY } else { 0x717a83ff };
            placed(rect, origin)
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .h(px(rect.height))
                        .w(px(rect.width - button.width - 12.0))
                        .flex()
                        .items_center()
                        .child(line_family(
                            &label,
                            COLOR_ON_SURFACE,
                            13.0,
                            18.0,
                            label_font,
                        )),
                )
                .child(
                    placed(button, (rect.x, rect.y)).child(
                        div()
                            .absolute()
                            .left(px((button.width - 34.0) / 2.0))
                            .top(px((button.height - 20.0) / 2.0))
                            .w(px(34.0))
                            .h(px(20.0))
                            .rounded(px(6.0))
                            .bg(rgba(track))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(if on { 17.0 } else { 3.0 }))
                                    .top(px(3.0))
                                    .w(px(14.0))
                                    .h(px(14.0))
                                    .rounded_full()
                                    .bg(rgba(thumb)),
                            ),
                    ),
                )
        }
        SettingsLine::Stepper { label, value, .. } => {
            let (down, _) = paint.buttons[0];
            let (up, _) = paint.buttons[1];
            let step = |r: Rect, glyph: &str| {
                placed(r, (rect.x, rect.y))
                    .rounded_full()
                    .bg(with_alpha(COLOR_ON_SURFACE, 0x14))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(line(glyph, COLOR_PRIMARY, 15.0, 18.0))
            };
            placed(rect, origin)
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .h(px(rect.height))
                        .w(px(down.x - rect.x - 12.0))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(line(&label, COLOR_ON_SURFACE, 13.0, 18.0).flex_1())
                        .child(mono_line(&value, COLOR_PRIMARY, 13.0, 18.0).flex_none()),
                )
                .child(step(down, "−"))
                .child(step(up, "+"))
        }
        SettingsLine::Module {
            icon,
            label,
            detail,
            place,
            ..
        } => {
            // MODS-01B: icon, name over what it is; place and arrows, or the
            // place alone when the profile cannot be written.
            let text_right = paint
                .buttons
                .first()
                .map_or(rect.width, |(b, _)| b.x - rect.x - 12.0);
            let mut row = placed(rect, origin).child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .h(px(rect.height))
                    .w(px(text_right))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(crate::icons::icon(icon, 20.0, COLOR_ON_SURFACE_VARIANT))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(line(&label, COLOR_ON_SURFACE, 13.0, 18.0))
                            .child(line(&detail, COLOR_ON_SURFACE_VARIANT, 11.0, 15.0)),
                    )
                    // The place alone (no writable profile), or a fixed place
                    // beside its arrows: text, not a button.
                    .when(paint.buttons.len() < 3, |d| {
                        d.child(line(&place, COLOR_ON_SURFACE_VARIANT, 13.0, 18.0).flex_none())
                    }),
            );
            let button = |r: Rect| {
                placed(r, (rect.x, rect.y))
                    .rounded_full()
                    .bg(with_alpha(COLOR_ON_SURFACE, 0x14))
                    .flex()
                    .items_center()
                    .justify_center()
            };
            let arrows = match paint.buttons[..] {
                [(place_rect, _), (earlier, _), (later, _)] => {
                    row = row.child(button(place_rect).child(line(
                        &place,
                        COLOR_PRIMARY,
                        13.0,
                        18.0,
                    )));
                    Some((earlier, later))
                }
                [(earlier, _), (later, _)] => Some((earlier, later)),
                _ => None,
            };
            if let Some((earlier, later)) = arrows {
                row = row
                    .child(button(earlier).child(crate::icons::icon(
                        "chevron-up",
                        16.0,
                        COLOR_PRIMARY,
                    )))
                    .child(button(later).child(crate::icons::icon(
                        "chevron-down",
                        16.0,
                        COLOR_PRIMARY,
                    )));
            }
            row
        }
        SettingsLine::Group(text) => placed(rect, origin).flex().items_center().child(text_line(
            &text,
            COLOR_ON_SURFACE_VARIANT,
            12.5,
            if instrument { 17.0 } else { 16.0 },
            if instrument {
                crate::product_fonts::PRODUCT_MONO_SEMIBOLD
            } else {
                crate::product_fonts::PRODUCT_FONT_SEMIBOLD
            },
        )),
        SettingsLine::Note(text) => placed(rect, origin).child(wrapped_line(
            &text,
            COLOR_ON_SURFACE_VARIANT,
            12.5,
            16.0,
            rect.width,
        )),
        SettingsLine::Segment { .. }
        | SettingsLine::Slider { .. }
        | SettingsLine::ModuleRow { .. } => placed(rect, origin),
        SettingsLine::UnderConstruction { reason } => placed(rect, origin)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .child(line(
                t("Page under construction"),
                COLOR_OUTLINE_VARIANT,
                20.0,
                26.0,
            ))
            .child(line(&reason, COLOR_OUTLINE, 13.0, 18.0)),
    }
}

fn text_line(text: &str, colour: u32, size: f32, line: f32, family: &'static str) -> Div {
    div()
        .font_family(family)
        .text_size(px(size))
        .line_height(px(line))
        .text_color(rgba(colour))
        .whitespace_nowrap()
        .child(text.to_owned())
}

fn line_family(text: &str, colour: u32, size: f32, line: f32, family: &'static str) -> Div {
    text_line(text, colour, size, line, family)
}

fn wrapped_line(text: &str, colour: u32, size: f32, line: f32, width: f32) -> Div {
    div()
        .w(px(width))
        .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
        .text_size(px(size))
        .line_height(px(line))
        .text_color(rgba(colour))
        .child(text.to_owned())
}

fn segment_control(
    rect: Rect,
    options: &[crate::settings_pages::SegmentOption],
    instrument: bool,
) -> Vec<Div> {
    let mut row = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .h(px(38.0))
        .flex()
        .flex_row()
        .items_center()
        .rounded(px(6.0))
        .bg(rgba(0x0d1013ff))
        .p(px(3.0))
        .shadow(vec![
            gpui::BoxShadow::new(px(0.0), px(2.0), rgba(0x111418ff).into())
                .blur_radius(px(3.0))
                .inset(),
            gpui::BoxShadow::new(px(0.0), px(0.0), rgba(0x30373eff).into())
                .spread_radius(px(1.0))
                .inset(),
        ]);
    for option in options {
        let colour = if option.active {
            COLOR_PRIMARY
        } else {
            COLOR_ON_SURFACE
        };
        let mut text = div()
            .font_family(if instrument {
                crate::product_fonts::PRODUCT_MONO_MEDIUM
            } else {
                crate::product_fonts::PRODUCT_FONT_MEDIUM
            })
            .text_size(px(12.5))
            .line_height(px(16.0))
            .text_color(rgba(colour))
            .child(option.label.clone());
        if option.active {
            text = text
                .border_b(px(2.0))
                .border_color(rgba(COLOR_PRIMARY))
                .pb(px(5.0));
        }
        row = row.child(
            div()
                .h(px(32.0))
                .px(px(12.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .child(text),
        );
    }
    vec![row]
}

fn slider_control(
    box_x: f32,
    box_y: f32,
    value: &str,
    fraction: f32,
    instrument: bool,
    disabled: bool,
) -> Vec<Div> {
    let mut out = Vec::new();
    let mut track = div()
        .absolute()
        .left(px(box_x))
        .top(px(box_y + 12.0))
        .w(px(160.0))
        .h(px(8.0))
        .rounded(px(4.0))
        .bg(rgba(0x0d1013ff))
        .overflow_hidden()
        .shadow(vec![
            gpui::BoxShadow::new(px(0.0), px(2.0), rgba(0x111418ff).into())
                .blur_radius(px(3.0))
                .inset(),
            gpui::BoxShadow::new(px(0.0), px(0.0), rgba(0x30373eff).into())
                .spread_radius(px(1.0))
                .inset(),
        ]);
    for tick in 0..16 {
        track = track.child(
            div()
                .absolute()
                .left(px(tick as f32 * 10.0))
                .top(px(0.0))
                .w(px(1.0))
                .h(px(8.0))
                .bg(rgba(if instrument {
                    0x717a83ff
                } else {
                    COLOR_OUTLINE_VARIANT
                })),
        );
    }
    if disabled {
        track = track.opacity(0.48);
    }
    out.push(track);
    let thumb_x = box_x + fraction.clamp(0.0, 1.0) * (160.0 - 12.0);
    let thumb = div()
        .absolute()
        .left(px(thumb_x))
        .top(px(box_y + 8.0))
        .w(px(12.0))
        .h(px(16.0))
        .rounded(px(4.0))
        .bg(rgba(COLOR_PRIMARY));
    out.push(if disabled { thumb.opacity(0.48) } else { thumb });
    out.push(
        div()
            .absolute()
            .left(px(box_x + 168.0))
            .top(px(box_y + 8.0))
            .w(px(64.0))
            .h(px(16.0))
            .flex()
            .justify_end()
            .items_center()
            .child(text_line(
                value,
                COLOR_ON_SURFACE,
                if instrument { 12.5 } else { 14.0 },
                16.0,
                if instrument {
                    crate::product_fonts::PRODUCT_MONO_SEMIBOLD
                } else {
                    crate::product_fonts::PRODUCT_FONT_SEMIBOLD
                },
            )),
    );
    out
}

/// Full-scene layer: the Agnosix Settings panel — transparent two-column
/// navigation beside a rounded page card, over the desk (never a modal veil).
/// Agnosix M6: the shell-material slab under the Settings panel and the
/// Deck: the hole's width from the rail to 10 px inside the right edge, from
/// 14 px above the panel to 10 px above the output's bottom. It stands
/// behind the Deck's cards (and below the panel's own layer).
pub fn settings_slab(viewport: (f32, f32), frame: &SettingsFrame, material: Rgba) -> Div {
    let top = (frame.panel.y - 14.0).max(0.0);
    div()
        .absolute()
        .left(px(60.0))
        .top(px(top))
        .w(px((viewport.0 - 70.0).max(0.0)))
        .h(px((viewport.1 - 10.0 - top).max(0.0)))
        .bg(material)
}

pub fn settings_layer(
    viewport: (f32, f32),
    frame: SettingsFrame,
    _material: Rgba,
) -> gpui::Stateful<Div> {
    let surface = frame.page_surface;
    let title = frame.title;
    let clip = div()
        .absolute()
        .left(px(surface.x))
        .top(px(surface.y))
        .w(px(surface.width))
        .h(px(surface.height))
        .rounded(px(10.0))
        .bg(rgba(COLOR_SURFACE_CONTAINER_HIGHEST))
        .overflow_hidden();
    let deck_page = matches!(
        frame.page,
        PageId::Deck | PageId::Motion | PageId::Bar | PageId::Advanced
    );
    let instrument = matches!(frame.page, PageId::Motion | PageId::Controls);
    let label_font = if instrument {
        crate::product_fonts::PRODUCT_MONO_REGULAR
    } else {
        crate::product_fonts::PRODUCT_FONT_REGULAR
    };
    let mut page_children: Vec<AnyElement> = Vec::new();
    page_children.push(
        placed(
            Rect::new(
                title.x - surface.x,
                title.y - surface.y,
                title.width,
                title.height,
            ),
            (0.0, 0.0),
        )
        .flex()
        .items_center()
        .child(text_line(
            frame.page.title(),
            COLOR_ON_SURFACE,
            16.0,
            21.0,
            crate::product_fonts::PRODUCT_FONT_SEMIBOLD,
        ))
        .into_any_element(),
    );
    for paint in frame.lines {
        let rect = paint.rect;
        match &paint.line {
            SettingsLine::ModuleRow {
                label,
                hint,
                place,
                zone,
                zone_disabled,
                up,
                down,
            } => {
                let row_x = rect.x - surface.x;
                let row_y = rect.y - surface.y;
                page_children.push(
                    placed(Rect::new(row_x, row_y + 4.0, 360.0, 18.0), (0.0, 0.0))
                        .flex()
                        .items_center()
                        .child(text_line(
                            label,
                            COLOR_ON_SURFACE,
                            14.0,
                            18.0,
                            crate::product_fonts::PRODUCT_FONT_REGULAR,
                        ))
                        .into_any_element(),
                );
                if let Some(hint) = hint {
                    page_children.push(
                        placed(Rect::new(row_x, row_y + 24.0, 360.0, 16.0), (0.0, 0.0))
                            .child(wrapped_line(
                                hint,
                                COLOR_ON_SURFACE_VARIANT,
                                12.5,
                                16.0,
                                360.0,
                            ))
                            .into_any_element(),
                    );
                }
                let mod_y = row_y + if hint.is_some() { 46.0 } else { 28.0 };
                let segment = |options: &[crate::settings_pages::ModuleOption],
                               group_disabled: bool| {
                    let mut seg = div()
                        .h(px(38.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .rounded(px(6.0))
                        .bg(rgba(0x0d1013ff))
                        .p(px(3.0))
                        .shadow(vec![
                            gpui::BoxShadow::new(px(0.0), px(2.0), rgba(0x111418ff).into())
                                .blur_radius(px(3.0))
                                .inset(),
                            gpui::BoxShadow::new(px(0.0), px(0.0), rgba(0x30373eff).into())
                                .spread_radius(px(1.0))
                                .inset(),
                        ]);
                    if group_disabled {
                        seg = seg.opacity(0.48);
                    }
                    for option in options {
                        let colour = if option.active {
                            COLOR_PRIMARY
                        } else {
                            COLOR_ON_SURFACE
                        };
                        let mut text = div()
                            .font_family(crate::product_fonts::PRODUCT_FONT_MEDIUM)
                            .text_size(px(12.5))
                            .line_height(px(16.0))
                            .text_color(rgba(colour))
                            .child(option.label.clone());
                        if option.active {
                            text = text
                                .border_b(px(2.0))
                                .border_color(rgba(COLOR_PRIMARY))
                                .pb(px(5.0));
                        }
                        let mut cell = div()
                            .h(px(32.0))
                            .px(px(12.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.0))
                            .child(text);
                        if option.disabled && !group_disabled {
                            cell = cell.opacity(0.48);
                        }
                        seg = seg.child(cell);
                    }
                    seg
                };
                let arrow = |action: &Option<crate::settings_pages::SettingsAction>,
                             glyph: &str| {
                    let mut arrow = div()
                        .size(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::icons::icon(glyph, 18.0, COLOR_ON_SURFACE));
                    if action.is_none() {
                        arrow = arrow.opacity(0.48);
                    }
                    arrow
                };
                let row = div()
                    .absolute()
                    .left(px(row_x))
                    .top(px(mod_y))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(segment(place, false))
                    .child(segment(zone, *zone_disabled))
                    .child(arrow(up, "chevron-up"))
                    .child(arrow(down, "chevron-down"));
                page_children.push(row.into_any_element());
            }
            SettingsLine::Group(_) | SettingsLine::Note(_) => {
                page_children.push(
                    line_element(paint, (surface.x, surface.y), instrument).into_any_element(),
                );
            }
            SettingsLine::Segment {
                label,
                hint,
                options,
            } => {
                if deck_page {
                    let row =
                        crate::settings_panel::deck_row_for(&paint.line, rect.width, instrument);
                    page_children.push(
                        placed(
                            Rect::new(
                                rect.x - surface.x + row.label_x,
                                rect.y - surface.y + row.label_y,
                                260.0,
                                18.0,
                            ),
                            (0.0, 0.0),
                        )
                        .flex()
                        .items_center()
                        .child(text_line(label, COLOR_ON_SURFACE, 14.0, 18.0, label_font))
                        .into_any_element(),
                    );
                    if let (Some(hint), Some((hx, hy, hw, hh))) = (hint, row.hint) {
                        page_children.push(
                            placed(
                                Rect::new(rect.x - surface.x + hx, rect.y - surface.y + hy, hw, hh),
                                (0.0, 0.0),
                            )
                            .child(wrapped_line(hint, COLOR_ON_SURFACE_VARIANT, 12.5, 16.0, hw))
                            .into_any_element(),
                        );
                    }
                    for ctrl in segment_control(
                        Rect::new(
                            rect.x - surface.x + row.control_x,
                            rect.y - surface.y + row.control_y,
                            0.0,
                            38.0,
                        ),
                        options,
                        instrument,
                    ) {
                        page_children.push(ctrl.into_any_element());
                    }
                } else {
                    let sl_h = if hint.is_some() {
                        18.0 + 2.0
                            + crate::settings_panel::hint_height(hint.as_deref().unwrap_or(""))
                    } else {
                        18.0
                    };
                    page_children.push(
                        placed(
                            Rect::new(rect.x - surface.x, rect.y - surface.y, 360.0, 18.0),
                            (0.0, 0.0),
                        )
                        .flex()
                        .items_center()
                        .child(text_line(label, COLOR_ON_SURFACE, 14.0, 18.0, label_font))
                        .into_any_element(),
                    );
                    if let Some(hint) = hint {
                        page_children.push(
                            placed(
                                Rect::new(
                                    rect.x - surface.x,
                                    rect.y - surface.y + 20.0,
                                    260.0,
                                    crate::settings_panel::hint_height(hint),
                                ),
                                (0.0, 0.0),
                            )
                            .child(wrapped_line(
                                hint,
                                COLOR_ON_SURFACE_VARIANT,
                                12.5,
                                16.0,
                                260.0,
                            ))
                            .into_any_element(),
                        );
                    }
                    for ctrl in segment_control(
                        Rect::new(
                            rect.x - surface.x,
                            rect.y - surface.y + sl_h + 6.0,
                            0.0,
                            38.0,
                        ),
                        options,
                        instrument,
                    ) {
                        page_children.push(ctrl.into_any_element());
                    }
                }
            }
            SettingsLine::Slider {
                label,
                hint,
                value,
                fraction,
                compact,
                disabled,
                ..
            } => {
                let compact = *compact;
                let row = deck_page.then(|| {
                    crate::settings_panel::deck_row_for(&paint.line, rect.width, instrument)
                });
                let (label_x, label_y, label_w, ctrl_x, ctrl_y) = if let Some(row) = row {
                    (
                        rect.x - surface.x + row.label_x,
                        rect.y - surface.y + row.label_y,
                        200.0,
                        rect.x - surface.x + row.control_x,
                        rect.y - surface.y + row.control_y,
                    )
                } else if compact {
                    (
                        rect.x - surface.x,
                        rect.y - surface.y + 11.0,
                        200.0,
                        rect.x - surface.x + (rect.width - 232.0).max(0.0),
                        rect.y - surface.y + 4.0,
                    )
                } else {
                    let sl_h = if hint.is_some() {
                        18.0 + 2.0
                            + crate::settings_panel::hint_height(hint.as_deref().unwrap_or(""))
                    } else {
                        18.0
                    };
                    (
                        rect.x - surface.x,
                        rect.y - surface.y,
                        200.0,
                        rect.x - surface.x,
                        rect.y - surface.y + sl_h + 6.0,
                    )
                };
                page_children.push(
                    placed(Rect::new(label_x, label_y, label_w, 18.0), (0.0, 0.0))
                        .flex()
                        .items_center()
                        .child(text_line(label, COLOR_ON_SURFACE, 14.0, 18.0, label_font))
                        .into_any_element(),
                );
                if let Some(hint) = hint {
                    let (hx, hy, hw, hh) = row
                        .and_then(|r| r.hint)
                        .map(|(x, y, w, h)| (rect.x - surface.x + x, rect.y - surface.y + y, w, h))
                        .unwrap_or((
                            rect.x - surface.x,
                            rect.y - surface.y + 20.0,
                            260.0,
                            crate::settings_panel::hint_height(hint),
                        ));
                    page_children.push(
                        placed(Rect::new(hx, hy, hw, hh), (0.0, 0.0))
                            .child(wrapped_line(hint, COLOR_ON_SURFACE_VARIANT, 12.5, 16.0, hw))
                            .into_any_element(),
                    );
                }
                for ctrl in slider_control(ctrl_x, ctrl_y, value, *fraction, instrument, *disabled)
                {
                    page_children.push(ctrl.into_any_element());
                }
            }
            SettingsLine::Toggle {
                label, hint, on, ..
            } => {
                let row = crate::settings_panel::deck_row(&paint.line, rect.width);
                page_children.push(
                    placed(
                        Rect::new(
                            rect.x - surface.x + row.label_x,
                            rect.y - surface.y + row.label_y,
                            260.0,
                            18.0,
                        ),
                        (0.0, 0.0),
                    )
                    .flex()
                    .items_center()
                    .child(text_line(
                        label,
                        COLOR_ON_SURFACE,
                        14.0,
                        18.0,
                        crate::product_fonts::PRODUCT_FONT_REGULAR,
                    ))
                    .into_any_element(),
                );
                if let (Some(hint), Some((hx, hy, hw, hh))) = (hint, row.hint) {
                    page_children.push(
                        placed(
                            Rect::new(rect.x - surface.x + hx, rect.y - surface.y + hy, hw, hh),
                            (0.0, 0.0),
                        )
                        .child(wrapped_line(hint, COLOR_ON_SURFACE_VARIANT, 12.5, 16.0, hw))
                        .into_any_element(),
                    );
                }
                let track = if *on { 0x0d1013ff } else { 0x30373eff };
                let thumb = if *on { COLOR_PRIMARY } else { 0x717a83ff };
                page_children.push(
                    placed(
                        Rect::new(
                            rect.x - surface.x + row.control_x,
                            rect.y - surface.y + row.control_y,
                            48.0,
                            32.0,
                        ),
                        (0.0, 0.0),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(7.0))
                            .top(px(6.0))
                            .w(px(34.0))
                            .h(px(20.0))
                            .rounded(px(6.0))
                            .bg(rgba(track))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(if *on { 17.0 } else { 3.0 }))
                                    .top(px(3.0))
                                    .w(px(14.0))
                                    .h(px(14.0))
                                    .rounded_full()
                                    .bg(rgba(thumb)),
                            ),
                    )
                    .into_any_element(),
                );
            }
            _ => {
                page_children.push(
                    line_element(paint, (surface.x, surface.y), instrument).into_any_element(),
                );
            }
        }
    }
    let clip = clip.children(page_children);
    let heading = placed(frame.heading, (0.0, 0.0))
        .flex()
        .items_center()
        .child(text_line(
            "Settings",
            COLOR_ON_SURFACE,
            16.0,
            21.0,
            crate::product_fonts::PRODUCT_FONT_SEMIBOLD,
        ));
    let close = placed(frame.close, (0.0, 0.0))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .justify_center()
        .child(crate::icons::icon("x", 18.0, COLOR_ON_SURFACE));
    let nav_join = frame.nav_join;
    let nav = frame.nav.into_iter().map(|item| {
        if let Some(category) = item.category {
            return placed(item.rect, (0.0, 0.0))
                .flex()
                .items_center()
                .child(text_line(
                    category.label(),
                    COLOR_ON_SURFACE_VARIANT,
                    12.5,
                    16.0,
                    crate::product_fonts::PRODUCT_FONT_SEMIBOLD,
                ));
        }
        let page = item.page.expect("a nav item is a category or a page");
        placed(item.rect, (0.0, 0.0))
            .rounded(px(6.0))
            .when(item.current, |d| {
                d.bg(rgba(COLOR_SURFACE_CONTAINER_HIGHEST))
            })
            .flex()
            .items_center()
            .pl(px(10.0))
            .gap(px(10.0))
            .child(crate::icons::icon(page.icon(), 18.0, COLOR_ON_SURFACE))
            .child(text_line(
                page.title(),
                COLOR_ON_SURFACE,
                14.0,
                18.0,
                crate::product_fonts::PRODUCT_FONT_REGULAR,
            ))
    });
    let focus_ring = frame.focused.map(|(rect, _)| {
        placed(
            Rect::new(
                rect.x - 3.0,
                rect.y - 3.0,
                rect.width + 6.0,
                rect.height + 6.0,
            ),
            (0.0, 0.0),
        )
        .rounded(px(6.0))
        .border_2()
        .border_color(rgba(COLOR_PRIMARY))
    });
    // Mockup `.nv.joins` + panel `::before`: the current nav row opens into
    // the page card across the gap, with its right corners squared.
    let join_bridge = nav_join.map(|join| {
        let r = join.rect;
        let fill = rgba(COLOR_SURFACE_CONTAINER_HIGHEST);
        div()
            .absolute()
            .left(px(r.x))
            .top(px(r.y))
            .w(px(r.width))
            .h(px(r.height))
            .bg(fill)
            .child(
                div()
                    .absolute()
                    .left(px(-join.radius))
                    .top(px(0.0))
                    .w(px(join.radius))
                    .h(px(join.radius))
                    .bg(fill),
            )
            .child(
                div()
                    .absolute()
                    .left(px(-join.radius))
                    .top(px(r.height - join.radius))
                    .w(px(join.radius))
                    .h(px(join.radius))
                    .bg(fill),
            )
    });
    let state = match frame.hovered {
        Some(Target::Button(r, _)) => Some(placed(r, (0.0, 0.0)).rounded(px(6.0)).bg(with_alpha(
            COLOR_ON_SURFACE,
            if frame.pressed {
                PRESSED_ALPHA
            } else {
                HOVER_ALPHA
            },
        ))),
        Some(Target::Close(r)) => Some(placed(r, (0.0, 0.0)).rounded(px(6.0)).bg(with_alpha(
            COLOR_ON_SURFACE,
            if frame.pressed {
                PRESSED_ALPHA
            } else {
                HOVER_ALPHA
            },
        ))),
        Some(Target::Nav(r)) => Some(placed(r, (0.0, 0.0)).rounded(px(6.0)).bg(with_alpha(
            COLOR_ON_SURFACE,
            if frame.pressed {
                PRESSED_ALPHA
            } else {
                HOVER_ALPHA
            },
        ))),
        None => None,
    };
    div()
        .id("settings-surface")
        .absolute()
        .left(px(0.0))
        .top(px(0.0))
        .w(px(viewport.0))
        .h(px(viewport.1))
        .child(clip)
        .child(heading)
        .child(close)
        .children(nav)
        .children(join_bridge)
        .children(state)
        .children(focus_ring)
}
