//! The Deck's model, tested directly with an in-memory catalog.

use super::*;
use crate::product_runtime::ProductRuntime;
use gnos_ux_product_intent::ObservedSurfaceReference;
use gnosix_application_catalog::{
    ApplicationCatalog, ApplicationCatalogRoots, DesktopEnvironment, LocalePreferences,
};
use gnosix_desktop_model::{DesktopContextGeneration, SurfaceFocus, SurfaceId, SurfaceVisibility};
use std::sync::Arc;

fn catalog(id: &str) -> (ApplicationCatalog, Vec<ProductInstalledApplicationContent>) {
    let root = std::env::temp_dir().join(format!("gnosix-deck-{id}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for (file, name, extra) in [
        ("alpha-notes.desktop", "Alpha Notes", "Icon=notes\n"),
        (
            "beta-paint.desktop",
            "Beta Paint",
            "StartupWMClass=BetaPaintWindow\n",
        ),
        ("gamma-term.desktop", "Gamma Terminal", ""),
    ] {
        std::fs::write(
            root.join(file),
            format!("[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/true\n{extra}"),
        )
        .unwrap();
    }
    let catalog = ApplicationCatalog::discover(
        &ApplicationCatalogRoots::from_application_dirs(vec![root]),
        &LocalePreferences::neutral(),
        DesktopEnvironment::from_names(["GNOSIX".to_owned()]),
    );
    let mut runtime = ProductRuntime::default();
    runtime.set_application_catalog(Arc::new(catalog.clone()));
    (catalog, runtime.installed_applications())
}

fn window(byte: u8, class: &str) -> ProductApplicationContent {
    ProductApplicationContent {
        bounds: None,
        reference: ObservedSurfaceReference::new(
            SurfaceId::from_bytes([byte; 16]),
            DesktopContextGeneration(1),
        ),
        workspace: None,
        title: format!("{class} window"),
        class: class.to_owned(),
        initial_class: class.to_owned(),
        tags: Vec::new(),
        process_id: 1000 + u32::from(byte),
        xwayland: false,
        visibility: SurfaceVisibility::Visible,
        focus: SurfaceFocus::Unfocused,
    }
}

#[test]
fn open_windows_never_make_deck_cards_and_only_join_their_pinned_card() {
    let (catalog, installed) = catalog("order");
    let resolve = |class: &str| crate::reference_bar::resolve_window_entry(&catalog, class);
    let pins = vec![
        "gamma-term.desktop".to_owned(),
        "missing.desktop".to_owned(),
        "alpha-notes.desktop".to_owned(),
    ];
    let windows = vec![
        window(1, "BetaPaintWindow"),
        window(2, "gamma-term"),
        window(3, "unknown-tool"),
        window(4, "BetaPaintWindow"),
    ];
    let cards = deck_cards(&pins, &installed, &windows, resolve, |w| {
        w.reference == windows[3].reference
    });
    let keys: Vec<&str> = cards.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(
        keys,
        ["gamma-term.desktop", "alpha-notes.desktop"],
        "ADR-029: only pinned hand cards; open windows never add cards"
    );
    assert!(
        cards[0].pinned && cards[0].running(),
        "a pinned card still sees its running window"
    );
    assert!(cards[1].pinned && !cards[1].running());
    assert_eq!(cards[1].icon.as_deref(), Some("notes"));
    // BetaPaint and unknown-tool are open but not in the hand: they are
    // previewed in the workspace manager, not on the Deck.
    assert!(
        cards
            .iter()
            .all(|c| c.key != "beta-paint.desktop" && !c.key.starts_with("class:"))
    );
}

#[test]
fn ignored_tags_never_make_an_appcard() {
    let (_, installed) = catalog("tags");
    let mut popup = window(9, "popup");
    popup.tags = vec!["xwl_popup".to_owned()];
    assert!(deck_cards(&[], &installed, &[popup], |_| None, |_| false).is_empty());
}

#[test]
fn the_layout_ends_the_hand_with_a_separator_then_the_modules() {
    use modules::DeckModuleId::{AppStack, Dictation, Settings};
    let (_, installed) = catalog("layout");
    let pins = vec!["alpha-notes.desktop".to_owned()];
    let cards = deck_cards(&pins, &installed, &[window(1, "x")], |_| None, |_| false);
    let layout = deck_layout(&cards, 100.0, 700.0);
    assert_eq!(
        layout.cards.len(),
        1,
        "ADR-029: no running card on the Deck"
    );
    assert_eq!(layout.separators.len(), 1, "hand | modules");
    assert_eq!(layout.cards[0].x, 100.0 + PAD);
    assert!(layout.separators[0].x > layout.cards[0].x + CARD);
    // DECK-MOD-01 / ADR-018: the default row of modules follows the
    // appcards, each a token of the appcards' size, overlapped by 42 % at
    // rest (`tok_stack`).
    let order: Vec<_> = layout.modules.iter().map(|(m, _)| *m).collect();
    assert_eq!(order, vec![Dictation, Settings, AppStack]);
    let overlap = -TOKEN * 0.42;
    let mut previous_end = layout.separators[0].x + SEPARATOR + GAP;
    let module_y = layout.cards[0].y + CARD_HEIGHT - TOKEN;
    for (index, (_, card)) in layout.modules.iter().enumerate() {
        assert_eq!((card.width, card.height), (TOKEN, TOKEN));
        assert_eq!(card.y, module_y, "tokens sit at the row's bottom");
        if index > 0 {
            previous_end += overlap;
        }
        assert!((card.x - previous_end).abs() < 1e-3);
        previous_end = card.x + TOKEN;
    }
    assert_eq!(layout.module(AppStack), Some(layout.control));
    assert_eq!(
        layout.control.x + TOKEN + PAD,
        layout.deck.x + layout.deck.width,
        "the Deck ends one pad after its last module"
    );
    assert_eq!(layout.deck.height, HEIGHT);
    // No cards: the modules alone, no separator.
    let alone = deck_layout(&[], 0.0, 0.0);
    assert!(alone.separators.is_empty());
    assert_eq!(alone.deck.width, 2.0 * PAD + 3.0 * TOKEN + 2.0 * overlap);
}

#[test]
fn the_row_follows_the_pinned_modules_and_their_order() {
    use modules::DeckModuleId::{AppStack, Dictation, Settings};
    // The microphone unpinned, the AppStack moved before Settings.
    let spacing = DeckSpacing {
        modules: Some(vec![AppStack, Settings]),
        ..Default::default()
    };
    let layout = deck_layout_spaced(&[], &spacing, 0.0, 0.0);
    let order: Vec<_> = layout.modules.iter().map(|(m, _)| *m).collect();
    assert_eq!(order, vec![AppStack, Settings]);
    assert_eq!(layout.module(Dictation), None);
    assert_eq!(layout.control.x, PAD, "the AppStack's card comes first");
    assert_eq!(layout.deck.width, 2.0 * PAD + 2.0 * TOKEN - TOKEN * 0.42);
}

#[test]
fn pins_round_trip_and_a_malformed_file_is_refused() {
    let dir = std::env::temp_dir().join(format!("gnosix-deck-pins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("gnosix/deck.json");
    assert_eq!(
        DeckPins::load(&path).unwrap(),
        DeckPins::default(),
        "missing = none"
    );
    let pins = DeckPins {
        pinned: vec!["a.desktop".into(), "b.desktop".into()],
        modules: modules::DeckModules::default()
            .unpin(modules::DeckModuleId::Dictation)
            .unwrap(),
    };
    pins.save(&path).unwrap();
    assert_eq!(DeckPins::load(&path).unwrap(), pins);
    // A store written before modules existed: its pins, the default row.
    std::fs::write(
        &path,
        "{\"schema\":\"gnosix.deck.v1\",\"pinned\":[\"a.desktop\"]}",
    )
    .unwrap();
    let old = DeckPins::load(&path).unwrap();
    assert_eq!(old.pinned, vec!["a.desktop".to_owned()]);
    assert_eq!(old.modules, modules::DeckModules::default());
    std::fs::write(&path, "{\"schema\":\"other\",\"pinned\":[]}").unwrap();
    assert!(DeckPins::load(&path).is_err());
    std::fs::write(
        &path,
        "{\"schema\":\"gnosix.deck.v1\",\"pinned\":[],\"modules\":\"x\"}",
    )
    .unwrap();
    assert!(
        DeckPins::load(&path).is_err(),
        "malformed modules are refused"
    );
}

#[test]
fn pinned_hand_order_is_never_resorted_by_open_windows() {
    let (_, installed) = catalog("observed-order");
    let pins = vec![
        "alpha-notes.desktop".to_owned(),
        "gamma-term.desktop".to_owned(),
    ];
    let cards = deck_cards(
        &pins,
        &installed,
        &[window(1, "beta-paint")],
        |_| None,
        |_| false,
    );
    let keys: Vec<&str> = cards.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["alpha-notes.desktop", "gamma-term.desktop"]);
    let mut seen = Vec::new();
    let mut again = cards.clone();
    keep_observed_order(&mut again, &mut seen);
    let again_keys: Vec<&str> = again.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(again_keys, keys);
}

fn installed_with(
    id: &str,
    entries: &[(&str, &str, &str)],
) -> Vec<ProductInstalledApplicationContent> {
    let root =
        std::env::temp_dir().join(format!("gnosix-deck-defaults-{id}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for (file, name, categories) in entries {
        std::fs::write(
            root.join(file),
            format!(
                "[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/true\nCategories={categories}\n"
            ),
        )
        .unwrap();
    }
    let catalog = ApplicationCatalog::discover(
        &ApplicationCatalogRoots::from_application_dirs(vec![root]),
        &LocalePreferences::neutral(),
        DesktopEnvironment::from_names(["GNOSIX".to_owned()]),
    );
    let mut runtime = ProductRuntime::default();
    runtime.set_application_catalog(Arc::new(catalog));
    runtime.installed_applications()
}

#[test]
fn default_cards_follow_the_mockup_roles_in_order() {
    let installed = installed_with(
        "roles",
        &[
            ("browser.desktop", "Browser", "Network;WebBrowser;"),
            ("chat.desktop", "Chat", "Network;Chat;InstantMessaging;"),
            ("player.desktop", "Player", "AudioVideo;Player;"),
            ("audio.desktop", "Audio", "AudioVideo;AudioPlayer;"),
            ("editor.desktop", "Editor", "Utility;TextEditor;"),
            ("files.desktop", "Files", "System;FileManager;"),
            ("notes.desktop", "Notes", "Office;"),
            ("terminal.desktop", "Terminal", "System;TerminalEmulator;"),
        ],
    );
    assert_eq!(
        default_pins(&installed),
        [
            "files.desktop",
            "terminal.desktop",
            "editor.desktop",
            "browser.desktop",
            "audio.desktop",
            "chat.desktop",
            "joker:macro.focus-mode"
        ]
    );
}

#[test]
fn default_cards_fall_back_to_the_generic_player_and_never_repeat_an_app() {
    let installed = installed_with(
        "fallback",
        &[
            (
                "all.desktop",
                "All",
                "TextEditor;WebBrowser;AudioVideo;Player;",
            ),
            ("chat.desktop", "Chat", "Network;Chat;"),
        ],
    );
    assert_eq!(
        default_pins(&installed),
        ["all.desktop", "chat.desktop", "joker:macro.focus-mode"],
        "one app fills several roles once; Player covers music; the Joker closes the hand"
    );
    assert_eq!(
        default_pins(&installed_with(
            "none",
            &[("game.desktop", "Game", "Game;")]
        )),
        ["joker:macro.focus-mode"],
        "even an empty catalogue keeps the mockup's Joker"
    );
}

#[test]
fn deck_look_maps_card_forms_sizes_module_cards_and_fan() {
    use crate::surface_prefs::{CardForm, DeckLookPrefs, ModuleForm, SurfacePrefs};
    let mut prefs = SurfacePrefs::default();
    let look = look_for(&prefs);
    assert_eq!((look.card_w, look.card_h), (48.0, 67.0));
    assert_eq!(
        (look.module_w, look.module_h, look.module_cards),
        (32.0, 32.0, false)
    );
    assert!(!look.fan);
    assert!((look.fan_arc - 0.6).abs() < 1e-6);
    assert_eq!((look.fan_rot, look.fan_lift), (9.0, 12.0));
    assert!(look.card_tab);
    assert_eq!(look.tab_h, 26.0);

    prefs.deck_look = DeckLookPrefs {
        card_form: CardForm::Tile,
        card_size_px: 60,
        ..prefs.deck_look.clone()
    };
    let tile = look_for(&prefs);
    assert_eq!((tile.card_w, tile.card_h), (60.0, 60.0));
    assert_eq!((tile.module_w, tile.module_h), (40.0, 40.0));
    assert!(!tile.module_cards);

    prefs.deck_look = DeckLookPrefs {
        card_form: CardForm::Tarot,
        card_face: crate::surface_prefs::CardFace::Dark,
        card_size_px: 58,
        composition: crate::surface_prefs::DeckComposition::Fan,
        module_form: ModuleForm::Cards,
        module_scale_bp: 80,
        card_tab: false,
        tab_height_px: 32,
        ..prefs.deck_look.clone()
    };
    let tarot = look_for(&prefs);
    assert_eq!((tarot.card_w, tarot.card_h), (58.0, 102.0));
    assert!(tarot.module_cards);
    assert_eq!((tarot.module_w, tarot.module_h), (58.0, 102.0));
    assert!(tarot.fan);
    assert!(!tarot.card_tab);
    assert_eq!(tarot.tab_h, 32.0);

    prefs.deck_look = DeckLookPrefs {
        card_form: CardForm::Playing,
        card_size_px: 36,
        module_form: ModuleForm::Tokens,
        ..prefs.deck_look.clone()
    };
    let small = look_for(&prefs);
    assert_eq!((small.card_w, small.card_h), (36.0, 50.0));
    assert_eq!(
        small.module_w, 32.0,
        "tokens never go under the 32 px target"
    );
}

#[test]
fn deck_layout_uses_the_look_for_cards_and_module_cards() {
    use crate::surface_prefs::{CardForm, DeckLookPrefs, ModuleForm, SurfacePrefs};
    let cards = vec![
        DeckCard {
            key: "a.desktop".to_owned(),
            entry: None,
            name: "A".to_owned(),
            icon: None,
            pinned: true,
            windows: Vec::new(),
            focused: false,
            suit: "♣",
        },
        DeckCard {
            key: "b.desktop".to_owned(),
            entry: None,
            name: "B".to_owned(),
            icon: None,
            pinned: true,
            windows: Vec::new(),
            focused: false,
            suit: "♦",
        },
    ];
    let mut prefs = SurfacePrefs::default();
    prefs.deck_look = DeckLookPrefs {
        card_form: CardForm::Tarot,
        card_size_px: 48,
        module_form: ModuleForm::Cards,
        ..prefs.deck_look.clone()
    };
    let look = look_for(&prefs);
    let spacing = DeckSpacing {
        modules: Some(vec![
            modules::DeckModuleId::Dictation,
            modules::DeckModuleId::AppStack,
        ]),
        ..DeckSpacing::default()
    };
    let layout = deck_layout_spaced_with_look(&cards, &spacing, 10.0, 20.0, &look);
    for card in &layout.cards {
        assert_eq!((card.width, card.height), (48.0, 84.0));
    }
    assert_eq!(layout.deck.height, 84.0 + 2.0 * pad());
    let dictation = layout.module(modules::DeckModuleId::Dictation).unwrap();
    let appstack = layout.module(modules::DeckModuleId::AppStack).unwrap();
    assert_eq!((dictation.width, dictation.height), (48.0, 84.0));
    assert_eq!((appstack.width, appstack.height), (48.0, 84.0));
    assert_eq!(dictation.y, 20.0 + pad());
    assert_eq!(layout.control, appstack);
}

#[test]
fn suits_follow_the_four_mockup_categories() {
    let cat = |c: &str| suit_for_categories(&[c.to_owned()]);
    assert_eq!(cat("Network"), "♦");
    assert_eq!(cat("Development"), "♠");
    assert_eq!(cat("AudioVideo"), "♥");
    assert_eq!(cat("Office"), "♣");
}

#[test]
fn module_forms_menu_and_context_choose_the_token_row() {
    use crate::surface_prefs::{DeckGroups, ModuleForm, SurfacePrefs};
    let mut prefs = SurfacePrefs::default();
    let look = look_for(&prefs);
    assert!(!look.module_menu && !look.module_cards);
    assert!(look.tok_stack);
    assert_eq!(look.deck_groups, DeckGroups::Space);

    prefs.deck_look.module_form = ModuleForm::Menu;
    let look = look_for(&prefs);
    assert!(look.module_menu && !look.module_cards);
    assert_eq!((look.module_w, look.module_h), (32.0, 32.0));
    let spacing = DeckSpacing {
        modules: Some(vec![
            modules::DeckModuleId::Dictation,
            modules::DeckModuleId::Settings,
            modules::DeckModuleId::AppStack,
        ]),
        ..DeckSpacing::default()
    };
    let layout = deck_layout_spaced_with_look(&[], &spacing, 0.0, 0.0, &look);
    assert!(layout.modules.is_empty());
    let menu = layout.menu.expect("one Modules token");
    assert_eq!((menu.width, menu.height), (32.0, 32.0));
    assert_eq!(menu.x, PAD);
    assert_eq!(layout.deck.width, 2.0 * PAD + 32.0);

    prefs.deck_look.module_form = ModuleForm::Context;
    prefs.deck_look.ctx_share_bp = 55;
    let menu = look_for_context(&prefs, 5, 300.0);
    assert!(menu.module_menu, "the hand takes 290 px of the 300 px band");
    let tokens = look_for_context(&prefs, 2, 300.0);
    assert!(!tokens.module_menu && !tokens.module_cards);
    prefs.deck_look.ctx_share_bp = 30;
    let tokens = look_for_context(&prefs, 1, 300.0);
    assert!(!tokens.module_menu, "1 card is under 30 % of the band");
}

#[test]
fn token_stacking_and_group_gaps_follow_the_look() {
    use crate::surface_prefs::{DeckGroups, ModuleForm, SurfacePrefs};
    let mut prefs = SurfacePrefs::default();
    let cards = vec![DeckCard {
        key: "a.desktop".to_owned(),
        entry: None,
        name: "A".to_owned(),
        icon: None,
        pinned: true,
        windows: Vec::new(),
        focused: false,
        suit: "♣",
    }];
    let spacing = DeckSpacing {
        modules: Some(vec![
            modules::DeckModuleId::Settings,
            modules::DeckModuleId::AppStack,
        ]),
        ..DeckSpacing::default()
    };
    let spaced = look_for(&SurfacePrefs::default());
    let layout = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &spaced);
    assert_eq!(layout.modules.len(), 2);
    let gap_between = layout.modules[1].1.x - (layout.modules[0].1.x + TOKEN);
    assert!((gap_between + TOKEN * 0.42).abs() < 1e-3);

    let mut spread = spaced;
    spread.module_spread = 1.0;
    let layout = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &spread);
    let gap = layout.modules[1].1.x - (layout.modules[0].1.x + TOKEN);
    assert!(
        (gap - GAP * 0.75).abs() < 1e-3,
        "an open surface spreads the tokens"
    );

    prefs.deck_look.tok_stack = false;
    let unstacked = look_for(&prefs);
    let layout = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &unstacked);
    let gap = layout.modules[1].1.x - (layout.modules[0].1.x + TOKEN);
    assert!((gap - GAP).abs() < 1e-3);

    prefs.deck_look.module_form = ModuleForm::Tokens;
    prefs.deck_look.deck_groups = DeckGroups::Space;
    let space = look_for(&prefs);
    let l_space = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &space);
    prefs.deck_look.deck_groups = DeckGroups::Groove;
    let groove = look_for(&prefs);
    let l_groove = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &groove);
    assert!(
        l_groove.modules[0].1.x > l_space.modules[0].1.x + 5.0,
        "the groove widens the gap between the hand and the modules"
    );
    assert!(groove.group_groove_gap > groove.group_space_gap);
}

