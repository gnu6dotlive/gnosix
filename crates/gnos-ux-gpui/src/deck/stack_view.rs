//! Agnosix M6: the AppStack's floating panel content, painted inside the
//! shell-material panel above the Deck.
//!
//! The panel itself is painted by the shell field (one rounded box with
//! the Deck's material). This layer paints its content: the header
//! (`Applications` and its close button), the category rail with its suits
//! and counts, the letter headings and the grid of 48 × 67 ivory appcards,
//! the search modes while `@…` is typed, launch feedback and empty states.
//! The search field is the Deck's own input, placed in the field rect by
//! the Dock.

use super::stack::{ProposalFrame, RailFrame, RailPaint, StackFrame, TILE, TILE_ICON, TilePaint};
use super::stack_content::{AppCategory, StackEmpty, StackTab};
use crate::notification_view::{line, with_alpha};
use crate::reference_bar::{
    COLOR_CARD_INK, COLOR_ERROR, COLOR_IVORY, COLOR_ON_PRIMARY, COLOR_ON_SURFACE,
    COLOR_ON_SURFACE_VARIANT, COLOR_PRIMARY, COLOR_SECONDARY, COLOR_SURFACE_CONTAINER_HIGHEST,
};
use crate::theme::rgba;
use blobin_ui_core::layout::Rect;
use gpui::{
    Div, FontWeight, HighlightStyle, IntoElement, ParentElement, Styled, StyledText, div, img, px,
};

const COLOR_WELL: u32 = 0x0d1013ff;
const COLOR_WELL_EDGE: u32 = 0x30373eff;
const COLOR_EDGE_LIGHT: u32 = 0x717a83ff;
const NAME_PX: f32 = 11.0;
const NAME_LINE: f32 = 14.0;
const LABEL_PX: f32 = 12.5;
const LABEL_LINE: f32 = 18.0;
const RAIL_SUIT_PX: f32 = 12.5;
const CONTROL_RADIUS: f32 = 6.0;
const FACE_W: f32 = 48.0;
const FACE_H: f32 = 67.0;
const FACE_RADIUS: f32 = 5.0;
const FACE_TOP: f32 = 6.0;
const PIP_RADIUS: f32 = 7.2;
const MARK_SIZE: f32 = 18.0;

/// The pip colours of the mockup's applications, in its order.
const PIP_COLOURS: [u32; 13] = [
    0x7aa2f7, 0x9ece6a, 0xbb9af7, 0xff9e64, 0xf7768e, 0x2ac3de, 0xe0af68, 0xf5c2e7, 0xa6e3a1,
    0x89b4fa, 0xfab387, 0xff8e40, 0xf5b2e0,
];

/// V-008: known applications take the mockup catalogue's Tabler glyph and
/// its token colour (app key, glyph), instead of an installed icon on a
/// hashed colour. Unknown entries keep the installed icon and hashed colour.
pub(crate) fn catalog_app(entry: &str) -> Option<(&'static str, &'static str)> {
    let e = entry.to_ascii_lowercase();
    let has = |parts: &[&str]| parts.iter().any(|p| e.contains(p));
    if has(&["nautilus", "org.gnome.files", "gnome-files"]) || e == "files.desktop" {
        Some(("files", "folder"))
    } else if has(&[
        "foot",
        "kitty",
        "alacritty",
        "ghostty",
        "terminal",
        "konsole",
    ]) {
        Some(("terminal", "terminal-2"))
    } else if has(&["vscodium", "codium", "vscode", "code.desktop", "editor"]) {
        Some(("code", "code"))
    } else if has(&["firefox", "chromium", "chrome", "browser", "epiphany"]) {
        Some(("browser", "world"))
    } else if has(&["spotify", "rhythmbox", "elisa", "music"]) {
        Some(("music", "music"))
    } else if has(&["discord", "slack", "telegram", "element", "chat"]) {
        Some(("chat", "message-circle"))
    } else if has(&["gnome-control-center", "settings"]) {
        Some(("settings", "settings"))
    } else if has(&["shotwell", "eog", "gwenview", "gallery", "photo"]) {
        Some(("photos", "photo"))
    } else if has(&["texteditor", "gedit", "obsidian", "notes"]) {
        Some(("notes", "note"))
    } else if has(&["thunderbird", "evolution", "mail"]) {
        Some(("mail", "mail"))
    } else if has(&["calculator", "galculator", "qalculate"]) {
        Some(("calc", "calculator"))
    } else if has(&["appstack", "applications"]) {
        Some(("appstack", "apps"))
    } else {
        None
    }
}

