//! SURF-01B: the Utilities panel painted, on the maquette's quick-settings
//! envelope.
//!
//! The hull is the popout's (joined to the rail, matiere du shell), and the
//! content slides with the revealed edge: geometry only, no fade. The rows
//! are the maquette's: DND switch, Wi-Fi / Bluetooth / Sound split rows,
//! Power section, Volume and Brightness step rows.

use crate::bar_popout_host::PopoutFrame;
use crate::bar_popout_view::paint_popout_hull;
use crate::notification_view::line;
use crate::reference_bar::{COLOR_ON_SURFACE, COLOR_ON_SURFACE_VARIANT, COLOR_PRIMARY};
use crate::theme::rgba;
use crate::utilities_panel::UtilitiesRow;
use gpui::{Bounds, Div, ParentElement, Rgba, Styled, canvas, div, point, px, size};

const TEXT: f32 = 14.0;
const LINE: f32 = 18.0;
const SWITCH_ON_TRACK: u32 = 0x0d1013ff;
const SWITCH_OFF_TRACK: u32 = 0x30373eff;
const SWITCH_ON_KNOB: u32 = 0xff6a00ff;
const SWITCH_OFF_KNOB: u32 = 0x717a83ff;

fn placed(rect: (f32, f32, f32, f32)) -> Div {
    let (x, y, w, h) = rect;
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}

fn switch_track(on: Option<bool>, pending: bool) -> Div {
    let checked = on == Some(true);
    div()
        .relative()
        .flex_none()
        .w(px(34.0))
        .h(px(20.0))
        .rounded(px(6.0))
        .bg(rgba(if checked {
            SWITCH_ON_TRACK
        } else {
            SWITCH_OFF_TRACK
        }))
        .opacity(if on.is_none() {
            0.45
        } else if pending {
            0.65
        } else {
            1.0
        })
        .child(
            div()
                .absolute()
                .top(px(3.0))
                .left(px(if checked { 17.0 } else { 3.0 }))
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(6.0))
                .bg(rgba(if checked {
                    SWITCH_ON_KNOB
                } else {
                    SWITCH_OFF_KNOB
                })),
        )
}

fn switch_row(
    rect: (f32, f32, f32, f32),
    icon_name: &'static str,
    label: &str,
    on: Option<bool>,
    pending: bool,
) -> Div {
    placed(rect)
        .flex()
        .items_center()
        .justify_between()
        .px(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(crate::icons::icon(icon_name, 18.0, COLOR_ON_SURFACE))
                .child(line(label, COLOR_ON_SURFACE, TEXT, LINE).flex_none()),
        )
        .child(switch_track(on, pending))
}

fn row_element(row: UtilitiesRow) -> Div {
    let rect = row.rect();
    match row {
        UtilitiesRow::Toggle {
            state, label, icon, ..
        } => switch_row(rect, icon, &label, state.on, state.pending),
        UtilitiesRow::Mute {
            on, label, icon, ..
        } => switch_row(rect, icon, &label, on, false),
        UtilitiesRow::Section {
            label,
            icon,
            expanded,
            ..
        } => placed(rect)
            .flex()
            .items_center()
            .justify_between()
            .px(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .min_w_0()
                    .child(crate::icons::icon(icon, 18.0, COLOR_ON_SURFACE))
                    .child(line(&label, COLOR_ON_SURFACE, TEXT, LINE).min_w_0()),
            )
            .child(crate::icons::icon(
                if expanded {
                    "chevron-up"
                } else {
                    "chevron-down"
                },
                14.0,
                COLOR_ON_SURFACE_VARIANT,
            )),
        UtilitiesRow::Step {
            label,
            icon,
            percent,
            ..
        } => {
            let value = percent.map_or("—".to_owned(), |p| format!("{p} %"));
            let enabled = percent.is_some();
            let button = |glyph: &'static str| {
                div()
                    .flex_none()
                    .w(px(32.0))
                    .h(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(if enabled { 1.0 } else { 0.45 })
                    .child(crate::icons::icon(glyph, 18.0, COLOR_ON_SURFACE))
            };
            placed(rect)
                .flex()
                .flex_row()
                .items_center()
                .pl(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(crate::icons::icon(icon, 18.0, COLOR_ON_SURFACE))
                        .child(line(&label, COLOR_ON_SURFACE, TEXT, LINE).ml(px(4.0))),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(button("minus"))
                        .child(
                            div()
                                .w(px(48.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    line(&value, COLOR_ON_SURFACE, TEXT, LINE)
                                        .font_family(crate::product_fonts::PRODUCT_FONT_SEMIBOLD),
                                ),
                        )
                        .child(button("plus")),
                )
        }
        UtilitiesRow::Wifi { label, active, .. } => placed(rect)
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(10.0))
            .child(crate::icons::icon("world", 16.0, COLOR_ON_SURFACE_VARIANT))
            .child(line(
                &label,
                if active {
                    COLOR_PRIMARY
                } else {
                    COLOR_ON_SURFACE
                },
                12.5,
                16.0,
            )),
        UtilitiesRow::Bluetooth {
            label, connected, ..
        } => placed(rect)
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(10.0))
            .child(crate::icons::icon(
                "device-desktop",
                16.0,
                COLOR_ON_SURFACE_VARIANT,
            ))
            .child(line(
                &label,
                if connected {
                    COLOR_PRIMARY
                } else {
                    COLOR_ON_SURFACE
                },
                12.5,
                16.0,
            )),
        UtilitiesRow::Caption { text, .. } => placed(rect)
            .flex()
            .items_center()
            .px(px(10.0))
            .child(line(&text, COLOR_ON_SURFACE_VARIANT, 12.5, 16.0)),
    }
}

/// The panel's full-scene layer: hull, then the sliding content.
pub fn utilities_layer(
    viewport: (f32, f32),
    frame: PopoutFrame,
    rows: Vec<UtilitiesRow>,
    material: Rgba,
) -> Div {
    let scene = Bounds::new(
        point(px(0.0), px(0.0)),
        size(px(viewport.0), px(viewport.1)),
    );
    let hull = canvas(
        |_, _, _| (),
        move |_, _, window, _| paint_popout_hull(scene, &frame, material, window),
    )
    .absolute()
    .left(px(0.0))
    .top(px(0.0))
    .w(px(viewport.0))
    .h(px(viewport.1));
    let (slide_x, slide_y) = match frame.side {
        crate::rail_topology::RailSide::Left => (frame.rect.width() - frame.visible.width(), 0.0),
        crate::rail_topology::RailSide::Top => (0.0, frame.rect.height() - frame.visible.height()),
        crate::rail_topology::RailSide::Right | crate::rail_topology::RailSide::Bottom => {
            (0.0, 0.0)
        }
    };
    let content = div()
        .absolute()
        .left(px(-slide_x))
        .top(px(-slide_y))
        .w(px(frame.rect.width()))
        .h(px(frame.rect.height()))
        .children(crate::icons::drawing(
            crate::icons::draw_on(frame.openness),
            || rows.into_iter().map(row_element).collect::<Vec<_>>(),
        ));
    let clip = div()
        .absolute()
        .left(px(frame.visible.left()))
        .top(px(frame.visible.top()))
        .w(px(frame.visible.width()))
        .h(px(frame.visible.height()))
        .overflow_hidden()
        .child(content);
    div()
        .absolute()
        .left(px(0.0))
        .top(px(0.0))
        .child(hull)
        .child(clip)
}