#[test]
fn the_held_card_keeps_the_decks_form_and_face() {
    use crate::surface_prefs::{CardFace, CardForm};
    let playing = held_card(CardForm::Playing, CardFace::Ivory, 48.0, 67.0);
    assert_eq!((playing.width, playing.height), (48.0, 67.0));
    assert_eq!(playing.radius, 5.0);
    assert!((playing.pip - 46.0 * 0.52).abs() < 1e-4);
    assert_eq!(playing.pip_lift, 0.0);
    assert!(!playing.dark && playing.corners);

    let tile = held_card(CardForm::Tile, CardFace::Ivory, 48.0, 48.0);
    assert_eq!(tile.radius, 12.0);
    assert!(tile.tile && tile.dark && !tile.corners);
    assert!((tile.pip - 46.0 * 0.64).abs() < 1e-4);

    let tarot = held_card(CardForm::Tarot, CardFace::Dark, 48.0, 84.0);
    assert_eq!(tarot.pip_lift, 8.0);
    assert!(tarot.dark && tarot.corners && !tarot.tile);
}

#[test]
fn the_spread_approaches_exponentially_and_blends_the_token_gap() {
    use crate::deck::{SPREAD_TAU_MS, spread_approach};
    use crate::surface_prefs::SurfacePrefs;
    // One time constant leaves ~e^-1 of the distance.
    let one = spread_approach(0.0, 1.0, SPREAD_TAU_MS / 1000.0, 1.0, false);
    assert!((one - (1.0 - (-1.0_f32).exp())).abs() < 1e-5, "{one}");
    // Frame-rate independent: two half steps equal one whole step.
    let half = SPREAD_TAU_MS / 2000.0;
    let a = spread_approach(
        spread_approach(0.2, 1.0, half, 1.0, false),
        1.0,
        half,
        1.0,
        false,
    );
    let b = spread_approach(0.2, 1.0, 2.0 * half, 1.0, false);
    assert!((a - b).abs() < 1e-5, "{a} vs {b}");
    // Faster tempo approaches sooner; reduced motion snaps at once.
    let fast = spread_approach(0.0, 1.0, 0.07, 2.0, false);
    let slow = spread_approach(0.0, 1.0, 0.07, 1.0, false);
    assert!(fast > slow);
    assert_eq!(spread_approach(0.0, 1.0, 0.0, 1.0, true), 1.0);
    // The token gap follows the same blend.
    let cards = vec![DeckCard {
        key: "a.desktop".to_owned(),
        entry: None,
        name: "A".to_owned(),
        icon: None,
        pinned: true,
        windows: Vec::new(),
        focused: false,
        suit: "♣",
    }];
    let spacing = DeckSpacing {
        modules: Some(vec![
            modules::DeckModuleId::Settings,
            modules::DeckModuleId::AppStack,
        ]),
        ..DeckSpacing::default()
    };
    let rest = look_for(&SurfacePrefs::default());
    let rest_layout = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &rest);
    let rest_gap = rest_layout.modules[1].1.x - (rest_layout.modules[0].1.x + TOKEN);
    let mut half = rest;
    half.module_spread = 0.5;
    let half_layout = deck_layout_spaced_with_look(&cards, &spacing, 0.0, 0.0, &half);
    let half_gap = half_layout.modules[1].1.x - (half_layout.modules[0].1.x + TOKEN);
    let open = GAP * 0.75;
    assert!(
        (half_gap - (rest_gap + open) / 2.0).abs() < 1e-3,
        "{half_gap}"
    );
}

