//! The AppStack in the Deck, without a scene.

use super::*;
use std::time::Duration;

const VIEWPORT: (f32, f32) = (1280.0, 800.0);

fn generation() -> CatalogGeneration {
    gnosix_application_catalog::ApplicationCatalog::empty()
        .generation()
        .clone()
}

fn different_generation() -> CatalogGeneration {
    let root = std::env::temp_dir().join(format!("gnosix-stack-generation-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&root);
    let _ = std::fs::write(
        root.join("probe.desktop"),
        "[Desktop Entry]\nType=Application\nName=Probe\nExec=/usr/bin/true\n",
    );
    let catalog = gnosix_application_catalog::ApplicationCatalog::discover(
        &gnosix_application_catalog::ApplicationCatalogRoots::from_application_dirs(vec![
            root.clone(),
        ]),
        &gnosix_application_catalog::LocalePreferences::neutral(),
        gnosix_application_catalog::DesktopEnvironment::default(),
    );
    let _ = std::fs::remove_dir_all(&root);
    catalog.generation().clone()
}

fn row(id: &str, name: &str) -> AppRow {
    AppRow {
        entry: DesktopEntryId::parse(format!("{id}.desktop")).expect("valid id"),
        generation: generation(),
        name: name.to_owned(),
        detail: name.to_owned(),
        icon: None,
        favourite: false,
        categories: Vec::new(),
        running: false,
        pinned: false,
        joker: None,
    }
}

fn rows(n: usize) -> Vec<AppRow> {
    (0..n)
        .map(|i| row(&format!("app{i:02}"), &format!("App {i:02}")))
        .collect()
}

/// A 300 px Deck standing 16 px above the bottom border, right of a left
/// rail; or hanging 16 px under the top border.
fn geometry(grows_up: bool) -> StackGeometry {
    let y = if grows_up {
        800.0 - 16.0 - HEIGHT
    } else {
        16.0
    };
    let rest = Rect::new(490.0, y, 300.0, HEIGHT);
    StackGeometry {
        viewport: VIEWPORT,
        border: 10.0,
        rest,
        rest_control: Rect::new(rest.x + rest.width - 10.0 - 96.0, y + 10.0, 96.0, 48.0),
        grows_up,
        span: (76.0, 1254.0),
        limit: if grows_up { 26.0 } else { 774.0 },
        beside: None,
    }
}

/// DECK-FORM-01D: a Deck turned upright against the left edge (`right`:
/// the panel opens to its right) or the right one, as it is painted.
fn beside(right: bool) -> StackGeometry {
    let x = if right { 10.0 } else { 1270.0 - HEIGHT };
    let rest = Rect::new(x, 250.0, HEIGHT, 300.0);
    StackGeometry {
        viewport: VIEWPORT,
        border: 10.0,
        rest,
        rest_control: Rect::new(x + 10.0, 450.0, 48.0, 48.0),
        grows_up: right,
        span: if right {
            (x + HEIGHT, 1254.0)
        } else {
            (26.0, x)
        },
        limit: 26.0,
        beside: Some(right),
    }
}

#[test]
fn beside_a_turned_deck_the_panel_opens_sideways_with_its_search_on_top() {
    for right in [true, false] {
        let g = beside(right);
        let mut host = StackHost::new();
        host.set_geometry(g);
        host.set_rows(rows(10), "");
        assert!(host.open().opened);
        settle(&mut host);
        let f = host.frame().unwrap();
        let e = f.envelope;
        // Extruded from the Deck's side, toward the screen.
        if right {
            assert!((e.x - (g.rest.x + g.rest.width)).abs() < 1e-3, "{e:?}");
        } else {
            assert!((e.x + e.width - g.rest.x).abs() < 1e-3, "{e:?}");
        }
        assert!(e.width >= SEARCH_MIN);
        // Within the frame, centred on the Deck where it fits.
        assert!(e.y >= 26.0 - 1e-3 && e.y + e.height <= 774.0 + 1e-3);
        // The search field on top, the grid below it, laid from the top down.
        assert!((f.row.y - e.y).abs() < 1e-3 && (f.row.height - HEIGHT).abs() < 1e-3);
        assert!(f.control.y > e.y && f.control.y + f.control.height < e.y + HEIGHT);
        assert!(f.control.width > g.rest_control.width);
        assert!(f.grid.y > f.row.y + f.row.height);
        assert!(
            f.tiles
                .iter()
                .all(|t| t.rect.x >= e.x && t.rect.x + t.rect.width <= e.x + e.width)
        );
        assert!(f.radius <= e.width / 2.0 && f.radius <= e.height / 2.0);
        // It listens along the Deck's side edge while closed.
        let opener = g.opener();
        assert!(opener.width <= 10.0 && opener.height > g.rest.height);
        assert_eq!(opener.x == 0.0, right);
    }
}

#[test]
fn beside_a_turned_deck_a_hosted_content_fills_the_panel_without_a_search_row() {
    let g = beside(true);
    let mut host = StackHost::new();
    host.set_geometry(g);
    host.show(SETTINGS);
    settle(&mut host);
    let f = host.frame().unwrap();
    let hosted = f.hosted.expect("a hosted box");
    assert!(f.row.height.abs() < 1e-3, "no search row");
    assert!(
        hosted.y >= f.envelope.y
            && hosted.y + hosted.height <= f.envelope.y + f.envelope.height + 1e-3
    );
    assert!(
        hosted.x >= f.envelope.x
            && hosted.x + hosted.width <= f.envelope.x + f.envelope.width + 1e-3
    );
}

#[test]
fn a_switch_lays_the_new_content_out_where_it_will_stand() {
    // DECK-PANEL-01 (consigne 21, « apps jump or slide »): from Settings
    // back to the AppStack the apps were laid out against the moving far
    // edge and slid with it. During a switch the new content stands at its
    // final place while the panel resizes around it.
    let mut host = open_host(12, true);
    let mut t = Instant::now();
    host.show(PanelContent::Hosted {
        width: 880.0,
        height: 700.0,
    });
    while host.tick(t, false) {
        t += Duration::from_millis(16);
    }
    let hosted_height = host.frame().unwrap().envelope.height;
    // Settings → AppStack: the tiles stand still, the envelope moves.
    host.show(PanelContent::AppStack);
    let mut tiles_seen: Option<Vec<Rect>> = None;
    let mut envelopes = Vec::new();
    while host.tick(t, false) {
        t += Duration::from_millis(16);
        let frame = host.frame().unwrap();
        envelopes.push(frame.envelope.height);
        let tiles: Vec<Rect> = frame.tiles.iter().map(|tile| tile.rect).collect();
        match &tiles_seen {
            None => tiles_seen = Some(tiles),
            Some(first) => assert_eq!(&tiles, first, "the apps slid"),
        }
        assert!(envelopes.len() < 400);
    }
    assert!(envelopes.len() > 3, "the panel resized over several frames");
    assert!(
        (envelopes[0] - hosted_height).abs() < hosted_height,
        "it started from Settings' size"
    );
    // AppStack → Settings: the hosted box stands still likewise.
    host.show(PanelContent::Hosted {
        width: 880.0,
        height: 700.0,
    });
    let mut box_seen = None;
    while host.tick(t, false) {
        t += Duration::from_millis(16);
        let hosted = host.frame().unwrap().hosted.expect("hosted");
        match box_seen {
            None => box_seen = Some(hosted),
            Some(first) => assert_eq!(hosted, first, "Settings' box slid"),
        }
    }
}

#[test]
fn the_rail_and_six_columns_fit_dp2_in_portrait() {
    use crate::deck::stack_content::AppCategory;
    // Consigne 12's DP-2: 1080 × 1920, the Deck at the bottom.
    let rest = Rect::new(352.0, 1842.0, 310.0, 68.0);
    let g = StackGeometry {
        beside: None,
        viewport: (1080.0, 1920.0),
        border: 10.0,
        rest,
        rest_control: Rect::new(604.0, 1852.0, 48.0, 48.0),
        grows_up: true,
        span: (26.0, 1054.0),
        limit: 26.0,
    };
    let cats = [
        "Network",
        "Office",
        "Graphics",
        "Audio",
        "Development",
        "Game",
        "System",
        "Utility",
        "Unknown",
    ];
    let rows: Vec<AppRow> = (0..40)
        .map(|i| categorised(&format!("a{i:02}"), &format!("A{i:02}"), &[cats[i % 9]]))
        .collect();
    let mut host = StackHost::new();
    host.set_geometry(g);
    // The French labels as measured: the widest is 94 px.
    host.set_label_widths([30.0, 50.0, 60.0, 70.0, 50.0, 40.0]);
    host.set_catalogue(AppCategory::ALL);
    host.set_rows(rows, "");
    host.open();
    settle(&mut host);
    let f = host.frame().unwrap();
    let rail = f.rail.as_ref().expect("the rail stands");
    assert_eq!(f.columns, 6);
    assert_eq!(rail.entries.len(), 6);
    assert!(f.envelope.x >= 26.0 - 0.5 && f.envelope.x + f.envelope.width <= 1054.0 + 0.5);
    assert!(rail.view.height >= 378.0, "no scroll: {}", rail.view.height);
    let parts = vec![
        ("search".to_owned(), f.control),
        ("rail".to_owned(), rail.view),
        ("grid".to_owned(), f.grid),
    ];
    let (overlaps, outside) = layout_conflicts(&parts, (1080.0, 1920.0));
    assert!(overlaps.is_empty(), "{overlaps:?}");
    assert!(outside.is_empty(), "{outside:?}");
}

fn settle(host: &mut StackHost) {
    host.tick(Instant::now(), true);
}

fn open_host(n: usize, grows_up: bool) -> StackHost {
    let mut host = StackHost::new();
    host.set_geometry(geometry(grows_up));
    host.set_rows(rows(n), "");
    assert!(host.open().opened);
    settle(&mut host);
    host
}

#[test]
fn closed_it_paints_nothing_and_listens_on_the_border_under_the_deck() {
    let mut host = StackHost::new();
    host.set_geometry(geometry(true));
    host.set_rows(rows(3), "");
    assert!(host.frame().is_none());
    let opener = host.input_rects();
    assert_eq!(opener.len(), 1);
    assert!(
        opener[0].contains(640.0, 797.0),
        "the border under the Deck"
    );
    assert!(!opener[0].contains(640.0, 700.0));
}

#[test]
fn open_the_deck_shows_the_agnosix_panel_above_the_unchanged_deck() {
    let host = open_host(10, true);
    let g = geometry(true);
    let f = host.frame().expect("open");
    assert_eq!(f.phase, 1.0);
    assert_eq!(f.columns, 6);
    // Six 76 px appcards, five 6 px gaps, a 14 px pad on each side.
    assert_eq!(
        f.envelope.width,
        6.0 * TILE + 5.0 * TILE_GAP + 2.0 * PANEL_PAD
    );
    // The Deck stays at rest; the panel overlaps its base by 4 px (cards
    // start 10 px in, the panel stops 6 px short of them).
    assert_eq!(f.row, g.rest);
    assert_eq!(
        f.envelope.x + f.envelope.width / 2.0,
        (g.span.0 + g.span.1) / 2.0
    );
    assert_eq!(f.envelope.y + f.envelope.height, g.rest.y + 4.0);
    assert_eq!(f.radius, PANEL_RADIUS);
    // The header, the field and the body are inside the panel: header 32,
    // gap 6, field 40, gap 6, body with a heading and two appcard rows.
    assert_eq!(f.header.height, HEADER_H);
    assert_eq!(f.close.width, 32.0);
    assert_eq!(f.control.height, FIELD_H);
    assert_eq!(f.control.y, f.header.y + HEADER_H + HEADER_GAP);
    assert_eq!(
        f.grid.height,
        crate::deck::stack_content::HEADING + 4.0 + 2.0 * TILE_HEIGHT + TILE_GAP
    );
    assert_eq!(f.headings.len(), 1);
    assert_eq!(f.tiles.len(), 10);
    assert!(f.tiles[0].current);
    assert!(!f.tiles[0].focused, "the field holds the keyboard at open");
    assert_eq!(
        f.tiles[6].rect.y,
        f.tiles[0].rect.y + TILE_HEIGHT + TILE_GAP,
        "reading order"
    );
    assert!(f.control.y + f.control.height <= f.grid.y);
}

#[test]
fn the_panel_close_button_is_live_in_the_header() {
    let mut host = open_host(4, true);
    let f = host.frame().unwrap();
    assert!(f.header.width > 0.0 && f.header.height == HEADER_H);
    assert_eq!(f.close.width, 32.0);
    assert_eq!(f.close.height, 32.0);
    assert!(f.close.x >= f.header.x);
    assert!(f.close.x + f.close.width <= f.header.x + f.header.width + 1e-3);
    assert!(!f.close.contains(f.envelope.x, f.envelope.y));
    let cx = f.close.x + f.close.width / 2.0;
    let cy = f.close.y + f.close.height / 2.0;
    let out = host.pointer_down(cx, cy);
    assert!(out.consumed && out.closed);
}

#[test]
fn hanging_from_the_top_it_places_the_panel_below_the_deck() {
    let host = open_host(4, false);
    let g = geometry(false);
    let f = host.frame().expect("open");
    assert_eq!(f.envelope.y, g.rest.y + HEIGHT - crate::deck::pad() + 6.0);
    assert_eq!(f.row, g.rest);
    assert!(f.grid.y + f.grid.height <= f.envelope.y + f.envelope.height - PANEL_PAD + 1e-3);
}

#[test]
fn a_one_result_panel_keeps_the_search_field_usable() {
    let mut host = StackHost::new();
    let mut g = geometry(true);
    g.rest = Rect::new(390.0, g.rest.y, 500.0, HEIGHT);
    g.rest_control = Rect::new(g.rest.x + 500.0 - 10.0 - 96.0, g.rest.y + 10.0, 96.0, 48.0);
    host.set_geometry(g);
    host.set_rows(rows(1), "x");
    host.open();
    settle(&mut host);
    let f = host.frame().unwrap();
    // DECK-02 (A02): the grid fits its one result; the panel never
    // narrows under the search field's minimum.
    assert_eq!(f.columns, 1);
    assert_eq!(f.envelope.width, SEARCH_MIN + 2.0 * PANEL_PAD);
    assert!((f.control.width - SEARCH_MIN).abs() < 1e-3);
    // A narrow span still holds the envelope.
    g.span = (420.0, 860.0);
    host.set_geometry(g);
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.envelope.x >= 420.0 - 1e-3 && f.envelope.x + f.envelope.width <= 860.0 + 1e-3);
}

#[test]
fn the_panel_body_caps_to_the_safe_height_and_scrolls_to_the_current_tile() {
    let mut host = open_host(40, true);
    let f = host.frame().unwrap();
    let safe_body = 0.7 * (VIEWPORT.1 - 2.0 * 10.0) - (HEADER_H + HEADER_GAP + FIELD_H + FIELD_GAP);
    assert!(
        (f.grid.height - safe_body).abs() < 1e-3,
        "{}",
        f.grid.height
    );
    for _ in 0..6 {
        host.key(StackKey::Down);
    }
    let f = host.frame().unwrap();
    let current = f.tiles.iter().find(|t| t.current).expect("current painted");
    assert_eq!(current.index, 36);
    assert!(
        current.rect.y + TILE_HEIGHT <= f.grid.y + f.grid.height + 1e-3,
        "scrolled into view"
    );
}

#[test]
fn a_room_too_short_caps_the_grid() {
    let mut host = StackHost::new();
    let mut g = geometry(true);
    g.limit = g.rest.y - 200.0;
    host.set_geometry(g);
    host.set_rows(rows(30), "");
    host.open();
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.envelope.y >= g.limit - 1e-3);
}