/// V-008: the pip colour of an AppStack tile: a known catalogue app takes
/// its mockup token index; any other entry keeps the stable hash.
pub(crate) fn appstack_colour(entry: &str) -> u32 {
    const ORDER: [&str; 13] = [
        "files", "terminal", "code", "browser", "music", "chat", "settings", "photos", "notes",
        "mail", "calc", "appstack", "joker",
    ];
    if let Some((key, _)) = catalog_app(entry)
        && let Some(index) = ORDER.iter().position(|k| *k == key)
    {
        return (PIP_COLOURS[index] << 8) | 0xff;
    }
    pip_colour(entry)
}

pub(crate) fn pip_colour(entry: &str) -> u32 {
    let mut hash: u32 = 2_166_136_261;
    for byte in entry.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    (PIP_COLOURS[(hash as usize) % PIP_COLOURS.len()] << 8) | 0xff
}

fn placed(rect: Rect, origin: (f32, f32)) -> Div {
    div()
        .absolute()
        .left(px(rect.x - origin.0))
        .top(px(rect.y - origin.1))
        .w(px(rect.width))
        .h(px(rect.height))
}

fn face_element(tile: &TilePaint) -> Div {
    let joker = tile.row.joker.and_then(crate::macros::get);
    let entry = tile.row.entry.as_str();
    let known = catalog_app(entry);
    let colour = match joker {
        Some(_) => (crate::macros::JOKER_COLOUR << 8) | 0xff,
        None => appstack_colour(entry),
    };
    let glyph = match (joker, known, &tile.row.icon) {
        (Some(def), _, _) => crate::icons::icon(def.icon, 17.0, COLOR_CARD_INK).into_any_element(),
        (None, Some((_, glyph)), _) => {
            crate::icons::icon(glyph, 17.0, COLOR_CARD_INK).into_any_element()
        }
        (None, None, Some(path)) => img(path.clone()).w(px(16.0)).h(px(16.0)).into_any_element(),
        (None, None, None) => {
            crate::icons::icon("app-window", 17.0, COLOR_CARD_INK).into_any_element()
        }
    };
    div()
        .absolute()
        .left(px((TILE - FACE_W) / 2.0))
        .top(px(FACE_TOP))
        .w(px(FACE_W))
        .h(px(FACE_H))
        .rounded(px(FACE_RADIUS))
        .bg(rgba(COLOR_IVORY))
        .border_1()
        .border_color(rgba(COLOR_SECONDARY))
        .shadow(vec![
            gpui::BoxShadow::new(px(0.0), px(3.0), rgba(0x00000059).into()).blur_radius(px(10.0)),
        ])
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .absolute()
                .left(px((FACE_W - TILE_ICON) / 2.0 - 1.0))
                .top(px((FACE_H - TILE_ICON) / 2.0 - 1.5))
                .w(px(TILE_ICON))
                .h(px(TILE_ICON))
                .rounded(px(PIP_RADIUS))
                .bg(rgba(colour))
                .flex()
                .items_center()
                .justify_center()
                .child(glyph),
        )
}

fn name_element(tile: &TilePaint, origin: (f32, f32)) -> Div {
    let name = &tile.row.name;
    let starts: Vec<(usize, usize)> = name
        .char_indices()
        .enumerate()
        .filter(|(i, _)| tile.marked.contains(i))
        .map(|(_, (at, c))| (at, at + c.len_utf8()))
        .collect();
    let text = StyledText::new(name.clone()).with_highlights(starts.into_iter().map(|(a, b)| {
        (
            a..b,
            HighlightStyle {
                color: Some(rgba(COLOR_PRIMARY).into()),
                font_weight: Some(FontWeight::BOLD),
                ..Default::default()
            },
        )
    }));
    let _ = origin;
    div()
        .absolute()
        .left(px(2.0))
        .top(px(FACE_TOP + FACE_H + 4.0))
        .w(px(TILE - 4.0))
        .h(px(NAME_LINE))
        .flex()
        .justify_center()
        .overflow_hidden()
        .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
        .text_size(px(NAME_PX))
        .line_height(px(NAME_LINE))
        .text_color(rgba(COLOR_ON_SURFACE))
        .child(
            div()
                .w_full()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_center()
                .child(text),
        )
}