#[test]
fn default_roles_cover_file_tools_and_mockup_names_without_categories() {
    let installed = installed_with(
        "aliases",
        &[
            ("org.gnome.Nautilus.desktop", "Files", "System;FileTools;"),
            ("kitty.desktop", "Kitty", ""),
            ("org.gnome.TextEditor.desktop", "Text Editor", ""),
            ("firefox.desktop", "Firefox", ""),
            ("spotify.desktop", "Spotify", ""),
            ("discord.desktop", "Discord", ""),
        ],
    );
    assert_eq!(
        default_pins(&installed),
        [
            "org.gnome.Nautilus.desktop",
            "kitty.desktop",
            "org.gnome.TextEditor.desktop",
            "firefox.desktop",
            "spotify.desktop",
            "discord.desktop",
            "joker:macro.focus-mode"
        ],
        "FileTools fills Files, then usual ids/names fill a role with no category"
    );
}

#[test]
fn default_roles_prefer_a_category_match_over_a_name_hint() {
    let installed = installed_with(
        "priority",
        &[
            ("code.desktop", "Code", ""),
            ("micro.desktop", "Micro", "Utility;TextEditor;"),
        ],
    );
    assert_eq!(
        default_pins(&installed),
        ["micro.desktop", "joker:macro.focus-mode"],
        "a desktop category outranks a name hint for the same role"
    );
    let hint_only = installed_with("hint-only", &[("code.desktop", "Code", "Utility;")]);
    assert_eq!(
        default_pins(&hint_only),
        ["code.desktop", "joker:macro.focus-mode"]
    );
}