#[test]
fn arrows_move_in_two_dimensions_and_clamp() {
    let mut host = open_host(10, true);
    let at = |h: &StackHost| h.current().unwrap().name.clone();
    host.key(StackKey::Right);
    assert_eq!(at(&host), "App 01");
    host.key(StackKey::Down);
    assert_eq!(at(&host), "App 07");
    host.key(StackKey::Down);
    assert_eq!(at(&host), "App 07", "no row below");
    host.key(StackKey::Up);
    host.key(StackKey::Up);
    assert_eq!(at(&host), "App 01", "Up clamps on the first row");
    host.key(StackKey::Left);
    host.key(StackKey::Left);
    assert_eq!(at(&host), "App 00");
    host.key(StackKey::Tab);
    host.key(StackKey::BackTab);
    assert_eq!(at(&host), "App 00");
    host.key(StackKey::PageDown);
    assert_eq!(
        at(&host),
        "App 09",
        "a page past the end lands on the last tile"
    );
    // From the row above the last, Down reaches the last tile.
    let mut host = open_host(10, true);
    for _ in 0..5 {
        host.key(StackKey::Right);
    }
    host.key(StackKey::Down);
    assert_eq!(at(&host), "App 09");
}

#[test]
fn enter_launches_the_current_tile_and_escape_closes() {
    let mut host = open_host(3, true);
    host.key(StackKey::Right);
    let outcome = host.key(StackKey::Enter);
    assert_eq!(
        outcome.launch.map(|(e, _)| e.as_str().to_owned()),
        Some("app01.desktop".into())
    );
    let outcome = host.key(StackKey::Escape);
    assert!(outcome.closed && !host.is_open());
    // No results: Enter launches nothing.
    let mut host = open_host(3, true);
    host.set_rows(Vec::new(), "zzz");
    assert!(host.key(StackKey::Enter).launch.is_none());
    assert_eq!(
        host.frame().unwrap().empty,
        Some(crate::deck::stack_content::StackEmpty::NoResults)
    );
}