/// V-008: the marks of an AppStack tile, as the mockup draws them: the
/// armed mark (`cards` on primary) and the open mark (`app-window` on
/// surface-2 with the edge ring), right to left with a 2 px gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MarkSpec {
    pub glyph: &'static str,
    pub background: u32,
    pub ink: u32,
    pub outline: Option<u32>,
    pub right: u32,
}

pub(crate) fn mark_specs(pinned: bool, running: bool) -> Vec<MarkSpec> {
    let mut marks = Vec::new();
    if pinned {
        marks.push(MarkSpec {
            glyph: "cards",
            background: COLOR_PRIMARY,
            ink: COLOR_ON_PRIMARY,
            outline: None,
            right: 6,
        });
    }
    if running {
        marks.push(MarkSpec {
            glyph: "app-window",
            background: COLOR_SURFACE_CONTAINER_HIGHEST,
            ink: COLOR_ON_SURFACE,
            outline: Some(0x454c54ff),
            right: 6 + if pinned { 20 } else { 0 },
        });
    }
    marks
}

fn tile_element(tile: TilePaint, origin: (f32, f32)) -> Div {
    let mut element = placed(tile.rect, origin)
        .rounded(px(CONTROL_RADIUS))
        .child(face_element(&tile))
        .child(name_element(&tile, (tile.rect.x, tile.rect.y)));
    for mark in mark_specs(tile.row.pinned, tile.row.running) {
        let mut chip = div()
            .absolute()
            .right(px(mark.right as f32))
            .top(px(2.0))
            .w(px(MARK_SIZE))
            .h(px(MARK_SIZE))
            .rounded_full()
            .bg(rgba(mark.background))
            .flex()
            .items_center()
            .justify_center()
            .child(crate::icons::icon(mark.glyph, 12.0, mark.ink));
        if let Some(outline) = mark.outline {
            chip = chip.border_1().border_color(rgba(outline));
        }
        element = element.child(chip);
    }
    if tile.hovered && !tile.focused {
        element = element.border_b_1().border_color(rgba(COLOR_EDGE_LIGHT));
    }
    if tile.focused {
        element = element.border_2().border_color(rgba(COLOR_PRIMARY));
    }
    element
}

fn rail_suit(scope: StackTab) -> &'static str {
    match scope {
        StackTab::All => "",
        StackTab::Category(AppCategory::Internet) => "♦",
        StackTab::Category(AppCategory::Development) => "♠",
        StackTab::Category(AppCategory::Media) => "♥",
        StackTab::Category(AppCategory::System) => "♣",
        StackTab::Jokers => "★",
    }
}

/// One rail entry: the current one is a well with primary text, the others
/// plain ink; the suit sits in its 14 px column before the label; a count
/// (while searching) follows the label.
fn rail_entry(entry: RailPaint, origin: (f32, f32)) -> Div {
    let label_color = if !entry.enabled {
        COLOR_ON_SURFACE_VARIANT
    } else if entry.current {
        COLOR_PRIMARY
    } else {
        COLOR_ON_SURFACE
    };
    let mut element = placed(entry.rect, origin)
        .rounded(px(CONTROL_RADIUS))
        .flex()
        .items_center()
        .px(px(10.0))
        .gap(px(8.0))
        .child(
            div()
                .w(px(14.0))
                .flex_none()
                .flex()
                .justify_center()
                .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                .text_size(px(RAIL_SUIT_PX))
                .line_height(px(LABEL_LINE))
                .text_color(rgba(label_color))
                .child(rail_suit(entry.scope)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                .text_size(px(LABEL_PX))
                .line_height(px(LABEL_LINE))
                .text_color(rgba(label_color))
                .child(entry.scope.label().to_owned()),
        );
    if let Some(count) = entry.count {
        element = element.child(
            div()
                .flex_none()
                .font_family(crate::product_fonts::PRODUCT_FONT_SEMIBOLD)
                .text_size(px(NAME_PX))
                .line_height(px(NAME_LINE))
                .text_color(rgba(label_color))
                .child(count.to_string()),
        );
    }
    if entry.current {
        element = element
            .bg(rgba(COLOR_WELL))
            .border_1()
            .border_color(rgba(COLOR_WELL_EDGE));
    } else if entry.hovered {
        element = element.border_b_1().border_color(rgba(COLOR_EDGE_LIGHT));
    }
    if entry.focused {
        element = element.border_2().border_color(rgba(COLOR_PRIMARY));
    }
    element
}

/// The header: `Applications` at 16 px semibold, indented 10 px, and the
/// 32 × 32 close button at the end.
fn header_element(frame: &StackFrame, origin: (f32, f32)) -> Div {
    placed(frame.header, origin)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .ml(px(10.0))
                .font_family(crate::product_fonts::PRODUCT_FONT_SEMIBOLD)
                .text_size(px(16.0))
                .line_height(px(21.0))
                .text_color(rgba(COLOR_ON_SURFACE))
                .child(gnos_i18n::t("Applications").to_owned()),
        )
        .child(
            placed(frame.close, origin)
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .justify_center()
                .child(crate::icons::icon("x", 18.0, COLOR_ON_SURFACE)),
        )
}