#[test]
fn deck_cards_resolve_a_joker_pin_to_the_mockup_focus_macro_card() {
    let cards = deck_cards(
        &["joker:macro.focus-mode".to_owned()],
        &[],
        &[],
        |_| None,
        |_| false,
    );
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].key, "joker:macro.focus-mode");
    assert_eq!(cards[0].name, "Focus mode");
    assert_eq!(cards[0].suit, "★");
    assert!(cards[0].entry.is_none() && cards[0].pinned);
    assert_eq!(
        crate::macros::joker_macro(&cards[0].key),
        Some("macro.focus-mode")
    );
}

#[test]
fn default_roles_use_a_filesystem_tool_as_the_last_resort_for_files() {
    let installed = installed_with(
        "filesystem",
        &[
            ("gparted.desktop", "GParted", "GNOME;System;Filesystem;"),
            ("terminal.desktop", "Terminal", "System;TerminalEmulator;"),
        ],
    );
    assert_eq!(
        default_pins(&installed),
        [
            "gparted.desktop",
            "terminal.desktop",
            "joker:macro.focus-mode"
        ]
    );
}

#[test]
fn pointer_proximity_opens_the_module_tokens_progressively() {
    use crate::deck::pointer_spread_amount;
    let modules = vec![(
        modules::DeckModuleId::Settings,
        Rect::new(100.0, 100.0, 32.0, 32.0),
    )];
    assert_eq!(pointer_spread_amount((0.0, 0.0), &[]), 0.0);
    // Inside the row and within the 24 px band: fully spread.
    assert_eq!(pointer_spread_amount((110.0, 110.0), &modules), 1.0);
    assert_eq!(pointer_spread_amount((100.0 - 24.0, 110.0), &modules), 1.0);
    // Halfway through the 96 px falloff: smoothstep(0.5) = 0.5.
    let half = pointer_spread_amount((100.0 - 24.0 - 48.0, 110.0), &modules);
    assert!((half - 0.5).abs() < 1e-4, "half={half}");
    // At and beyond the falloff edge: at rest.
    assert_eq!(pointer_spread_amount((100.0 - 120.0, 110.0), &modules), 0.0);
    assert_eq!(pointer_spread_amount((100.0 - 400.0, 110.0), &modules), 0.0);
}