#[test]
fn a_new_query_resets_the_current_tile_but_an_identical_refresh_does_not() {
    let mut host = open_host(5, true);
    host.key(StackKey::Right);
    assert!(!host.set_rows(rows(5), ""));
    assert_eq!(host.current().unwrap().name, "App 01");
    assert!(host.set_rows(rows(5), "app"));
    assert_eq!(host.current().unwrap().name, "App 00");
}

#[test]
fn a_catalog_refresh_keeps_the_current_entry_by_identity() {
    let mut host = open_host(5, true);
    host.key(StackKey::Right);
    assert_eq!(host.current().unwrap().name, "App 01");
    // A new generation (same entries) is a changed row set, but the entry id
    // survives: it remains current. A new entry inserted before it re-sorts
    // the rows; the selection follows the entry, not the index.
    let next_generation = different_generation();
    assert_ne!(next_generation, generation());
    let mut changed = rows(5);
    for row in &mut changed {
        row.generation = next_generation.clone();
    }
    changed.push(row("a0", "App -0"));
    changed.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.entry.as_str().cmp(b.entry.as_str()))
    });
    assert!(host.set_rows(changed, ""));
    assert_eq!(host.current().unwrap().entry.as_str(), "app01.desktop");

    // When the current entry disappears, the first tile takes over.
    let mut fewer: Vec<AppRow> = rows(5)
        .into_iter()
        .filter(|row| row.entry.as_str() != "app01.desktop")
        .collect();
    fewer.sort_by_key(|a| a.name.to_lowercase());
    assert!(host.set_rows(fewer, ""));
    assert_eq!(host.current().unwrap().entry.as_str(), "app00.desktop");
}

#[test]
fn a_drag_inward_from_the_border_opens_past_the_threshold() {
    for grows_up in [true, false] {
        let mut host = StackHost::new();
        host.set_geometry(geometry(grows_up));
        host.set_rows(rows(3), "");
        let (start, short, far) = if grows_up {
            (797.0, 760.0, 740.0)
        } else {
            (3.0, 40.0, 60.0)
        };
        assert!(host.pointer_down(640.0, start).consumed);
        assert!(!host.pointer_moved(640.0, short).opened);
        assert!(host.pointer_moved(640.0, far).opened);
        assert!(host.pointer_up(640.0, far).consumed);
        assert!(host.is_open());
    }
    // Away from the Deck the border is not the AppStack's.
    let mut host = StackHost::new();
    host.set_geometry(geometry(true));
    assert!(!host.pointer_down(100.0, 797.0).consumed);
}

#[test]
fn a_click_on_a_tile_launches_it_but_a_drag_does_not() {
    let mut host = open_host(3, true);
    let tile = host.frame().unwrap().tiles[2].rect;
    let (x, y) = (tile.x + 40.0, tile.y + 40.0);
    assert!(host.pointer_down(x, y).consumed);
    let outcome = host.pointer_up(x, y);
    assert_eq!(
        outcome.launch.map(|(e, _)| e.as_str().to_owned()),
        Some("app02.desktop".into())
    );
    host.pointer_down(x, y);
    host.pointer_moved(x + 3.0, y);
    assert!(host.is_open(), "within the slop");
    let pulled = host.pointer_moved(x + 20.0, y);
    assert!(pulled.closed, "pulling a tile out retracts the AppStack");
    assert_eq!(
        pulled.drag.map(|row| row.entry.as_str().to_owned()),
        Some("app02.desktop".into())
    );
    assert!(host.pointer_up(x + 20.0, y).launch.is_none());
}

#[test]
fn a_joker_tile_can_be_dragged_out_for_its_macro() {
    use crate::deck::stack_content::StackTab;
    let mut rows = four_categories();
    rows.push(joker_row("macro.focus-mode", "Focus mode"));
    let mut host = rail_host(rows, true);
    assert!(host.select_tab(StackTab::Jokers));
    settle(&mut host);
    let tile = host.frame().unwrap().tiles[0].rect;
    let (x, y) = (tile.x + tile.width / 2.0, tile.y + tile.height / 2.0);
    assert!(host.pointer_down(x, y).consumed);
    let pulled = host.pointer_moved(x + 20.0, y);
    assert!(pulled.closed, "pulling a Joker out retracts the AppStack");
    assert_eq!(
        pulled.drag.and_then(|row| row.joker),
        Some("macro.focus-mode")
    );
}

#[test]
fn a_drag_that_starts_off_the_tiles_is_not_a_tile_drag() {
    let mut host = open_host(3, true);
    let grid = host.frame().unwrap().grid;
    // The grid's far end, past the three tiles of its first row.
    let (x, y) = (grid.x + grid.width - 4.0, grid.y + 10.0);
    assert!(host.pointer_down(x, y).consumed);
    let moved = host.pointer_moved(x - 30.0, y);
    assert!(moved.drag.is_none() && !moved.closed);
    assert!(
        host.pointer_moved(x - 30.0, y + 70.0).closed,
        "the close gesture"
    );
}

#[test]
fn the_deck_row_keeps_its_presses_a_drag_toward_the_border_or_a_press_outside_closes() {
    let mut host = open_host(3, true);
    let f = host.frame().unwrap();
    let row = f.row;
    assert!(
        !host.pointer_down(row.x + 40.0, row.y + 30.0).consumed,
        "Deck cards"
    );
    let tile = f.tiles[0].rect;
    host.pointer_down(tile.x + 10.0, tile.y + 10.0);
    assert!(host.pointer_moved(tile.x + 10.0, tile.y + 70.0).closed);
    let mut host = open_host(3, true);
    assert!(host.pointer_down(100.0, 100.0).closed);
}

#[test]
fn opening_extrudes_in_full_motion_and_closing_retracts_into_the_deck() {
    let mut host = StackHost::new();
    host.set_geometry(geometry(true));
    host.set_rows(rows(8), "");
    host.open();
    let mut t = Instant::now();
    let mut heights = Vec::new();
    while host.tick(t, false) {
        heights.push(host.frame().map_or(0.0, |f| f.envelope.height));
        t += Duration::from_millis(16);
        assert!(heights.len() < 400);
    }
    assert!(heights.len() > 5, "it animates");
    assert!(heights.windows(2).take(5).all(|w| w[1] >= w[0]), "it grows");
    host.close();
    while host.tick(t, false) {
        t += Duration::from_millis(16);
    }
    assert!(host.frame().is_none(), "back inside the Deck");
}