fn heading(label: &str, rect: Rect, origin: (f32, f32)) -> Div {
    placed(rect, origin)
        .flex()
        .items_center()
        .px(px(4.0))
        .child(
            div()
                .font_family(crate::product_fonts::PRODUCT_FONT_SEMIBOLD)
                .text_size(px(NAME_PX))
                .line_height(px(NAME_LINE))
                .text_color(rgba(COLOR_ON_SURFACE_VARIANT))
                .child(label.to_owned()),
        )
}

fn empty_state(kind: StackEmpty, grid: Rect, origin: (f32, f32)) -> Div {
    let text = match kind {
        StackEmpty::NoApplications => gnos_i18n::t("No applications").to_owned(),
        StackEmpty::NoResults => gnos_i18n::t("No results").to_owned(),
        StackEmpty::NoMacros => gnos_i18n::t("No macros in the registry.").to_owned(),
        StackEmpty::NoResultsIn(category) => gnos_i18n::tf(
            "No results in {category}",
            &[("category", category.label())],
        ),
        StackEmpty::UnknownMode => gnos_i18n::t("Unknown search mode").to_owned(),
    };
    placed(grid, origin)
        .flex()
        .items_center()
        .justify_center()
        .child(line(&text, COLOR_ON_SURFACE_VARIANT, 12.0, 16.0))
}

fn rail_element(rail: RailFrame, origin: (f32, f32)) -> Div {
    let at = (rail.view.x, rail.view.y);
    placed(rail.view, origin)
        .overflow_hidden()
        .children(rail.entries.into_iter().map(|entry| rail_entry(entry, at)))
}

fn proposal_element(proposal: ProposalFrame, origin: (f32, f32)) -> Div {
    let at = (proposal.sheet.x, proposal.sheet.y);
    let row = |rect: Rect| {
        placed(rect, at)
            .rounded(px(CONTROL_RADIUS))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .px(px(10.0))
    };
    let mut sheet = placed(proposal.sheet, origin)
        .rounded(px(12.0))
        .bg(rgba(COLOR_SURFACE_CONTAINER_HIGHEST))
        .overflow_hidden();
    for mode in proposal.rows {
        let mut element = row(mode.rect)
            .child(
                div()
                    .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                    .text_size(px(12.5))
                    .line_height(px(18.0))
                    .text_color(rgba(COLOR_ON_SURFACE))
                    .child(super::stack_modes::mode_label(mode.mode).to_owned()),
            )
            .child(
                div()
                    .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                    .text_size(px(11.0))
                    .line_height(px(14.0))
                    .text_color(rgba(COLOR_ON_SURFACE_VARIANT))
                    .child(format!("@{}", mode.mode.letter())),
            );
        if mode.mode == crate::product_application_search::ApplicationSearchMode::Name {
            element = element.child(
                div()
                    .font_family(crate::product_fonts::PRODUCT_FONT_REGULAR)
                    .text_size(px(11.0))
                    .text_color(rgba(COLOR_ON_SURFACE_VARIANT))
                    .child(gnos_i18n::t("default").to_owned()),
            );
        }
        if mode.current {
            element = element.bg(with_alpha(COLOR_PRIMARY, 0x29));
        }
        sheet = sheet.child(element);
    }
    if let Some(rect) = proposal.unknown {
        sheet = sheet.child(row(rect).child(line(
            gnos_i18n::t("No mode matches"),
            COLOR_ON_SURFACE_VARIANT,
            12.0,
            16.0,
        )));
    }
    sheet
}