#[test]
fn wheel_scrolls_without_moving_the_current_tile() {
    let mut host = open_host(40, true);
    let f = host.frame().unwrap();
    let first = f.tiles[0].index;
    let at = (f.grid.x + 10.0, f.grid.y + 10.0);
    assert!(host.wheel(at.0, at.1, 104.0).changed);
    let f = host.frame().unwrap();
    assert_eq!(
        f.tiles.iter().find(|t| t.rect.y >= f.grid.y).unwrap().index,
        first + 6
    );
    assert_eq!(host.current().unwrap().name, "App 00");
}

#[test]
fn feedback_takes_a_line_at_the_far_edge_and_a_new_query_clears_it() {
    let mut host = open_host(3, true);
    let before = host.frame().unwrap().grid;
    host.set_feedback(Some("Could not launch".into()));
    let mut t = Instant::now();
    while host.tick(t, false) {
        t += Duration::from_millis(16);
    }
    let f = host.frame().unwrap();
    let (rect, _) = f.feedback.clone().expect("feedback");
    assert!(rect.y >= f.grid.y && rect.y + rect.height <= f.grid.y + f.grid.height + 1e-3);
    assert_eq!(f.grid.height, before.height);
    host.set_rows(rows(3), "a");
    assert!(host.frame().unwrap().feedback.is_none());
}

#[test]
fn empty_query_orders_favourites_then_frequency_then_name() {
    let mut freq = LaunchFrequency::default();
    let a = row("a", "Alpha");
    let b = row("b", "Beta");
    let c = row("c", "Gamma");
    let mut d = row("d", "Delta");
    d.favourite = true;
    freq.record(&c.entry);
    freq.record(&c.entry);
    freq.record(&b.entry);
    let ordered = order_rows(
        vec![d.clone(), a.clone(), b.clone(), c.clone()],
        &freq,
        true,
    );
    let names: Vec<_> = ordered.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Delta", "Gamma", "Beta", "Alpha"]);
    let kept = order_rows(vec![a, b, c, d], &freq, false);
    let names: Vec<_> = kept.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        ["Alpha", "Beta", "Gamma", "Delta"],
        "a query keeps search order"
    );
}

fn categorised(id: &str, name: &str, categories: &[&str]) -> AppRow {
    let mut r = row(id, name);
    r.categories = categories.iter().map(|c| (*c).to_owned()).collect();
    r
}

/// APPSTACK-UX-02: a host whose labels are measured (80 px each) and whose
/// catalogue holds the rows' categories: the rail stands.
fn rail_host(rows: Vec<AppRow>, grows_up: bool) -> StackHost {
    use crate::deck::stack_content::AppCategory;
    let mut host = StackHost::new();
    host.set_geometry(geometry(grows_up));
    host.set_label_widths([80.0; 6]);
    host.set_catalogue(
        rows.iter()
            .filter(|r| r.joker.is_none())
            .map(|r| AppCategory::of(&r.categories)),
    );
    host.set_rows(rows, "");
    host.open();
    settle(&mut host);
    host
}

fn four_categories() -> Vec<AppRow> {
    let mut running = categorised("term", "Terminal", &["System", "TerminalEmulator"]);
    running.running = true;
    running.pinned = true;
    vec![
        categorised("web", "Browser", &["Network", "WebBrowser"]),
        running,
        categorised("paint", "Paint", &["Graphics"]),
    ]
}

#[test]
fn the_rail_shows_a_category() {
    use crate::deck::stack_content::{AppCategory, StackTab};
    let mut host = rail_host(four_categories(), true);
    let f = host.frame().unwrap();
    let rail = f.rail.as_ref().expect("the rail stands");
    let slugs: Vec<_> = rail.entries.iter().map(|e| e.scope.slug()).collect();
    assert_eq!(slugs, ["all", "internet", "media", "system", "jokers"]);
    assert!(rail.entries[0].current, "All is current");
    assert!(f.proposal.is_none(), "no mode is shown at rest");
    // The rail stands left of the grid.
    assert!(rail.view.x + rail.view.width + RAIL_GAP <= f.grid.x + 0.5);
    // A press on System shows only the terminal, its state on the tile.
    let system = rail.entries[3].rect;
    let out = host.pointer_down(system.x + 4.0, system.y + 4.0);
    assert!(out.consumed && out.changed);
    assert_eq!(host.take_scope_event(), Some(ScopeVia::Press));
    host.pointer_up(system.x + 4.0, system.y + 4.0);
    settle(&mut host);
    let f = host.frame().unwrap();
    assert_eq!(host.tab(), StackTab::Category(AppCategory::System));
    assert_eq!(f.tiles.len(), 1);
    assert!(f.tiles[0].row.running && f.tiles[0].row.pinned);
    assert_eq!(
        host.keys(),
        StackKeys::Grid,
        "a press leaves the keyboard on the grid"
    );
}

#[test]
fn a_search_starts_in_all_and_the_rail_counts_its_results() {
    use crate::deck::stack_content::{AppCategory, StackTab};
    let mut host = rail_host(four_categories(), true);
    assert!(host.select_tab(StackTab::Category(AppCategory::Media)));
    host.take_scope_event();
    // A search moves the scope to All, and the rail counts.
    host.set_rows(vec![categorised("paint", "Paint", &["Graphics"])], "pnt");
    settle(&mut host);
    assert_eq!(host.tab(), StackTab::All);
    assert_eq!(host.take_scope_event(), Some(ScopeVia::Search));
    let f = host.frame().unwrap();
    let rail = f.rail.as_ref().unwrap();
    let counts: Vec<_> = rail
        .entries
        .iter()
        .map(|e| (e.scope.slug(), e.count, e.enabled))
        .collect();
    assert_eq!(
        counts,
        [
            ("all", Some(1), true),
            ("internet", Some(0), false),
            ("media", Some(1), true),
            ("system", Some(0), false),
            ("jokers", Some(0), false),
        ]
    );
    assert_eq!(f.tiles[0].marked, vec![0, 3, 4]);
    // A press on a disabled entry does nothing; on one with results, it
    // narrows them.
    let internet = rail.entries[1].rect;
    let out = host.pointer_down(internet.x + 4.0, internet.y + 4.0);
    assert!(out.consumed && !out.changed);
    let media = rail.entries[2].rect;
    assert!(host.pointer_down(media.x + 4.0, media.y + 4.0).changed);
    assert_eq!(host.tab(), StackTab::Category(AppCategory::Media));
    // Clearing the query keeps the scope and removes the counts.
    host.set_rows(four_categories(), "");
    settle(&mut host);
    assert_eq!(host.tab(), StackTab::Category(AppCategory::Media));
    assert!(
        host.frame()
            .unwrap()
            .rail
            .unwrap()
            .entries
            .iter()
            .all(|e| e.count.is_none())
    );
}

#[test]
fn a_narrowed_category_left_without_results_says_so() {
    use crate::deck::stack_content::{AppCategory, StackEmpty, StackTab};
    let mut host = rail_host(four_categories(), true);
    host.set_rows(
        vec![
            categorised("web", "Browser", &["Network"]),
            categorised("paint", "Paint", &["Graphics"]),
        ],
        "b",
    );
    assert!(host.select_tab(StackTab::Category(AppCategory::Internet)));
    host.set_rows(vec![categorised("paint", "Paint", &["Graphics"])], "pa");
    settle(&mut host);
    assert_eq!(host.tab(), StackTab::Category(AppCategory::Internet));
    let f = host.frame().unwrap();
    assert_eq!(
        f.empty,
        Some(StackEmpty::NoResultsIn(AppCategory::Internet))
    );
    assert_eq!(
        f.rail.unwrap().entries[0].count,
        Some(1),
        "All counts more than 0"
    );
}

#[test]
fn shift_tab_from_the_first_tile_enters_the_rail_and_tab_or_enter_come_back() {
    use crate::deck::stack_content::{AppCategory, StackTab};
    let mut host = rail_host(four_categories(), true);
    let out = host.key(StackKey::BackTab);
    assert!(out.keys_moved && host.keys() == StackKeys::Rail);
    // Down shows the next category at once; Up comes back.
    host.key(StackKey::Down);
    assert_eq!(host.tab(), StackTab::Category(AppCategory::Internet));
    assert_eq!(host.take_scope_event(), Some(ScopeVia::Keys));
    host.key(StackKey::Up);
    assert_eq!(host.tab(), StackTab::All);
    // Enter returns to the grid and launches nothing.
    let out = host.key(StackKey::Enter);
    assert!(out.keys_moved && out.launch.is_none() && host.keys() == StackKeys::Grid);
    // Shift+Tab, then Tab, returns too; Escape in the rail closes.
    host.key(StackKey::BackTab);
    assert!(host.key(StackKey::Tab).keys_moved && host.keys() == StackKeys::Grid);
    host.key(StackKey::BackTab);
    assert!(host.key(StackKey::Escape).closed);
}

#[test]
fn one_ring_at_a_time() {
    let mut host = rail_host(four_categories(), true);
    let f = host.frame().unwrap();
    assert!(
        f.tiles.iter().all(|t| !t.focused),
        "the field holds the keyboard"
    );
    assert!(f.rail.unwrap().entries.iter().all(|e| !e.focused));
    host.key(StackKey::Right);
    let f = host.frame().unwrap();
    assert_eq!(f.tiles.iter().filter(|t| t.focused).count(), 1);
    host.key(StackKey::Left);
    host.key(StackKey::BackTab);
    let f = host.frame().unwrap();
    assert!(f.tiles.iter().all(|t| !t.focused));
    assert_eq!(
        f.rail.unwrap().entries.iter().filter(|e| e.focused).count(),
        1
    );
}

#[test]
fn no_application_says_so_and_jokers_stays_the_only_scope() {
    use crate::deck::stack_content::StackEmpty;
    let mut host = rail_host(Vec::new(), true);
    let f = host.frame().unwrap();
    // K1: ★ Jokers is always the last rail entry, even with no application.
    let slugs: Vec<_> = f
        .rail
        .as_ref()
        .unwrap()
        .entries
        .iter()
        .map(|e| e.scope.slug())
        .collect();
    assert_eq!(slugs, ["all", "jokers"]);
    assert_eq!(f.rail_hidden, None);
    assert_eq!(f.empty, Some(StackEmpty::NoApplications));
    assert!(host.key(StackKey::Enter).launch.is_none());
    host.key(StackKey::BackTab);
    assert_eq!(host.keys(), StackKeys::Rail);
    assert!(host.key(StackKey::Tab).keys_moved);
    assert_eq!(host.keys(), StackKeys::Grid);
}

#[test]
fn one_category_still_has_its_rail() {
    let host = rail_host(vec![categorised("web", "Browser", &["Network"])], true);
    let slugs: Vec<_> = host
        .frame()
        .unwrap()
        .rail
        .unwrap()
        .entries
        .iter()
        .map(|e| e.scope.slug())
        .collect();
    assert_eq!(slugs, ["all", "internet", "jokers"]);
}

#[test]
fn an_unmeasured_host_lays_out_no_rail() {
    let host = open_host(3, true);
    let f = host.frame().unwrap();
    assert!(f.rail.is_none());
    assert_eq!(f.rail_hidden, Some(RailHidden::Unmeasured));
}

#[test]
fn a_narrow_span_gives_up_columns_before_the_rail() {
    let rows: Vec<AppRow> = (0..12)
        .map(|i| categorised(&format!("a{i}"), &format!("A{i}"), &["Network"]))
        .collect();
    let mut wide = geometry(true);
    wide.span = (100.0, 620.0);
    let mut host = StackHost::new();
    host.set_geometry(wide);
    host.set_label_widths([80.0; 6]);
    host.set_catalogue([crate::deck::stack_content::AppCategory::Internet]);
    host.set_rows(rows.clone(), "");
    host.open();
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.rail.is_some());
    assert_eq!(f.columns, 4);
    let mut narrow = wide;
    narrow.span = (100.0, 330.0);
    host.set_geometry(narrow);
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.rail.is_none());
    assert_eq!(f.rail_hidden, Some(RailHidden::Narrow));
    assert!(f.columns >= 1);
}

#[test]
fn the_rail_and_tiles_stand_still_while_a_search_reshapes_the_panel() {
    let rows: Vec<AppRow> = (0..12)
        .map(|i| {
            let cat = ["Network", "Graphics", "System"][i % 3];
            categorised(&format!("a{i:02}"), &format!("A{i:02}"), &[cat])
        })
        .collect();
    let mut host = rail_host(rows.clone(), true);
    host.set_rows(rows[..2].to_vec(), "a0");
    let mut t = Instant::now();
    let mut seen: Option<(Vec<Rect>, Vec<Rect>)> = None;
    let mut widths = Vec::new();
    while host.tick(t, false) {
        t += Duration::from_millis(16);
        let f = host.frame().unwrap();
        let rail: Vec<Rect> = f
            .rail
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .map(|e| e.rect)
            .collect();
        let tiles: Vec<Rect> = f.tiles.iter().map(|t| t.rect).collect();
        widths.push(f.envelope.width);
        match &seen {
            None => seen = Some((rail, tiles)),
            Some((r, tl)) => {
                assert_eq!(&rail, r, "the rail slid");
                assert_eq!(&tiles, tl, "the tiles slid");
            }
        }
        assert!(widths.len() < 400);
    }
    assert!(widths.len() > 3, "the envelope resized over several frames");
}

#[test]
fn a_room_shorter_than_the_rail_scrolls_the_rail_alone() {
    use crate::deck::stack_content::AppCategory;
    let rows: Vec<AppRow> = [
        "Network",
        "Office",
        "Graphics",
        "Audio",
        "Development",
        "Game",
        "System",
        "Utility",
        "Unknown",
    ]
    .iter()
    .enumerate()
    .map(|(i, c)| categorised(&format!("a{i}"), &format!("A{i}"), &[c]))
    .collect();
    let mut short = geometry(true);
    short.limit = short.rest.y - 180.0;
    let mut host = StackHost::new();
    host.set_geometry(short);
    host.set_label_widths([80.0; 6]);
    host.set_catalogue(AppCategory::ALL);
    host.set_rows(rows, "");
    host.open();
    settle(&mut host);
    let f = host.frame().unwrap();
    let rail = f.rail.expect("the rail stands");
    assert_eq!(rail.entries.len(), 6);
    assert!(
        rail.view.height < 378.0,
        "the room is short: {}",
        rail.view.height
    );
    let before: Vec<Rect> = rail.entries.iter().map(|e| e.rect).collect();
    let tiles_before: Vec<Rect> = f.tiles.iter().map(|t| t.rect).collect();
    let at = (rail.view.x + 10.0, rail.view.y + 10.0);
    assert!(host.wheel(at.0, at.1, 48.0).changed);
    let f = host.frame().unwrap();
    let after: Vec<Rect> = f.rail.unwrap().entries.iter().map(|e| e.rect).collect();
    assert_eq!(after[0].y, before[0].y - 48.0);
    let tiles_after: Vec<Rect> = f.tiles.iter().map(|t| t.rect).collect();
    assert_eq!(tiles_after, tiles_before, "the grid did not scroll");
    // From the keyboard the last entry comes into view.
    host.key(StackKey::BackTab);
    host.key(StackKey::PageDown);
    let f = host.frame().unwrap();
    assert!(f.rail.unwrap().entries.last().unwrap().in_view);
}

#[test]
fn hover_changes_on_the_rail_are_quiet() {
    let mut host = rail_host(four_categories(), true);
    let rail = host.frame().unwrap().rail.unwrap();
    let r = rail.entries[2].rect;
    let out = host.pointer_moved(r.x + 4.0, r.y + 4.0);
    assert!(out.changed && out.quiet);
}