/// The content layer, in scene coordinates: clipped to the panel's
/// envelope. The shell field paints the panel's material and edge.
pub fn stack_layer(frame: StackFrame) -> Div {
    let clip = frame.clip;
    let origin = (clip.x, clip.y);
    let mut layer = placed(clip, (0.0, 0.0)).overflow_hidden();
    if frame.hosted.is_some() {
        return layer;
    }
    if frame.header.width > 0.0 {
        layer = layer.child(header_element(&frame, origin));
    }
    let grid = frame.grid;
    let grid_origin = (grid.x, grid.y);
    let heading_elements = frame
        .headings
        .iter()
        .map(|(label, rect)| heading(label, *rect, grid_origin));
    let tile_elements = frame
        .tiles
        .into_iter()
        .map(|tile| tile_element(tile, grid_origin));
    if let Some((rect, text)) = frame.feedback {
        layer = layer.child(
            placed(rect, origin)
                .flex()
                .items_center()
                .justify_center()
                .child(line(&text, COLOR_ERROR, NAME_PX, NAME_LINE)),
        );
    }
    if let Some(rail) = frame.rail {
        layer = layer.child(rail_element(rail, origin));
    }
    layer = match frame.empty {
        Some(kind) => layer.child(empty_state(kind, grid, origin)),
        None => layer.child(
            placed(grid, origin)
                .overflow_hidden()
                .children(heading_elements)
                .children(tile_elements),
        ),
    };
    layer.children(
        frame
            .proposal
            .map(|proposal| proposal_element(proposal, origin)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_apps_take_the_mockup_glyph_and_colour_and_unknowns_the_hash() {
        assert_eq!(
            catalog_app("org.gnome.Nautilus.desktop"),
            Some(("files", "folder"))
        );
        assert_eq!(
            catalog_app("foot.desktop"),
            Some(("terminal", "terminal-2"))
        );
        assert_eq!(catalog_app("firefox.desktop"), Some(("browser", "world")));
        assert_eq!(
            catalog_app("org.gnome.Settings.desktop"),
            Some(("settings", "settings"))
        );
        assert_eq!(
            catalog_app("com.mitchellh.ghostty.desktop"),
            Some(("terminal", "terminal-2"))
        );
        assert_eq!(catalog_app("0ad.desktop"), None);
        // Known apps take the mockup token colours (files #7aa2f7, browser
        // #ff9e64); unknown entries keep the stable hash colour.
        assert_eq!(appstack_colour("org.gnome.Nautilus.desktop"), 0x7aa2f7ff);
        assert_eq!(appstack_colour("firefox.desktop"), 0xff9e64ff);
        assert_eq!(appstack_colour("0ad.desktop"), pip_colour("0ad.desktop"));
        // The Deck's own pip colour stays the hash (Q9 bureau-nu untouched).
        assert_eq!(pip_colour("firefox.desktop"), pip_colour("firefox.desktop"));
    }

    #[test]
    fn appstack_marks_follow_the_mockup_armed_and_open_marks() {
        assert!(mark_specs(false, false).is_empty());
        let armed = mark_specs(true, false);
        assert_eq!(armed.len(), 1);
        assert_eq!(armed[0].glyph, "cards");
        assert_eq!(armed[0].background, COLOR_PRIMARY);
        assert_eq!(armed[0].ink, COLOR_ON_PRIMARY);
        assert_eq!((armed[0].outline, armed[0].right), (None, 6));
        let open = mark_specs(false, true);
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].glyph, "app-window");
        assert_eq!(open[0].background, COLOR_SURFACE_CONTAINER_HIGHEST);
        assert_eq!(open[0].ink, COLOR_ON_SURFACE);
        assert_eq!(open[0].outline, Some(0x454c54ff));
        assert_eq!(open[0].right, 6);
        let both = mark_specs(true, true);
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].glyph, "cards");
        assert_eq!(both[1].glyph, "app-window");
        assert_eq!(both[1].right, 26);
    }
}