// Agnosix M6: the Deck row is untouched; the field and grid live in the
// floating panel above it.

#[test]
fn the_field_belongs_to_the_panel_and_the_deck_row_is_untouched() {
    use crate::deck::modules::DeckModuleId::{AppStack, Dictation, Settings};
    let spacing = crate::deck::DeckSpacing {
        modules: Some(vec![Dictation, AppStack, Settings]),
        ..Default::default()
    };
    let rest = crate::deck::deck_layout_spaced(&[], &spacing, 400.0, 700.0);
    let mut g = geometry(true);
    g.rest = rest.deck;
    g.rest_control = rest.control;
    let mut host = StackHost::new();
    host.set_geometry(g);
    host.set_rows(rows(10), "");
    host.open();
    settle(&mut host);
    let frame = host.frame().unwrap();
    assert_eq!(frame.row, rest.deck);
    assert_eq!(frame.row_shift, 0.0);
    assert_ne!(frame.control, rest.control, "the field left the Deck row");
    assert!(frame.envelope.contains(frame.control.x, frame.control.y));
    assert!(frame.envelope.contains(
        frame.control.x + frame.control.width,
        frame.control.y + frame.control.height
    ));
    assert!(frame.control.y + frame.control.height < frame.row.y);
    assert!((frame.envelope.y + frame.envelope.height - (frame.row.y + 4.0)).abs() < 1e-3);
}

// DECK-PANEL-01: one panel, several contents.

const SETTINGS: PanelContent = PanelContent::Hosted {
    width: 700.0,
    height: 380.0,
};

#[test]
fn a_hosted_content_gets_its_box_and_the_row_keeps_its_cards() {
    let g = geometry(true);
    let mut host = StackHost::new();
    host.set_geometry(g);
    host.set_rows(rows(10), "");
    let outcome = host.show(SETTINGS);
    assert!(outcome.consumed && outcome.changed);
    assert!(!outcome.opened, "no search field to focus");
    settle(&mut host);
    let f = host.frame().unwrap();
    assert_eq!(f.content, SETTINGS);
    let hosted = f.hosted.expect("a hosted box");
    assert_eq!(f.grid, hosted);
    assert!((hosted.width - 700.0).abs() < 1e-3);
    assert!((hosted.height - 380.0).abs() < 1e-3);
    // Inside the extruded part, padded like the grid.
    assert!(hosted.x >= f.clip.x + GRID_PAD - 1e-3);
    assert!(hosted.x + hosted.width <= f.clip.x + f.clip.width - GRID_PAD + 1e-3);
    assert!(hosted.y >= f.clip.y + GRID_PAD - 1e-3);
    assert!(hosted.y + hosted.height <= f.clip.y + f.clip.height + 1e-3);
    // Nothing of the AppStack is laid out.
    assert!(f.tiles.is_empty() && f.rail.is_none() && f.proposal.is_none());
    assert!(f.headings.is_empty() && f.feedback.is_none() && f.empty.is_none());
    // No search field: the control keeps a card's width, and the row's
    // cards stay where the Deck stood (the envelope is centred on it).
    assert_eq!(f.control.width, g.rest_control.width);
    assert!(f.row_shift.abs() < 1e-3);
    assert!((f.envelope.width - (700.0 + 2.0 * GRID_PAD)).abs() < 1e-3);
}

#[test]
fn switching_content_resizes_the_panel_without_closing_it() {
    let mut host = open_host(10, true);
    let apps = host.frame().unwrap().envelope;
    let outcome = host.show(SETTINGS);
    assert!(outcome.changed && outcome.closed, "the field is cleared");
    assert!(host.is_open());
    // Step by step: the panel stays fully out and its size goes from the
    // AppStack's toward Settings', never through the closed Deck.
    let rest_width = geometry(true).rest.width;
    let mut now = Instant::now();
    let mut previous = apps.width;
    let mut steps = 0;
    while host.tick(now, false) {
        now += Duration::from_millis(8);
        let f = host.frame().expect("never hidden during a switch");
        assert_eq!(f.phase, 1.0, "the extrusion does not replay");
        assert!(f.envelope.width > rest_width);
        // A second-order response may overshoot; it never collapses.
        assert!(f.envelope.width >= apps.width.min(700.0 + 2.0 * GRID_PAD) - 40.0);
        previous = f.envelope.width;
        steps += 1;
        assert!(steps < 2000, "the switch settles");
    }
    assert!(steps > 1, "it moves over several frames");
    let settled = host.frame().unwrap();
    assert!((previous - settled.envelope.width).abs() < 1.0);
    assert!((settled.envelope.width - (700.0 + 2.0 * GRID_PAD)).abs() < 1.0);
    assert!(settled.hosted.is_some());

    // And back: the AppStack's field is focused again, its grid laid out.
    let back = host.show(PanelContent::AppStack);
    assert!(back.changed && back.opened && !back.closed);
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.hosted.is_none());
    assert_eq!(f.tiles.len(), 10);
    assert!((f.envelope.width - apps.width).abs() < 1.0);
}

#[test]
fn reduced_motion_switches_at_once() {
    let mut host = open_host(10, true);
    host.show(SETTINGS);
    host.tick(Instant::now(), true);
    let f = host.frame().unwrap();
    assert!((f.envelope.width - (700.0 + 2.0 * GRID_PAD)).abs() < 1.0);
}

#[test]
fn a_module_button_toggles_its_own_content_and_switches_from_the_other() {
    let mut host = StackHost::new();
    host.set_geometry(geometry(true));
    host.set_rows(rows(4), "");
    // The gear: out on Settings.
    assert!(host.toggle_content(SETTINGS).changed);
    assert!(host.is_open());
    // The magnifier while Settings is out: a switch, not a close.
    let switched = host.toggle();
    assert!(host.is_open() && switched.opened);
    assert_eq!(host.content(), PanelContent::AppStack);
    // The gear again: back to Settings; then the gear once more closes.
    host.toggle_content(SETTINGS);
    assert!(host.is_open());
    let other_size = PanelContent::Hosted {
        width: 500.0,
        height: 300.0,
    };
    assert!(
        host.toggle_content(other_size).closed,
        "same kind: it closes"
    );
    assert!(!host.is_open());
}

#[test]
fn a_hosted_content_keeps_its_keys_and_presses_and_escape_still_closes() {
    let mut host = StackHost::new();
    host.set_geometry(geometry(true));
    host.set_rows(rows(10), "");
    host.show(SETTINGS);
    settle(&mut host);
    let hosted = host.frame().unwrap().hosted.unwrap();
    let inside = (hosted.x + 20.0, hosted.y + 20.0);
    assert!(!host.key(StackKey::Down).consumed);
    assert!(!host.key(StackKey::Enter).consumed);
    assert!(!host.pointer_down(inside.0, inside.1).consumed);
    assert!(!host.wheel(inside.0, inside.1, 48.0).consumed);
    assert!(host.affordance_at(inside.0, inside.1).is_none());
    assert!(host.is_open());
    assert!(host.key(StackKey::Escape).closed);
}

#[test]
fn a_hosted_content_taller_than_the_room_is_capped() {
    let g = geometry(true);
    let mut host = StackHost::new();
    host.set_geometry(g);
    host.show(PanelContent::Hosted {
        width: 5000.0,
        height: 5000.0,
    });
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.envelope.width <= g.span.1 - g.span.0 + 1e-3);
    assert!(f.envelope.y >= g.limit - 1e-3, "never past the limit");
    let hosted = f.hosted.unwrap();
    assert!(hosted.y >= f.clip.y && hosted.y + hosted.height <= f.clip.y + f.clip.height + 1e-3);
}

#[test]
fn the_dp2_report_of_consigne_12_has_no_conflict() {
    // APPSTACK-SPACE-01: the receipts read on DP-2 (portrait 1080×1920):
    // the search field, the grid, and the modules folded around the field
    // (Settings before it, the microphone after it, row shift −169).
    let parts = vec![
        ("search".to_owned(), Rect::new(379.0, 1852.0, 386.0, 48.0)),
        ("grid".to_owned(), Rect::new(199.0, 1342.0, 616.0, 460.0)),
        (
            "module:gnosix.settings".to_owned(),
            Rect::new(323.0, 1852.0, 48.0, 48.0),
        ),
        (
            "module:gnosix.dictation".to_owned(),
            Rect::new(773.0, 1852.0, 48.0, 48.0),
        ),
    ];
    let (overlaps, outside) = layout_conflicts(&parts, (1080.0, 1920.0));
    assert!(overlaps.is_empty(), "{overlaps:?}");
    assert!(outside.is_empty(), "{outside:?}");
}

// APPSTACK-UX-02 (01C): the modes proposed on `@`.

fn browse_rows() -> Vec<AppRow> {
    let cats = ["Network", "Graphics", "System"];
    (0..30)
        .map(|i| categorised(&format!("a{i:02}"), &format!("A{i:02}"), &[cats[i % 3]]))
        .collect()
}

#[test]
fn typing_at_proposes_the_modes_and_hugs_the_sheet() {
    use crate::deck::stack_modes::FieldIntent;
    let mut host = rail_host(browse_rows(), true);
    host.key(StackKey::Down);
    host.key(StackKey::Down);
    let current = host.current_index();
    let before = host.frame().unwrap();
    assert!(!before.tiles.is_empty());
    host.set_rows(browse_rows(), "@");
    settle(&mut host);
    let (modes, at) = host.proposal().expect("proposed");
    assert_eq!(modes.len(), 9);
    assert_eq!(at, 0);
    assert_eq!(host.keys(), StackKeys::Modes);
    assert_eq!(host.current_index(), current, "the current tile is kept");
    assert!(matches!(host.intent(), FieldIntent::Proposing { .. }));
    let after = host.frame().unwrap();
    assert!(after.tiles.is_empty(), "the grid is hidden while proposing");
    assert!(after.rail.is_none(), "the rail is hidden while proposing");
    let sheet = after.proposal.as_ref().unwrap().sheet;
    let chrome = 2.0 * PANEL_PAD + HEADER_H + HEADER_GAP + FIELD_H + FIELD_GAP;
    assert!((after.envelope.width - (SEARCH_MIN + 2.0 * PANEL_PAD)).abs() < 0.5);
    assert!((after.envelope.height - (chrome + sheet.height)).abs() < 0.5);
    assert!(after.envelope.width < before.envelope.width);
}

#[test]
fn a_letter_filters_and_enter_writes_the_prefix() {
    use crate::deck::stack_modes::{FieldEdit, FieldIntent, ModeVia, apply};
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@c");
    let (modes, _) = host.proposal().unwrap();
    assert_eq!(
        modes,
        [
            ApplicationSearchMode::Categories,
            ApplicationSearchMode::Exec
        ]
    );
    let out = host.key(StackKey::Enter);
    let edit = out.edit.expect("a mode chosen");
    assert_eq!(
        edit,
        (
            FieldEdit::Mode(ApplicationSearchMode::Categories),
            ModeVia::Enter
        )
    );
    assert_eq!(apply("@c", edit.0), "@c ");
    host.set_rows(browse_rows(), "@c ");
    assert!(host.proposal().is_none());
    assert_eq!(host.keys(), StackKeys::Grid);
    assert!(
        matches!(host.intent(), FieldIntent::Search(q) if q.mode == ApplicationSearchMode::Categories)
    );
}

#[test]
fn up_down_move_in_the_proposal_and_tab_chooses() {
    use crate::deck::stack_modes::{FieldEdit, ModeVia};
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@");
    host.key(StackKey::Down);
    host.key(StackKey::Down);
    assert_eq!(host.proposal().unwrap().1, 2);
    assert_eq!(
        host.key(StackKey::Tab).edit,
        Some((
            FieldEdit::Mode(ApplicationSearchMode::Keywords),
            ModeVia::Tab
        ))
    );
    host.key(StackKey::PageDown);
    assert_eq!(host.proposal().unwrap().1, 8);
    host.key(StackKey::PageUp);
    assert_eq!(host.proposal().unwrap().1, 0);
    let out = host.key(StackKey::BackTab);
    assert!(out.consumed && !out.changed && out.edit.is_none());
}

#[test]
fn escape_drops_the_token_then_closes() {
    use crate::deck::stack_modes::{FieldEdit, FieldIntent, ModeVia};
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@c");
    let out = host.key(StackKey::Escape);
    assert_eq!(out.edit, Some((FieldEdit::DropToken, ModeVia::Escape)));
    assert!(host.is_open());
    host.set_rows(browse_rows(), "");
    assert_eq!(host.intent(), &FieldIntent::Browse);
    assert!(host.key(StackKey::Escape).closed);
}

#[test]
fn an_unknown_token_proposes_nothing_and_refuses_enter() {
    use crate::deck::stack_modes::ModeRefusal;
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@zz");
    settle(&mut host);
    let f = host.frame().unwrap();
    let sheet = f.proposal.expect("the sheet stands");
    assert!(sheet.rows.is_empty() && sheet.unknown.is_some());
    for key in [StackKey::Enter, StackKey::Tab] {
        let out = host.key(key);
        assert_eq!(out.refused, Some(ModeRefusal::UnknownMode));
        assert!(out.edit.is_none() && out.launch.is_none());
    }
}

#[test]
fn an_unknown_mode_searches_nothing() {
    use crate::deck::stack_content::StackEmpty;
    use crate::deck::stack_modes::FieldIntent;
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(Vec::new(), "@zz fire");
    settle(&mut host);
    assert_eq!(host.intent(), &FieldIntent::UnknownMode);
    assert!(host.key(StackKey::Enter).launch.is_none());
    let f = host.frame().unwrap();
    assert_eq!(f.empty, Some(StackEmpty::UnknownMode));
    let rail = f.rail.unwrap();
    assert!(rail.entries.iter().all(|e| e.count.is_none()));
    assert!(rail.entries.iter().skip(1).all(|e| !e.enabled));
}

#[test]
fn the_proposal_stands_by_the_field_in_the_grid_column() {
    for grows_up in [true, false] {
        let mut host = rail_host(browse_rows(), grows_up);
        let grid_before = host.frame().unwrap().grid;
        host.set_rows(browse_rows(), "@");
        settle(&mut host);
        let f = host.frame().unwrap();
        let sheet = f.proposal.as_ref().unwrap().sheet;
        let _ = grid_before;
        let content_x = f.envelope.x + PANEL_PAD;
        let content_w = f.envelope.width - 2.0 * PANEL_PAD;
        assert!((sheet.x - content_x).abs() < 0.5);
        assert!((sheet.width - content_w).abs() < 0.5);
        assert!(
            sheet.y >= f.control.y + f.control.height - 0.5,
            "below the field"
        );
        assert!(sheet.y + sheet.height <= f.envelope.y + f.envelope.height + 0.5);
        let parts = vec![
            ("search".to_owned(), f.control),
            ("modes".to_owned(), sheet),
        ];
        let (overlaps, _) = layout_conflicts(&parts, VIEWPORT);
        assert!(overlaps.is_empty(), "grows_up={grows_up}: {overlaps:?}");
    }
}

#[test]
fn the_proposal_replaces_the_grid_while_it_stands() {
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@");
    settle(&mut host);
    let f = host.frame().unwrap();
    let sheet = f.proposal.unwrap().sheet;
    assert!(f.tiles.is_empty() && f.rail.is_none() && f.empty.is_none());
    // A press on the sheet chooses no grid tile.
    let x = sheet.x + sheet.width / 2.0;
    let y = sheet.y + sheet.height - 2.0;
    host.pointer_down(x, y);
    let out = host.pointer_up(x, y);
    assert!(out.launch.is_none());
    // Clearing the field brings the grid back at its wide envelope.
    host.set_rows(browse_rows(), "");
    settle(&mut host);
    let back = host.frame().unwrap();
    assert!(!back.tiles.is_empty() && back.rail.is_some());
    assert!(back.envelope.width > f.envelope.width);
}

#[test]
fn a_click_on_a_mode_writes_it_and_a_slip_does_not() {
    use crate::deck::stack_modes::{FieldEdit, ModeVia};
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@");
    settle(&mut host);
    let rows = host.frame().unwrap().proposal.unwrap().rows;
    let keywords = rows[2].rect;
    let (x, y) = (keywords.x + 4.0, keywords.y + 4.0);
    assert!(host.pointer_down(x, y).consumed);
    assert_eq!(
        host.pointer_up(x, y).edit,
        Some((
            FieldEdit::Mode(ApplicationSearchMode::Keywords),
            ModeVia::Pointer
        ))
    );
    host.pointer_down(x, y);
    let other = rows[4].rect;
    assert!(host.pointer_up(other.x + 4.0, other.y + 4.0).edit.is_none());
    // Hovering a row makes it current; the cursor shows a press.
    host.pointer_moved(other.x + 4.0, other.y + 4.0);
    assert_eq!(host.proposal().unwrap().1, 4);
    assert_eq!(
        host.affordance_at(other.x + 4.0, other.y + 4.0),
        Some(crate::cursor::Affordance::Press)
    );
}

#[test]
fn the_proposal_panel_hugs_the_sheet_and_restores_the_grid() {
    let chrome = 2.0 * PANEL_PAD + HEADER_H + HEADER_GAP + FIELD_H + FIELD_GAP;
    let sheet_h = 9.0 * MODE_ROW + 8.0 * MODE_GAP;
    for (original, mut host) in [
        (Vec::new(), rail_host(Vec::new(), true)),
        (browse_rows(), rail_host(browse_rows(), true)),
    ] {
        let before = host.frame().unwrap().envelope;
        host.set_rows(browse_rows(), "@");
        settle(&mut host);
        let f = host.frame().unwrap();
        let sheet = f.proposal.as_ref().unwrap().sheet;
        assert!((sheet.height - sheet_h).abs() < 0.5);
        assert!((sheet.width - (SEARCH_MIN)).abs() < 0.5);
        assert!((f.envelope.width - (SEARCH_MIN + 2.0 * PANEL_PAD)).abs() < 0.5);
        assert!((f.envelope.height - (chrome + sheet_h)).abs() < 0.5);
        // The rows fill the sheet edge to edge, 2 px apart.
        let rows = &f.proposal.as_ref().unwrap().rows;
        assert_eq!(rows.len(), 9);
        assert!((rows[0].rect.x - sheet.x).abs() < 0.5);
        assert!((rows[0].rect.width - sheet.width).abs() < 0.5);
        assert!((rows[0].rect.y - sheet.y).abs() < 0.5);
        for pair in rows.windows(2) {
            assert!((pair[1].rect.y - (pair[0].rect.y + MODE_ROW + MODE_GAP)).abs() < 0.5);
        }
        host.set_rows(original, "");
        settle(&mut host);
        let back = host.frame().unwrap().envelope;
        assert!((back.width - before.width).abs() < 0.5);
        assert!((back.height - before.height).abs() < 0.5);
    }
}

#[test]
fn a_switch_to_settings_drops_the_proposal() {
    use crate::deck::stack_modes::FieldIntent;
    let mut host = rail_host(browse_rows(), true);
    host.set_rows(browse_rows(), "@");
    let out = host.show(PanelContent::Hosted {
        width: 600.0,
        height: 400.0,
    });
    assert!(out.closed && host.proposal().is_none());
    host.show(PanelContent::AppStack);
    assert_eq!(host.intent(), &FieldIntent::Browse);
    assert!(host.proposal().is_none());
}

#[test]
fn conflicts_name_both_parts_and_what_leaves_the_output() {
    let parts = vec![
        ("search".to_owned(), Rect::new(100.0, 100.0, 200.0, 48.0)),
        ("dictation".to_owned(), Rect::new(280.0, 90.0, 48.0, 48.0)),
        ("grid".to_owned(), Rect::new(100.0, -40.0, 300.0, 100.0)),
        // Touching edges is not an overlap.
        ("card:0".to_owned(), Rect::new(52.0, 100.0, 48.0, 48.0)),
    ];
    let (overlaps, outside) = layout_conflicts(&parts, (1080.0, 1920.0));
    assert_eq!(overlaps.len(), 1);
    assert_eq!(
        (overlaps[0].0.as_str(), overlaps[0].1.as_str()),
        ("search", "dictation")
    );
    assert_eq!(overlaps[0].2, Rect::new(280.0, 100.0, 20.0, 38.0));
    assert_eq!(outside, vec!["grid".to_owned()]);
}

#[test]
fn late_frames_never_make_the_open_appstack_swing() {
    // MOTION-STABLE-01 / APPSTACK-SPACE-01: on DP-2 the frames came 50 ms
    // and more apart. Once the AppStack is open its height follows its
    // content; when that target changed (new rows, a new geometry) the
    // height's spring diverged in one step and the envelope swung between
    // the Deck's row and twice its height. With frames up to 100 ms apart
    // it now goes to its new height without passing it, and stays.
    for gap in [16_u64, 50, 70, 100] {
        let mut host = open_host(1, true);
        let mut t = Instant::now();
        host.tick(t, false);
        let before = host.frame().expect("open").envelope.height;
        host.set_rows(rows(30), "");
        let mut heights = Vec::new();
        loop {
            t += Duration::from_millis(gap);
            let moving = host.tick(t, false);
            heights.push(host.frame().expect("open").envelope.height);
            if !moving {
                break;
            }
            assert!(heights.len() < 400, "gap={gap}: never settles");
        }
        let settled = *heights.last().unwrap();
        assert!(
            settled > before + 100.0,
            "gap={gap}: it grew ({before} → {settled})"
        );
        assert!(
            heights
                .iter()
                .all(|h| *h >= before - 1.0 && *h <= settled + 1.0),
            "gap={gap}: swung outside {before}..{settled}: {heights:?}"
        );
        for _ in 0..20 {
            t += Duration::from_millis(gap);
            host.tick(t, false);
        }
        assert_eq!(host.frame().expect("open").envelope.height, settled);
    }
}
#[test]
fn the_jokers_scope_is_selectable_and_says_no_macro() {
    use crate::deck::stack_content::{StackEmpty, StackTab};
    let mut host = rail_host(four_categories(), true);
    assert!(host.select_tab(StackTab::Jokers));
    settle(&mut host);
    assert_eq!(host.tab(), StackTab::Jokers);
    let f = host.frame().unwrap();
    assert_eq!(f.empty, Some(StackEmpty::NoMacros));
    assert!(f.tiles.is_empty());
    let rail = f.rail.unwrap();
    assert_eq!(rail.entries.last().unwrap().scope, StackTab::Jokers);
    assert!(rail.entries.last().unwrap().current);
}

fn joker_row(id: &'static str, name: &str) -> AppRow {
    let mut r = row(&id.replace('.', "-"), name);
    r.joker = Some(id);
    r.pinned = true;
    r
}

#[test]
fn the_jokers_tab_lists_the_macros_and_enter_runs_one() {
    use crate::deck::stack_content::StackTab;
    let mut rows = four_categories();
    rows.push(joker_row("macro.focus-mode", "Focus mode"));
    rows.push(joker_row("macro.morning", "Morning"));
    let mut host = rail_host(rows, true);
    assert!(host.select_tab(StackTab::Jokers));
    settle(&mut host);
    let f = host.frame().unwrap();
    assert!(f.empty.is_none());
    let names: Vec<_> = f.tiles.iter().map(|t| t.row.name.as_str()).collect();
    assert_eq!(names, ["Focus mode", "Morning"]);
    assert!(f.tiles.iter().all(|t| t.row.joker.is_some()));
    assert!(
        f.headings.is_empty(),
        "the Jokers rubric has no letter headings"
    );
    let out = host.key(StackKey::Enter);
    assert_eq!(out.macro_run, Some("macro.focus-mode"));
    assert!(out.launch.is_none());
}
