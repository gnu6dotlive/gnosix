//! UXE-05B: Settings pages, derived only from what the scene observes.
//!
//! A page either shows observed state (read-only in this build), or says it
//! is under construction and names the power it is waiting for (D02). No
//! line here can change anything: writes belong to the profile authority
//! (R12) and arrive as their own slice.

use crate::bar_status_popouts::{InfoPopout, InfoRowKind};
use crate::product_preferences::{
    BarEdgePreference, EffectiveProductPreferences, ProductPreferenceProjectionState,
};
use gnos_audio::{AudioEndpointKind, AudioProviderState, AudioSnapshot};
use gnos_bluetooth::BluetoothSnapshot;
use gnos_i18n::{t, tf};
use gnos_network::NetworkSnapshot;
use gnos_power::PowerSnapshot;
use in_gnu_os_desktop_profiles::ReducedMotionPreference;
use in_gnu_os_settings_read_model::{BarModule, BarModuleLayout, BarPreferenceOverrides, DeckForm};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PageId {
    Appearance,
    WallpaperAndStyle,
    Display,
    Network,
    Bluetooth,
    Audio,
    Power,
    Updates,
    Plugins,
    Bar,
    /// DECK-01E: the Deck's wave (D09).
    Deck,
    Apps,
    Notifications,
    LanguageAndRegion,
    /// LOCK-01: the lock screen's settings.
    Lock,
    /// SET-02A: the surfaces' own settings.
    Surfaces,
    /// BEHAVIOUR-01: how the surfaces answer the pointer.
    Behaviour,
    /// DICTATION-UX-02: the dictation bubble's form.
    Dictation,
    /// ADR-001: the shell's advanced values, by group.
    Advanced,
    /// ADR-006: the compositor's window options.
    Windows,
    /// ADR-025: the declared motion contracts and the retile of a launch.
    Motion,
    /// ADR-025: the shortcut table, its signed block and its macros.
    Controls,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Appearance,
    Connectivity,
    /// Q13 (Agnosix M6, 2026-12-20): one category for the hardware — display,
    /// audio, Bluetooth, power; connectivity keeps the network alone.
    Devices,
    System,
    Shell,
    About,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => t("Appearance"),
            Self::Connectivity => t("Connectivity"),
            Self::Devices => t("Devices"),
            Self::System => t("System"),
            Self::Shell => t("Shell"),
            Self::About => t("About"),
        }
    }
}

/// Catalogue order, grouped like the reference's navigation pane (R01); Q13
/// (Agnosix M6) adds the Devices category and moves apps, notifications and
/// language to System, as the ported mockup lists them.
pub const PAGES: [(PageId, Category); 23] = [
    (PageId::Appearance, Category::Appearance),
    (PageId::WallpaperAndStyle, Category::Appearance),
    (PageId::Network, Category::Connectivity),
    (PageId::Display, Category::Devices),
    (PageId::Audio, Category::Devices),
    (PageId::Bluetooth, Category::Devices),
    (PageId::Power, Category::Devices),
    (PageId::Updates, Category::System),
    (PageId::LanguageAndRegion, Category::System),
    (PageId::Lock, Category::System),
    (PageId::Apps, Category::System),
    (PageId::Notifications, Category::System),
    (PageId::Bar, Category::Shell),
    (PageId::Deck, Category::Shell),
    (PageId::Surfaces, Category::Shell),
    (PageId::Behaviour, Category::Shell),
    (PageId::Dictation, Category::Shell),
    (PageId::Plugins, Category::Shell),
    (PageId::Advanced, Category::Shell),
    (PageId::Windows, Category::Shell),
    (PageId::Motion, Category::Shell),
    (PageId::Controls, Category::Shell),
    (PageId::About, Category::About),
];

impl PageId {
    pub fn title(self) -> &'static str {
        match self {
            Self::Appearance => t("Appearance"),
            Self::WallpaperAndStyle => t("Wallpaper and style"),
            Self::Display => t("Display"),
            Self::Network => t("Crispwork"),
            Self::Bluetooth => t("Bluetooth"),
            Self::Audio => t("Audio"),
            Self::Power => t("Power"),
            Self::Updates => t("Updates"),
            Self::Plugins => t("Extensions"),
            Self::Bar => t("Bar"),
            Self::Deck => t("Deck"),
            Self::Apps => t("Applications"),
            Self::Notifications => t("Notifications"),
            Self::LanguageAndRegion => t("Language and region"),
            Self::Lock => t("Locking"),
            Self::Surfaces => t("Surfaces"),
            Self::Behaviour => t("Behaviour"),
            Self::Dictation => t("Dictation"),
            Self::Advanced => t("Advanced"),
            Self::Windows => t("Windows"),
            Self::Motion => t("Motion"),
            Self::Controls => t("Controls"),
            Self::About => t("About"),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::WallpaperAndStyle => "wallpaper",
            Self::Display => "display",
            Self::Network => "network",
            Self::Bluetooth => "bluetooth",
            Self::Audio => "audio",
            Self::Power => "power",
            Self::Updates => "updates",
            Self::Plugins => "plugins",
            Self::Bar => "bar",
            Self::Deck => "deck",
            Self::Apps => "apps",
            Self::Notifications => "notifications",
            Self::LanguageAndRegion => "language",
            Self::Lock => "lock",
            Self::Surfaces => "surfaces",
            Self::Behaviour => "behaviour",
            Self::Dictation => "dictation",
            Self::Advanced => "advanced",
            Self::Windows => "windows",
            Self::Motion => "motion",
            Self::Controls => "controls",
            Self::About => "about",
        }
    }

    /// The Tabler glyph of the navigation row (Agnosix M6).
    pub fn icon(self) -> &'static str {
        match self {
            Self::Appearance => "palette",
            Self::WallpaperAndStyle => "photo",
            Self::Network => "wifi",
            Self::Display => "device-desktop",
            Self::Audio => "volume",
            Self::Bluetooth => "bluetooth",
            Self::Power => "battery-3",
            Self::Updates => "refresh",
            Self::LanguageAndRegion => "language",
            Self::Lock => "lock",
            Self::Apps => "grid-dots",
            Self::Notifications => "bell",
            Self::Bar => "layout-sidebar",
            Self::Deck => "cards",
            Self::Surfaces => "layers-subtract",
            Self::Behaviour => "pointer",
            Self::Dictation => "microphone",
            Self::Plugins => "puzzle",
            Self::Advanced => "adjustments-horizontal",
            Self::Windows => "app-window",
            Self::Motion => "route",
            Self::Controls => "keyboard",
            Self::About => "info-circle",
        }
    }

    /// The power a page waits for; `None` when it already shows something
    /// real.
    pub fn missing_power(self) -> Option<&'static str> {
        match self {
            Self::Updates => Some(t("No package-update authority yet.")),
            // SET-02/SET-03: the surfaces and their advanced values belong
            // to the shell's surfaces, which this build does not carry.
            #[cfg(not(feature = "component-lab"))]
            Self::Surfaces => Some(t("This build has no surface settings yet.")),
            #[cfg(not(feature = "component-lab"))]
            Self::Behaviour => Some(t("This build has no surface settings yet.")),
            #[cfg(not(feature = "component-lab"))]
            Self::Dictation => Some(t("This build has no surface settings yet.")),
            #[cfg(not(feature = "component-lab"))]
            Self::Advanced => Some(t("This build has no surface settings yet.")),
            #[cfg(not(feature = "component-lab"))]
            Self::Windows => Some(t("This build has no window settings yet.")),
            #[cfg(not(feature = "component-lab"))]
            Self::Motion => Some(t("This build has no surface settings yet.")),
            #[cfg(not(feature = "component-lab"))]
            Self::Controls => Some(t("This build has no shortcut settings yet.")),
            _ => None,
        }
    }
}

/// One edit a Settings control can ask for. It names a field, never a
/// value: the next value is derived from the current projection, so a
/// control can only step through the typed domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsAction {
    CycleEdge,
    CyclePersistent,
    CycleShowOnHover,
    /// BAR-03A: whether a Bar shown on hover reserves its space.
    CycleRevealReserves,
    CycleTrayCompact,
    /// BAR-04B: whether the Deck hides until the pointer reaches its edge.
    CycleDeckHides,
    /// DECK-FORM-01: the Deck's form.
    CycleDeckForm,
    /// DECK-FORM-01D: the edge the Deck stands on.
    CycleDeckEdge,
    /// ADR-017: one exact edge choice (None is Auto) from the Deck page's
    /// segmented control.
    SetDeckEdge(Option<BarEdgePreference>),
    CycleWorkspaceDisplay,
    WorkspaceCountDown,
    WorkspaceCountUp,
    /// BAR-01E (B03): the bounded shell preferences.
    Step(ShellStep, i8),
    CycleClock(ClockField),
    ToggleStatus(StatusField),
    /// A module's group: hidden, start, centre, end, hidden.
    ModuleGroup(BarModule),
    /// A module one place earlier (-1) or later (+1) in its group.
    ModuleOrder(BarModule, i8),
    /// Agnosix (Bar › Modules): place a Bar module directly (Bar 0, Deck 1,
    /// Off 2).
    ModulePlace(BarModule, u8),
    /// Agnosix (Bar › Modules): put a Bar module in the start (0), centre (1)
    /// or end (2) zone.
    ModuleZone(BarModule, u8),
    /// SETTINGS-02: a live system control (a power, not a preference).
    Live(LiveControl),
    /// DECK-MOD-01: pin a Deck module, or unpin it.
    DeckModulePin(crate::deck_modules::DeckModuleId),
    /// DECK-MOD-01: a Deck module one place earlier (-1) or later (+1).
    DeckModuleOrder(crate::deck_modules::DeckModuleId, i8),
}

/// SET-02A: one of the surfaces' settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceSetting {
    OsdShown,
    OsdDwell,
    SessionHold,
    DashboardOnHover,
    DesktopClock,
    DesktopVisualiser,
    /// A Utilities tile, by its index in the tiles' order.
    Tile(u8),
    /// SET-02B: the shell's material.
    Translucent,
    ShellOpacity,
    LayerOpacity,
    Tint,
    Blur,
    BlurMask,
    /// Agnosix M6 Appearance › The matter / The material.
    MaterialBlurRadius,
    EdgeLight,
    MaterialLight,
    LightAngle,
    MaterialGrain,
    MaterialGlass,
    /// SHELL-FIELD-01: the frame, the Bar and the surfaces as one shape.
    ShellField,
    /// A surface's own opacity, by its index in `MATERIAL_SURFACES`.
    SurfaceOpacity(u8),
    /// SET-02D: the dashboard's width, a tab (by its index in
    /// `DashTab::ALL`) shown or hidden, and the desktop modules' sizes.
    DashboardWidth,
    DashboardTab(u8),
    ClockScale,
    ClockDate,
    ClockSeconds,
    VisualiserScale,
    /// SET-02C: hide what does not fit on a short edge.
    BarFitHide,
    /// A Bar module, by its index in `BAR_MODULES`, moved earlier or later
    /// in the order modules give way.
    BarGiveWay(u8),
    /// WS-02: what brings the workspaces panel out, and the windows each
    /// workspace lists there.
    WorkspacesOpen,
    WorkspacesWindows,
    /// WS-03: the panel's view, a miniature's height.
    WorkspacesView,
    WorkspacesTile,
    /// FOCUS-01D: when surfaces meet.
    SurfacesMeeting,
    /// BEHAVIOUR-01: the warm Bar, the aim and its reading, the status
    /// popouts' and tray menus' opening, and a module's delay and grace (by
    /// its index: 0 workspaces, 1 dashboard, 2 status popouts, 3 tray menus).
    WarmHandoff,
    /// Wave 3: lock the Bar's layout.
    BarLayoutLocked,
    /// Q4 (M6): the AppStack's behaviour and one application's visibility
    /// (its index in the catalogue, sorted by name then entry id).
    AppstackCloseOnLaunch,
    AppstackKeepOnHand,
    AppstackShowOpen,
    AppstackAppShown(u8),
    /// ADR-001: the shell's material spring (Advanced › Extrusion).
    MaterialSpringPreset,
    MaterialStiffness,
    MaterialDamping,
    MaterialMass,
    /// Agnosix (Advanced): extrusion style/content and the matter renderer.
    ExtrudeStyle,
    ExtrudeContent,
    MatterRender,
    /// Agnosix (Réglages › Bar): spread, thickness, reveal, panels, beyond v2.
    BarSpread,
    BarThickness,
    BarReveal,
    BarRevealReserves,
    BarHideMs,
    BarPanels,
    BarPanelOpen,
    BarPanelDwellMs,
    CornerSnap,
    CornerSnapPx,
    EnvGlide,
    BarBumps,
    BarDirect,
    BarBud,
    BarDrops,
    LogoAnim,
    /// ADR-001: the shell's shape (Advanced › Matière and Cadre).
    ShapeJointFillet,
    DeckGap,
    DeckPad,
    /// ADR-017: the Deck look (Deck › Cartes, Modules, Composition).
    DeckCardForm,
    DeckCardFace,
    DeckCardSize,
    DeckCardTab,
    DeckTabHeight,
    DeckModuleForm,
    DeckModuleScale,
    DeckComposition,
    DeckFanArc,
    DeckFanRotation,
    DeckFanLift,
    DeckReserve,
    DeckTokStack,
    DeckCtxShare,
    DeckGroups,
    FrameThickness,
    FrameRounding,
    HoleCorner,
    Round,
    Aim,
    AimSlack,
    AimSpeed,
    AimWindow,
    TrayOnHover,
    Dwell(u8),
    Grace(u8),
    /// SET-03: how long a press rests on a Bar module before it lifts.
    LiftPress,
    /// SET-03: how far past the Bar a carried module goes before it hides.
    HideReach,
    /// DECK-01D: how long the pointer rests on a Deck card before its sheet
    /// opens.
    SheetDwell,
    /// BAR-04B: the hidden Deck's reveal strip and each direction's delay.
    DeckRevealStrip,
    DeckRevealDelay,
    DeckHideDelay,
    /// DICTATION-UX-02: the dictation bubble's form and the companion's
    /// distance from the pointer.
    DictationBubble,
    DictationCompanionGap,
    /// CURSOR-01B: how long the pointer says an application is starting.
    LaunchFeedback,
    /// WS-04: live thumbnails on or off, how often they refresh, and an
    /// application shown or not (by its index in `LiveFacts::thumbnail_apps`).
    ThumbnailsLive,
    ThumbnailRefresh,
    ThumbnailApp(u8),
    /// ADR-025: the retile at launch (0..=200 by 10 ms).
    MotionRetile,
    /// ADR-025: the duration of the flight contract at this index (60..=1200
    /// by 10 ms, 12 default flights).
    MotionDuration(u8),
    /// ADR-025: the path of the flight contract at this index.
    MotionPath(u8),
    /// ADR-025: the turn of the flight contract at this index.
    MotionTurn(u8),
}

impl SurfaceSetting {
    /// A stable slug for receipts and tests (ADR-017).
    pub fn slug(self) -> String {
        format!("{self:?}").to_lowercase()
    }
}

fn setting_slug(setting: SurfaceSetting) -> String {
    setting.slug()
}

/// SETTINGS-02: what a live control changes. Each is carried out by the
/// power the Bar's surfaces already use, and its result is observed, never
/// assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveControl {
    Wifi,
    Bluetooth,
    DoNotDisturb,
    KeepAwake,
    OutputMute,
    Microphone,
    /// One volume step down (-1) or up (+1) on the default output.
    OutputVolume(i8),
    /// One brightness step down (-1) or up (+1) on a target.
    Brightness(u8, i8),
    /// The next power profile.
    PowerProfile,
    /// Connect to the Wi-Fi network at this index of `LiveFacts::wifi`.
    WifiConnect(u8),
    /// SET-02A: one surface setting, one step in a direction (a switch
    /// ignores the direction).
    Surface(SurfaceSetting, i8),
    /// WALL-01: whether Gnosix draws the wallpaper.
    WallpaperEnabled,
    /// WALL-01: the previous (-1) or next (1) picture in the folder.
    WallpaperPicture(i8),
    /// WALL-01: the next way the picture fills the screen.
    WallpaperFit,
    /// I18N-01: the next language (the system's, then each one shipped).
    Language,
    /// Region (Q4, M6): the next region (the system's, then each one shipped).
    Region,
    /// APPS-01: the next application for the role at this index of
    /// `DefaultRole::ALL`.
    DefaultApp(u8),
    /// SETTINGS-03B: the toast life, one step in a direction.
    NotificationToast(i8),
    /// SETTINGS-03B: critical notifications through do not disturb.
    NotificationCritical,
    /// SETTINGS-03B: the next rule for the application at this index of
    /// `LiveFacts::notification_apps`.
    NotificationApp(u8),
    /// DISPLAY-01: one output's setting, one step in a direction.
    Display(u8, gnos_utilities::DisplaySetting, i8),
    /// Keep the display change just made (and write it for Hyprland).
    DisplayKeep,
    /// Put the outputs back as they were before the change.
    DisplayRevert,
    /// A lock screen setting, one step in a direction.
    Lock(gnos_lock::LockSetting, i8),
    /// Connect (or disconnect) the paired Bluetooth device at this index of
    /// `LiveFacts::bluetooth`.
    BluetoothDevice(u8),
    /// Ask for the passphrase of the secured network at this index.
    WifiPassword(u8),
    /// Make this device the default for its kind.
    DefaultDevice(gnos_audio::AudioEndpointId, gnos_audio::AudioEndpointKind),
    /// GNOSIX-INPUT-02: open (or close) the keyboard layout picker.
    KeyboardPicker,
    /// Write the layout shown at this index of the open picker.
    KeyboardChoose(u8),
    /// Clear the profile's layout: the compositor keeps the one it has.
    KeyboardClear,
    /// ADR-003: the next reduced-motion choice (follow the system, or
    /// always); the profile authority keeps the durable answer.
    ReducedMotion,
    /// ADR-003: set the durable reduced-motion choice from a segment option.
    ReducedMotionSet(bool),
    /// Select the exact option `u8` of a segmented surface setting.
    SurfaceChoice(SurfaceSetting, u8),
    /// Agnosix (Bar side): the output's rail side (left, top, right, bottom).
    BarSide(u8),
    /// ADR-006: one compositor window option, one step in a direction.
    Wm(crate::wm_options::WmOption, i8),
    /// ADR-007: one focus-frame or edge control, one step in a direction.
    WmFrame(crate::wm_options::FrameField, i8),
    /// ADR-009: edit one frame colour as a token or `#rrggbb`.
    WmFrameColour(crate::wm_options::FrameField),
    /// ADR-008: one application rule's field, one step in a direction.
    WmRule(u16, crate::wm_options::RuleField, i8),
    /// ADR-008: add a rule for the application at this index of `wm_apps`.
    WmRuleAdd(u16),
    /// ADR-008: remove the rule at this index.
    WmRuleRemove(u16),
    /// ADR-025: drop the override of the flight contract at this index.
    MotionReset(u8),
    /// ADR-025: Contrôles — retire the shortcut at this bind index.
    ShortcutUnbind(u16),
    /// ADR-025: Contrôles — bind the first free action to the first free chord.
    ShortcutAddNext,
    /// ADR-025: Contrôles — toggle the Deck joker of the macro at this index.
    ShortcutJoker(u8),
    /// ADR-025: Contrôles — append the first free step to the macro at this index.
    MacroStepAdd(u8),
    /// ADR-025: Contrôles — restore the declared shortcut table.
    ShortcutsReset,
    /// ADR-025: Contrôles — edit one text field (type, Enter commits, Esc cancels).
    ShortcutText(ShortcutTextField),
    /// ADR-025: Contrôles — write the signed block to `~/.config/hypr/gnosix.conf`.
    ShortcutsWrite,
    /// ADR-025: Contrôles — restore `gnosix.conf.bak` over `gnosix.conf`.
    ShortcutsRollback,
    /// ADR-025: Contrôles — simulate a hand edit inside the signed block.
    ShortcutsSimulateHandEdit,
    /// ADR-025: Contrôles — adopt the drift row at this index into the table.
    ShortcutAdopt(u16),
    /// ADR-025: Contrôles — release the table's bind on the drift row at this index.
    ShortcutRelease(u16),
}

/// SETTINGS-02: the live facts the pages show beside the observed services.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveFacts {
    pub do_not_disturb: bool,
    pub keep_awake: bool,
    /// Each brightness target: its label and level in percent (`None`
    /// while it is read or changes).
    pub brightness: Vec<(String, Option<u8>)>,
    /// The displays and backlights are being read.
    pub reading_brightness: bool,
    /// The Wi-Fi networks in range, as last read.
    pub wifi: Vec<gnos_network::WifiNetwork>,
    pub reading_wifi: bool,
    /// SET-02A: the surfaces' settings as stored.
    #[cfg(feature = "component-lab")]
    pub surfaces: crate::surface_prefs::SurfacePrefs,
    /// WS-04: the applications the thumbnails list concerns (those with a
    /// window now, then the rest of the list in force), each with the entry
    /// that keeps it from being captured.
    #[cfg(feature = "component-lab")]
    pub thumbnail_apps: Vec<(String, Option<String>)>,
    /// WALL-01: whether Gnosix draws it, the picture's name, how it fits,
    /// how many pictures the folder offers, and the folder.
    pub wallpaper: Option<(bool, String, &'static str, String, String)>,
    /// I18N-01: the stored choice (`None` is the system's) and the active
    /// language.
    pub language_choice: Option<String>,
    pub language_active: String,
    /// The stored region (`None` is the system's) and the active region.
    pub region_choice: Option<String>,
    pub region_active: String,
    /// APPS-01: each role's default application (its name) and how many
    /// installed applications can take it.
    pub default_apps: Vec<(Option<String>, usize)>,
    /// SETTINGS-03B: the notification preferences, the applications seen
    /// (or with a rule), and who serves notifications when Gnosix does not.
    pub notification_prefs: gnos_notifications::prefs::NotificationPrefs,
    pub notification_apps: Vec<String>,
    pub notification_service: Option<String>,
    /// DISPLAY-01: the outputs as last read, and seconds left before an
    /// unconfirmed change reverts.
    pub displays: Vec<gnos_utilities::DisplayOutput>,
    pub display_revert_in: Option<u32>,
    /// The lock screen's settings, as stored.
    pub lock: gnos_lock::LockConfig,
    /// The paired Bluetooth devices: alias and whether connected.
    pub bluetooth: Vec<(String, bool)>,
    /// A text prompt in progress: what it asks for, and the text as typed
    /// (the page shows it masked).
    pub prompt: Option<(String, usize)>,
    /// GNOSIX-INPUT-02: the profile's keyboard layout and its picker.
    pub keyboard: crate::settings_keyboard::KeyboardFacts,
    /// ADR-003: the profile's durable reduced-motion preference.
    pub reduced_motion: crate::settings_motion::MotionFacts,
    /// ADR-006/ADR-007/ADR-008: the compositor window options, frame and
    /// application rules as stored.
    #[cfg(feature = "component-lab")]
    pub wm: crate::wm_options::WmPrefs,
    /// ADR-008: the installed applications a rule can name.
    #[cfg(feature = "component-lab")]
    pub wm_apps: Vec<crate::wm_options::WmAppInfo>,
    /// ADR-009: the focus-frame colour being typed, if any.
    #[cfg(feature = "component-lab")]
    pub wm_colour_prompt: Option<(crate::wm_options::FrameField, String)>,
    /// ADR-025: the Contrôles text field being typed, if any.
    #[cfg(feature = "component-lab")]
    pub shortcut_text_prompt: Option<(ShortcutTextField, String)>,
    /// ADR-025: the host's `hyprland.conf` and dedicated `gnosix.conf` text.
    #[cfg(feature = "component-lab")]
    pub shortcuts_hypr_conf: String,
    #[cfg(feature = "component-lab")]
    pub shortcuts_gnosix_conf: String,
    /// Q4 (M6): the installed applications the AppStack can show, in the
    /// AppStack's order: entry id, visible name, and whether shown.
    #[cfg(feature = "component-lab")]
    pub appstack_apps: Vec<(String, String, bool)>,
}

/// A bounded value a stepper moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellStep {
    Thickness,
    Density,
    TravelTempo,
    SpringTempo,
    TitleMax,
    DeckMagnify,
    DeckReach,
    DeckTempo,
    DeckShoulder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockField {
    Hour24,
    Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusField {
    Lock,
    Network,
    Bluetooth,
    Battery,
}

impl ShellStep {
    fn slug(self) -> &'static str {
        match self {
            Self::Thickness => "thickness",
            Self::Density => "density",
            Self::TravelTempo => "travel_tempo",
            Self::SpringTempo => "spring_tempo",
            Self::TitleMax => "title_max",
            Self::DeckMagnify => "deck_magnify",
            Self::DeckReach => "deck_reach",
            Self::DeckTempo => "deck_tempo",
            Self::DeckShoulder => "deck_shoulder",
        }
    }
}

pub fn module_slug(module: BarModule) -> &'static str {
    match module {
        BarModule::Logo => "logo",
        BarModule::Workspaces => "workspaces",
        BarModule::ActiveWindow => "active_window",
        BarModule::Tray => "tray",
        BarModule::Clock => "clock",
        BarModule::StatusIcons => "status_icons",
        BarModule::Power => "power",
        BarModule::Notifications => "notifications",
        BarModule::Settings => "settings",
        BarModule::Applications => "applications",
    }
}

pub fn module_label(module: BarModule) -> &'static str {
    match module {
        BarModule::Logo => t("Logo"),
        BarModule::Workspaces => t("Workspaces"),
        BarModule::ActiveWindow => t("Active window"),
        BarModule::Tray => t("Tray"),
        BarModule::Clock => t("Clock"),
        BarModule::StatusIcons => t("Status icons"),
        BarModule::Power => t("Power"),
        BarModule::Notifications => t("Notifications"),
        BarModule::Settings => t("Settings"),
        BarModule::Applications => t("Applications"),
    }
}

/// The product's own layout when the profile names none: the reference's.
pub fn default_module_layout() -> BarModuleLayout {
    use BarModule as M;
    BarModuleLayout::from_groups([
        &[M::Logo, M::Workspaces],
        &[M::ActiveWindow],
        &[
            M::Tray,
            M::Clock,
            M::StatusIcons,
            M::Notifications,
            M::Power,
        ],
    ])
    .expect("the default layout lists each module once")
}

/// The product's own defaults for the bounded shell values.
pub mod shell_defaults {
    pub const THICKNESS: i64 = 60;
    pub const DENSITY: i64 = 100;
    pub const TEMPO: i64 = 100;
    pub const TITLE_MAX: i64 = 240;
    pub const DECK_MAGNIFY: i64 = 150;
    pub const DECK_REACH: i64 = 25;
    pub const DECK_TEMPO: i64 = 100;
    pub const DECK_SHOULDER: i64 = 24;
}

impl SettingsAction {
    pub fn slug(self) -> String {
        match self {
            Self::CycleEdge => "edge".into(),
            Self::CyclePersistent => "persistent".into(),
            Self::CycleShowOnHover => "show_on_hover".into(),
            Self::CycleRevealReserves => "reveal_reserves".into(),
            Self::CycleTrayCompact => "tray_compact".into(),
            Self::CycleDeckHides => "deck_hides".into(),
            Self::CycleDeckForm => "deck_form".into(),
            Self::CycleDeckEdge => "deck_edge".into(),
            Self::SetDeckEdge(edge) => match edge {
                None => "deck_edge_auto".into(),
                Some(BarEdgePreference::Bottom) => "deck_edge_bottom".into(),
                Some(BarEdgePreference::Top) => "deck_edge_top".into(),
                Some(BarEdgePreference::Left) => "deck_edge_left".into(),
                Some(BarEdgePreference::Right) => "deck_edge_right".into(),
            },
            Self::CycleWorkspaceDisplay => "workspace_display".into(),
            Self::WorkspaceCountDown => "workspace_count_down".into(),
            Self::WorkspaceCountUp => "workspace_count_up".into(),
            Self::Step(step, d) => {
                format!("{}_{}", step.slug(), if d < 0 { "down" } else { "up" })
            }
            Self::CycleClock(f) => format!("clock_{f:?}").to_lowercase(),
            Self::ToggleStatus(f) => format!("status_{f:?}").to_lowercase(),
            Self::ModuleGroup(m) => format!("module_group_{}", module_slug(m)),
            Self::ModuleOrder(m, d) => format!(
                "module_{}_{}",
                module_slug(m),
                if d < 0 { "earlier" } else { "later" }
            ),
            Self::ModulePlace(m, place) => format!("module_{}_place_{place}", module_slug(m)),
            Self::ModuleZone(m, zone) => format!("module_{}_zone_{zone}", module_slug(m)),
            Self::Live(LiveControl::Wm(option, dir)) => format!(
                "wm_{}_{}",
                option.slug(),
                if dir < 0 { "down" } else { "up" }
            ),
            Self::Live(LiveControl::WmFrame(field, dir)) => format!(
                "wm_frame_{}_{}",
                field.slug(),
                if dir < 0 { "down" } else { "up" }
            ),
            Self::Live(LiveControl::WmFrameColour(field)) => {
                format!("wm_frame_colour_{}", field.slug())
            }
            Self::Live(LiveControl::WmRule(index, field, dir)) => format!(
                "wm_rule_{index}_{}_{}",
                field.slug(),
                if dir < 0 { "down" } else { "up" }
            ),
            Self::Live(LiveControl::WmRuleAdd(index)) => format!("wm_rule_add_{index}"),
            Self::Live(LiveControl::WmRuleRemove(index)) => format!("wm_rule_remove_{index}"),
            Self::Live(LiveControl::MotionReset(index)) => format!("motion_reset_{index}"),
            Self::Live(LiveControl::ShortcutText(slot)) => {
                format!("shortcut_text_{}", slot.slug().replace(':', "_"))
            }
            Self::Live(LiveControl::ShortcutsWrite) => "shortcuts_write".into(),
            Self::Live(LiveControl::ShortcutsRollback) => "shortcuts_rollback".into(),
            Self::Live(LiveControl::ShortcutsSimulateHandEdit) => {
                "shortcuts_simulate_hand_edit".into()
            }
            Self::Live(LiveControl::ShortcutAdopt(index)) => format!("shortcut_adopt_{index}"),
            Self::Live(LiveControl::ShortcutRelease(index)) => format!("shortcut_release_{index}"),
            Self::Live(LiveControl::SurfaceChoice(setting, choice)) => {
                format!("surface_{}_{}", setting_slug(setting), choice)
            }
            Self::Live(control) => format!("live_{control:?}").to_lowercase(),
            Self::DeckModulePin(m) => format!("deck_module_pin_{}", m.manifest_id()),
            Self::DeckModuleOrder(m, d) => format!(
                "deck_module_{}_{}",
                m.manifest_id(),
                if d < 0 { "earlier" } else { "later" }
            ),
        }
    }
}

/// The typed request an action becomes, for the profile authority (R12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BarEdit {
    Edge(BarEdgePreference),
    Overrides(BarPreferenceOverrides),
}

/// The reference's default number of workspaces shown: the starting point
/// when the profile has no explicit count.
pub const DEFAULT_WORKSPACES_SHOWN: i64 = 5;

fn cycle_bool(value: Option<bool>) -> Option<bool> {
    match value {
        None => Some(true),
        Some(true) => Some(false),
        Some(false) => None,
    }
}

/// S-001: the Bar layout lock closes every module edit path, including the
/// Settings › Bar › Modules rows, not only drag, arrows and the Bar menu.
pub fn bar_layout_edit_allowed(action: SettingsAction, locked: bool) -> bool {
    !(locked
        && matches!(
            action,
            SettingsAction::ModuleGroup(_)
                | SettingsAction::ModuleOrder(_, _)
                | SettingsAction::ModulePlace(_, _)
                | SettingsAction::ModuleZone(_, _)
        ))
}

/// The next state for `action`, from the projection the user is looking at.
/// `None` when the step would leave the domain (a count outside 1..=20).
pub fn bar_edit(
    action: SettingsAction,
    edge: Option<BarEdgePreference>,
    current: &BarPreferenceOverrides,
) -> Option<BarEdit> {
    use in_gnu_os_settings_read_model::{WorkspaceDisplayCount, WorkspaceDisplayMode};
    let mut next = current.clone();
    match action {
        SettingsAction::Live(_)
        | SettingsAction::DeckModulePin(_)
        | SettingsAction::DeckModuleOrder(..) => return None,
        SettingsAction::CycleEdge => {
            return Some(BarEdit::Edge(match edge {
                Some(BarEdgePreference::Top) | None => BarEdgePreference::Right,
                Some(BarEdgePreference::Right) => BarEdgePreference::Bottom,
                Some(BarEdgePreference::Bottom) => BarEdgePreference::Left,
                Some(BarEdgePreference::Left) => BarEdgePreference::Top,
            }));
        }
        SettingsAction::CyclePersistent => next.persistent = cycle_bool(current.persistent),
        SettingsAction::CycleShowOnHover => next.show_on_hover = cycle_bool(current.show_on_hover),
        SettingsAction::CycleRevealReserves => {
            next.reveal_reserves = cycle_bool(current.reveal_reserves)
        }
        SettingsAction::CycleTrayCompact => next.tray_compact = cycle_bool(current.tray_compact),
        SettingsAction::CycleDeckHides => next.deck_hides = cycle_bool(current.deck_hides),
        SettingsAction::CycleDeckForm => {
            next.deck_form = match current.deck_form {
                None => Some(DeckForm::Apart),
                Some(DeckForm::Apart) => Some(DeckForm::Fused),
                Some(DeckForm::Fused) => None,
            }
        }
        SettingsAction::CycleDeckEdge => {
            next.deck_edge = match current.deck_edge {
                None => Some(BarEdgePreference::Bottom),
                Some(BarEdgePreference::Bottom) => Some(BarEdgePreference::Top),
                Some(BarEdgePreference::Top) => Some(BarEdgePreference::Left),
                Some(BarEdgePreference::Left) => Some(BarEdgePreference::Right),
                Some(BarEdgePreference::Right) => None,
            }
        }
        SettingsAction::SetDeckEdge(edge) => next.deck_edge = edge,
        SettingsAction::CycleWorkspaceDisplay => {
            next.workspace_display = match current.workspace_display {
                None => Some(WorkspaceDisplayMode::Shapes),
                Some(WorkspaceDisplayMode::Shapes) => Some(WorkspaceDisplayMode::Text),
                Some(WorkspaceDisplayMode::Text) => Some(WorkspaceDisplayMode::Icons),
                Some(WorkspaceDisplayMode::Icons) => None,
            };
        }
        SettingsAction::WorkspaceCountDown | SettingsAction::WorkspaceCountUp => {
            let now = current
                .workspace_count
                .map_or(DEFAULT_WORKSPACES_SHOWN, |c| i64::from(c.get()));
            let delta = if action == SettingsAction::WorkspaceCountUp {
                1
            } else {
                -1
            };
            next.workspace_count = Some(WorkspaceDisplayCount::try_from(now + delta).ok()?);
        }
        SettingsAction::Step(step, direction) => shell_step(&mut next, step, direction)?,
        SettingsAction::CycleClock(field) => {
            let mut clock = current.clock.unwrap_or_default();
            match field {
                ClockField::Hour24 => clock.hour24 = !clock.hour24,
                ClockField::Date => clock.date = !clock.date,
            }
            next.clock = Some(clock);
        }
        SettingsAction::ToggleStatus(field) => {
            let mut icons = current.status_icons.unwrap_or_default();
            match field {
                StatusField::Lock => icons.lock = !icons.lock,
                StatusField::Network => icons.network = !icons.network,
                StatusField::Bluetooth => icons.bluetooth = !icons.bluetooth,
                StatusField::Battery => icons.battery = !icons.battery,
            }
            next.status_icons = Some(icons);
        }
        SettingsAction::ModuleGroup(module) => {
            let mut groups = current
                .modules
                .unwrap_or_else(default_module_layout)
                .groups();
            let from = groups.iter().position(|g| g.contains(&module));
            if let Some(g) = from {
                groups[g].retain(|m| *m != module);
            }
            // Hidden -> start -> centre -> end -> hidden.
            match from {
                None => groups[0].push(module),
                Some(2) => {}
                Some(g) => groups[g + 1].push(module),
            }
            next.modules =
                Some(BarModuleLayout::from_groups([&groups[0], &groups[1], &groups[2]]).ok()?);
        }
        SettingsAction::ModuleOrder(module, direction) => {
            let mut groups = current
                .modules
                .unwrap_or_else(default_module_layout)
                .groups();
            let g = groups.iter().position(|g| g.contains(&module))?;
            let i = groups[g].iter().position(|m| *m == module)?;
            let j = i.checked_add_signed(isize::from(direction))?;
            if j >= groups[g].len() {
                return None;
            }
            groups[g].swap(i, j);
            next.modules =
                Some(BarModuleLayout::from_groups([&groups[0], &groups[1], &groups[2]]).ok()?);
        }
        SettingsAction::ModulePlace(module, place) => {
            let mut groups = current
                .modules
                .unwrap_or_else(default_module_layout)
                .groups();
            let from = groups.iter().position(|g| g.contains(&module));
            // A module leaving the Bar leaves its group; the Deck place has
            // no native carrier yet for arbitrary Bar modules, so it keeps
            // the module where it stands instead of pretending.
            if place == 1 {
                return None;
            }
            if let Some(g) = from {
                groups[g].retain(|m| *m != module);
            }
            if place == 0 {
                let zone = match module {
                    BarModule::Workspaces => 0,
                    BarModule::ActiveWindow => 1,
                    _ => 2,
                };
                groups[zone].push(module);
            }
            next.modules =
                Some(BarModuleLayout::from_groups([&groups[0], &groups[1], &groups[2]]).ok()?);
        }
        SettingsAction::ModuleZone(module, zone) => {
            let mut groups = current
                .modules
                .unwrap_or_else(default_module_layout)
                .groups();
            let from = groups.iter().position(|g| g.contains(&module))?;
            groups[from].retain(|m| *m != module);
            let zone = usize::from(zone).min(2);
            groups[zone].push(module);
            next.modules =
                Some(BarModuleLayout::from_groups([&groups[0], &groups[1], &groups[2]]).ok()?);
        }
    }
    Some(BarEdit::Overrides(next))
}

/// One bounded step; `None` past the range's end.
fn shell_step(next: &mut BarPreferenceOverrides, step: ShellStep, direction: i8) -> Option<()> {
    use in_gnu_os_settings_read_model::{
        BarDensityPercent, BarThickness, DeckMagnifyPercent, DeckReachTenths, DeckShoulderPx,
        DeckTuning, MotionTempoPercent, TitleMaxWidth,
    };
    use shell_defaults as d;
    let delta = i64::from(direction.signum());
    let stepped = |now: i64, by: i64| now + delta * by;
    let deck = next.deck.map_or(
        (
            d::DECK_MAGNIFY,
            d::DECK_REACH,
            d::DECK_TEMPO,
            d::DECK_SHOULDER,
        ),
        |t| {
            (
                i64::from(t.magnify.get()),
                i64::from(t.reach.get()),
                i64::from(t.tempo.get()),
                i64::from(t.shoulder.get()),
            )
        },
    );
    let set_deck = |next: &mut BarPreferenceOverrides, (m, r, t, s): (i64, i64, i64, i64)| {
        next.deck = Some(DeckTuning {
            magnify: DeckMagnifyPercent::try_from(m).ok()?,
            reach: DeckReachTenths::try_from(r).ok()?,
            tempo: MotionTempoPercent::try_from(t).ok()?,
            shoulder: DeckShoulderPx::try_from(s).ok()?,
        });
        Some(())
    };
    match step {
        ShellStep::Thickness => {
            let now = next.thickness.map_or(d::THICKNESS, |v| i64::from(v.get()));
            next.thickness = Some(BarThickness::try_from(stepped(now, 4)).ok()?);
        }
        ShellStep::Density => {
            let now = next.density.map_or(d::DENSITY, |v| i64::from(v.get()));
            next.density = Some(BarDensityPercent::try_from(stepped(now, 5)).ok()?);
        }
        ShellStep::TravelTempo => {
            let now = next.travel_tempo.map_or(d::TEMPO, |v| i64::from(v.get()));
            next.travel_tempo = Some(MotionTempoPercent::try_from(stepped(now, 25)).ok()?);
        }
        ShellStep::SpringTempo => {
            let now = next.spring_tempo.map_or(d::TEMPO, |v| i64::from(v.get()));
            next.spring_tempo = Some(MotionTempoPercent::try_from(stepped(now, 25)).ok()?);
        }
        ShellStep::TitleMax => {
            let now = next.title_max.map_or(d::TITLE_MAX, |v| i64::from(v.get()));
            next.title_max = Some(TitleMaxWidth::try_from(stepped(now, 20)).ok()?);
        }
        ShellStep::DeckMagnify => set_deck(next, (stepped(deck.0, 10), deck.1, deck.2, deck.3))?,
        ShellStep::DeckReach => set_deck(next, (deck.0, stepped(deck.1, 5), deck.2, deck.3))?,
        ShellStep::DeckTempo => set_deck(next, (deck.0, deck.1, stepped(deck.2, 25), deck.3))?,
        ShellStep::DeckShoulder => set_deck(next, (deck.0, deck.1, deck.2, stepped(deck.3, 4)))?,
    }
    Some(())
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingsLine {
    Header(String),
    Caption(String),
    Value {
        label: String,
        value: String,
    },
    /// An observed on/off fact; never actionable.
    State {
        label: String,
        on: Option<bool>,
    },
    /// A row shared with the read-only Bar popouts.
    Info {
        kind: InfoRowKind,
        label: String,
    },
    UnderConstruction {
        reason: String,
    },
    /// A value one click steps to its next state.
    Choice {
        label: String,
        value: String,
        action: SettingsAction,
    },
    /// Agnosix M6: a boolean switch (ADR-017), with an optional hint under
    /// its label.
    Toggle {
        label: String,
        hint: Option<String>,
        on: bool,
        action: SettingsAction,
    },
    /// A count with step-down and step-up controls.
    Stepper {
        label: String,
        value: String,
        down: SettingsAction,
        up: SettingsAction,
    },
    /// MODS-01B: a module of the catalogue: its Tabler icon, its name, what
    /// it is and where it can stand, its place, and (when the profile can be
    /// written) `[place, earlier, later]` actions.
    Module {
        icon: String,
        label: String,
        detail: String,
        place: String,
        actions: Option<[SettingsAction; 3]>,
        /// DECK-MOD-01 (L13, operator 2026-12-04): the place is a fact, not a
        /// control. It shows as text and takes no click; only the arrows act.
        fixed: bool,
    },
    /// Agnosix (Bar › Modules): one option of a module row's place or zone
    /// segment.
    ModuleRow {
        label: String,
        hint: Option<String>,
        place: Vec<ModuleOption>,
        zone: Vec<ModuleOption>,
        zone_disabled: bool,
        up: Option<SettingsAction>,
        down: Option<SettingsAction>,
    },
    /// Agnosix M6: a page group heading (h3.grp).
    Group(String),
    /// Agnosix M6: a note paragraph under a control.
    Note(String),
    /// Agnosix M6: a label and hint above a segmented control.
    Segment {
        label: String,
        hint: Option<String>,
        options: Vec<SegmentOption>,
    },
    /// ADR-025: one shortcut of the Contrôles table (chord button).
    Shortcut {
        label: String,
        chord: String,
        state: Option<String>,
        action: SettingsAction,
    },
    /// ADR-025: a text value on Contrôles (macro/command/accent names).
    TextField {
        label: String,
        value: String,
        action: Option<SettingsAction>,
    },
    /// ADR-025: the signed block card on Contrôles.
    BlockStatus {
        intact: bool,
        rev: u32,
        sig: String,
    },
    /// ADR-025: the drift counts chips on Contrôles.
    Counts {
        counts: Vec<(String, usize)>,
    },
    /// ADR-025: one drift row of `hyprland.conf` on Contrôles.
    DriftCard {
        state: String,
        line: String,
        detail: String,
        primary: String,
        secondary: Option<String>,
        primary_action: Option<SettingsAction>,
        secondary_action: Option<SettingsAction>,
    },
    /// ADR-025: a receipt line of the block on Contrôles.
    Receipt {
        at: String,
        text: String,
    },
    /// ADR-025: the table's filter field (not a counted control).
    Search {
        value: String,
    },
    /// ADR-025: a plain action button on Contrôles (not a counted control).
    Button {
        label: String,
        action: Option<SettingsAction>,
        alt: bool,
    },
    /// ADR-025: vertical breathing room on Contrôles (not a control).
    Spacer {
        height: f32,
    },
    /// Agnosix M6: a labelled slider with its value output.
    Slider {
        label: String,
        hint: Option<String>,
        value: String,
        /// Thumb position, 0..=1.
        fraction: f32,
        down: SettingsAction,
        up: SettingsAction,
        /// A one-line row: label at left and slider at right.
        compact: bool,
        /// Dimmed and inert, as the mockup's dependent range inputs.
        disabled: bool,
    },
}

/// ADR-025: the text fields of Contrôles, by slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutTextField {
    MacroName(u8),
    CommandName(u8),
    CommandLine(u8),
    LauncherCmd(u8),
}

impl ShortcutTextField {
    pub fn slug(self) -> String {
        match self {
            Self::MacroName(i) => format!("macro_name:{i}"),
            Self::CommandName(i) => format!("command_name:{i}"),
            Self::CommandLine(i) => format!("command_line:{i}"),
            Self::LauncherCmd(i) => format!("launcher_cmd:{i}"),
        }
    }
}

/// Agnosix (Bar › Modules): one option of a module row's segmented control.
#[derive(Clone, Debug, PartialEq)]
pub struct ModuleOption {
    pub label: String,
    pub active: bool,
    pub disabled: bool,
    pub action: Option<SettingsAction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegmentOption {
    pub label: String,
    pub active: bool,
    pub action: SettingsAction,
}

impl SettingsLine {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Header(_) => "header",
            Self::Caption(_) => "caption",
            Self::Value { .. } => "value",
            Self::State { .. } => "state",
            Self::Info { .. } => "info",
            Self::UnderConstruction { .. } => "under_construction",
            Self::Choice { .. } => "choice",
            Self::Toggle { .. } => "toggle",
            Self::Stepper { .. } => "stepper",
            Self::Module { .. } => "module",
            Self::ModuleRow { .. } => "module_row",
            Self::Group(_) => "group",
            Self::Note(_) => "note",
            Self::Segment { .. } => "segment",
            Self::Slider { .. } => "slider",
            Self::Shortcut { .. } => "shortcut",
            Self::TextField { .. } => "text_field",
            Self::BlockStatus { .. } => "block_status",
            Self::Counts { .. } => "counts",
            Self::DriftCard { .. } => "drift",
            Self::Receipt { .. } => "receipt",
            Self::Search { .. } => "search",
            Self::Button { .. } => "button",
            Self::Spacer { .. } => "spacer",
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Header(text) | Self::Caption(text) => text,
            Self::Value { label, .. }
            | Self::State { label, .. }
            | Self::Info { label, .. }
            | Self::Choice { label, .. }
            | Self::Toggle { label, .. }
            | Self::Stepper { label, .. }
            | Self::Module { label, .. }
            | Self::ModuleRow { label, .. } => label,
            Self::UnderConstruction { reason } => reason,
            Self::Group(text) | Self::Note(text) => text,
            Self::Segment { label, .. }
            | Self::Slider { label, .. }
            | Self::Shortcut { label, .. }
            | Self::TextField { label, .. } => label,
            Self::BlockStatus { .. } => "",
            Self::Counts { .. } => "",
            Self::DriftCard { state, .. } => state,
            Self::Receipt { text, .. } => text,
            Self::Search { value } => value,
            Self::Button { label, .. } => label,
            Self::Spacer { .. } => "",
        }
    }
}

/// Everything a page may read.
pub struct SettingsFacts<'a> {
    pub preferences: &'a EffectiveProductPreferences,
    pub network: &'a NetworkSnapshot,
    pub bluetooth: &'a BluetoothSnapshot,
    pub power: PowerSnapshot,
    pub audio: &'a AudioSnapshot,
    /// Whether this build carries the profile client (R12) that can write.
    pub profile_writes: bool,
    /// The profile session's state, in builds that carry the client.
    pub profile_status: Option<&'a str>,
    /// A current projection exists and no request is in flight.
    pub profile_ready: bool,
    /// SETTINGS-02: facts the live controls show.
    pub live: &'a LiveFacts,
    /// DECK-MOD-01: the Deck's pinned modules, and whether their store can
    /// be written; None where there is no Deck.
    pub deck_modules: Option<(&'a crate::deck_modules::DeckModules, bool)>,
}

#[cfg(not(feature = "component-lab"))]
fn source(source: Option<crate::product_preferences::PreferenceValueSource>) -> &'static str {
    use crate::product_preferences::PreferenceValueSource;
    match source {
        Some(PreferenceValueSource::ProductDefault) => "default",
        Some(PreferenceValueSource::SystemObservation) => "from the system",
        Some(PreferenceValueSource::DurableProfile) => "from your profile",
        None => "unavailable",
    }
}

fn projection(state: ProductPreferenceProjectionState) -> &'static str {
    match state {
        ProductPreferenceProjectionState::AuthorityUnavailable => "profile authority unavailable",
        ProductPreferenceProjectionState::NoDurableBinding => "no profile bound",
        ProductPreferenceProjectionState::ProfileDocumentAbsent => "no profile document",
        ProductPreferenceProjectionState::NoProfileSelection => "no profile selected",
        ProductPreferenceProjectionState::Selected => "profile selected",
        ProductPreferenceProjectionState::RecoveryRequired => "profile needs recovery",
        ProductPreferenceProjectionState::Unavailable => "unavailable",
    }
}

fn info_lines(popout: InfoPopout) -> Vec<SettingsLine> {
    popout
        .rows
        .into_iter()
        // Settings is where that row leads; it does not list it.
        .filter(|row| row.kind != InfoRowKind::OpenSettings)
        .map(|row| match row.kind {
            InfoRowKind::Header => SettingsLine::Header(row.label),
            InfoRowKind::Caption => SettingsLine::Caption(row.label),
            InfoRowKind::State { on } => SettingsLine::State {
                label: row.label,
                on,
            },
            kind => SettingsLine::Info {
                kind,
                label: row.label,
            },
        })
        .collect()
}

fn live_choice(label: &str, value: String, control: LiveControl) -> SettingsLine {
    SettingsLine::Choice {
        label: label.to_owned(),
        value,
        action: SettingsAction::Live(control),
    }
}

fn on_off_live(value: Option<bool>) -> String {
    match value {
        Some(true) => t("On").into(),
        Some(false) => t("Off").into(),
        None => t("Unknown").into(),
    }
}

/// SETTINGS-02: a popout's rows, with its first on/off fact (the radio)
/// as a live control.
fn live_info_lines(popout: InfoPopout, label: &str, control: LiveControl) -> Vec<SettingsLine> {
    let mut controlled = false;
    info_lines(popout)
        .into_iter()
        .map(|line| match line {
            SettingsLine::State { on, .. } if !controlled => {
                controlled = true;
                live_choice(label, on_off_live(on), control)
            }
            line => line,
        })
        .collect()
}

/// SETTINGS-02C: the networks in range. A secured network with no saved
/// connection asks for its passphrase.
fn wifi_lines(live: &LiveFacts) -> Vec<SettingsLine> {
    let mut lines = vec![SettingsLine::Header(t("Networks in range").into())];
    if let Some((what, typed)) = &live.prompt {
        lines.push(SettingsLine::Value {
            label: what.clone(),
            value: format!("{}|", "•".repeat(*typed)),
        });
        lines.push(SettingsLine::Caption(
            t("Type the passphrase. Enter connects, Escape cancels.").into(),
        ));
    }
    if live.wifi.is_empty() {
        lines.push(SettingsLine::Caption(
            if live.reading_wifi {
                t("Looking for networks…")
            } else {
                t("No network in range.")
            }
            .into(),
        ));
    }
    for (index, network) in live.wifi.iter().enumerate() {
        let label = format!(
            "{}{}  {} %",
            network.ssid,
            if network.secured { " (secured)" } else { "" },
            network.strength
        );
        let index = u8::try_from(index).ok();
        lines.push(match index {
            _ if network.active => SettingsLine::Value {
                label,
                value: t("Connected").into(),
            },
            Some(index) if network.can_connect_without_passphrase() => {
                live_choice(&label, t("Connect").into(), LiveControl::WifiConnect(index))
            }
            Some(index) => live_choice(
                &label,
                t("Enter password").into(),
                LiveControl::WifiPassword(index),
            ),
            None => SettingsLine::Value {
                label,
                value: t("Password needed").into(),
            },
        });
    }
    lines
}

/// SETTINGS-02: the battery or profile, the profile as a live control, and
/// keeping the session awake.
fn power_lines(facts: &SettingsFacts<'_>) -> Vec<SettingsLine> {
    let mut lines = info_lines(InfoPopout::battery(facts.power));
    lines.push(SettingsLine::Header(t("Power").into()));
    if let PowerSnapshot::Profile(profile) = facts.power {
        lines.push(live_choice(
            t("Power profile"),
            match profile {
                gnos_power::PowerProfile::PowerSaver => t("Power saver"),
                gnos_power::PowerProfile::Balanced => t("Balanced"),
                gnos_power::PowerProfile::Performance => t("Performance"),
            }
            .into(),
            LiveControl::PowerProfile,
        ));
    }
    lines.push(live_choice(
        t("Keep awake"),
        on_off_live(Some(facts.live.keep_awake)),
        LiveControl::KeepAwake,
    ));
    lines
}

#[cfg(feature = "component-lab")]
/// DICTATION-UX-02: the bubble's form and the companion's distance from
/// the pointer (operator choices of 2026-11-24).
#[cfg(feature = "component-lab")]
fn dictation_lines(p: &crate::surface_prefs::SurfacePrefs) -> Vec<SettingsLine> {
    use crate::dictation_bubble::BubbleForm;
    let step = |label: &'static str, value: String, s: SurfaceSetting| SettingsLine::Stepper {
        label: t(label).to_owned(),
        value,
        down: SettingsAction::Live(LiveControl::Surface(s, -1)),
        up: SettingsAction::Live(LiveControl::Surface(s, 1)),
    };
    let bubble = BubbleForm::CHOICES
        .get(p.dictation_bubble as usize)
        .map_or_else(|| p.dictation_bubble.to_string(), |o| t(o).to_owned());
    // S-005: the distance only applies to the companion bubble (form 0);
    // the other forms keep the row as a read-only fact, so the page keeps
    // its shape and no dead control is offered.
    let gap = format!("{} px", p.dictation_companion_gap_px);
    let distance = if p.dictation_bubble == 0 {
        step(
            "Companion's distance from the pointer", // i18n
            gap,
            SurfaceSetting::DictationCompanionGap,
        )
    } else {
        SettingsLine::Value {
            label: t("Companion's distance from the pointer").to_owned(),
            value: gap,
        }
    };
    vec![
        SettingsLine::Header(t("Dictation").into()),
        SettingsLine::Caption(
            t("The bubble shows what you dictate, on the screen where the pointer is. It never takes a click.").into(),
        ),
        step("Dictation bubble", bubble, SurfaceSetting::DictationBubble), // i18n
        distance,
    ]
}

/// BEHAVIOUR-01: how the surfaces answer the pointer, in one place: for
/// all of them, then module by module. Session is shown, not offered: it
/// opens on a click only.
#[cfg(feature = "component-lab")]
fn behaviour_lines(
    p: &crate::surface_prefs::SurfacePrefs,
    thumbnail_apps: &[(String, Option<String>)],
) -> Vec<SettingsLine> {
    use SurfaceSetting as S;
    let b = &p.behaviour;
    let switch = |label: &'static str, on: bool, s: S| {
        live_choice(t(label), on_off(Some(on)), LiveControl::Surface(s, 1))
    };
    let step = |label: &'static str, value: String, s: S| SettingsLine::Stepper {
        label: t(label).to_owned(),
        value,
        down: SettingsAction::Live(LiveControl::Surface(s, -1)),
        up: SettingsAction::Live(LiveControl::Surface(s, 1)),
    };
    let ms = |v: u32| format!("{v} ms");
    let timing = |module: u8| {
        let t = b
            .timing(module)
            .unwrap_or(crate::surface_prefs::Timing::new(0, 0));
        [
            step("Delay before it opens", ms(t.dwell_ms), S::Dwell(module)), // i18n
            step("Grace before it goes in", ms(t.grace_ms), S::Grace(module)), // i18n
        ]
    };
    let mut lines = vec![
        SettingsLine::Header(t("All surfaces").into()),
        step(
            "A surface the pointer opens over one you opened", // i18n
            t(p.surfaces_meeting.label()).to_owned(),
            S::SurfacesMeeting,
        ),
        switch(
            "Sliding along the Bar opens the neighbour at once", // i18n
            b.warm_handoff,
            S::WarmHandoff,
        ),
        switch(
            "Surfaces read where the pointer is heading", // i18n
            b.aim,
            S::Aim,
        ),
        step(
            "Busy pointer while an application starts, at most", // i18n
            if b.launch_feedback_s == 0 {
                t("Off").to_owned()
            } else {
                format!("{} s", b.launch_feedback_s)
            },
            S::LaunchFeedback,
        ),
    ];
    if b.aim {
        lines.extend([
            step(
                "Margin around a surface the pointer is heading to", // i18n
                format!("{} px", b.aim_slack_px),
                S::AimSlack,
            ),
            step(
                "Speed from which the pointer is heading somewhere", // i18n
                format!("{} px/s", b.aim_min_speed),
                S::AimSpeed,
            ),
            step(
                "How far back the pointer's heading is read", // i18n
                ms(b.aim_window_ms),
                S::AimWindow,
            ),
        ]);
    }
    lines.extend([
        SettingsLine::Header(t("Bar and Deck").into()),
        step(
            "Hold to lift a Bar module", // i18n
            ms(b.lift_press_ms),
            S::LiftPress,
        ),
        step(
            "Reach before a carried module hides", // i18n
            format!("{} px", b.hide_reach_px),
            S::HideReach,
        ),
        step(
            "Hover before the Deck's sheet opens", // i18n
            ms(b.sheet_dwell_ms),
            S::SheetDwell,
        ),
        step(
            "Edge that brings the hidden Deck back", // i18n
            format!("{} px", b.deck_reveal_strip_px),
            S::DeckRevealStrip,
        ),
        step(
            "Delay before the hidden Deck comes back", // i18n
            ms(b.deck_reveal_delay_ms),
            S::DeckRevealDelay,
        ),
        step(
            "Delay before the Deck hides again", // i18n
            ms(b.deck_hide_delay_ms),
            S::DeckHideDelay,
        ),
    ]);
    lines.extend([
        SettingsLine::Header(t("Workspaces panel").into()),
        step(
            "Opens", // i18n
            t(p.workspaces_open.label()).to_owned(),
            S::WorkspacesOpen,
        ),
    ]);
    if p.workspaces_open == crate::surface_prefs::PanelOpening::Hover {
        lines.extend(timing(0));
    }
    // WS-04: live thumbnails, and the applications never captured.
    lines.push(switch(
        "Live window thumbnails", // i18n
        p.thumbnails.live,
        S::ThumbnailsLive,
    ));
    if p.thumbnails.live {
        let r = p.thumbnails.refresh_ms;
        lines.push(step(
            "Thumbnails refresh every", // i18n
            if r < 1000 {
                format!("{r} ms")
            } else {
                format!("{} s", r / 1000)
            },
            S::ThumbnailRefresh,
        ));
        lines.push(SettingsLine::Caption(
            t("Taken only while the panel is out, kept in memory only, never while the session is locked.")
                .into(),
        ));
        lines.push(SettingsLine::Header(
            t("Applications shown as thumbnails").into(),
        ));
        for (index, (app, excluded_by)) in thumbnail_apps.iter().enumerate() {
            let Ok(index) = u8::try_from(index) else {
                break;
            };
            let value = match excluded_by {
                None => t("Shown").to_owned(),
                Some(entry) if entry == app => t("Not shown").to_owned(),
                Some(entry) => tf("Not shown ({entry})", &[("entry", entry)]),
            };
            lines.push(live_choice(
                app,
                value,
                LiveControl::Surface(S::ThumbnailApp(index), 1),
            ));
        }
        lines.push(SettingsLine::Caption(
            t("A window not shown keeps its application's icon. Password managers, authenticators and password prompts are not shown unless you say so.")
                .into(),
        ));
    }
    lines.extend([
        SettingsLine::Header(t("Dashboard").into()),
        switch(
            "Opens when the pointer rests on the clock", // i18n
            p.dashboard_on_hover,
            S::DashboardOnHover,
        ),
    ]);
    if p.dashboard_on_hover {
        lines.extend(timing(1));
    }
    lines.extend([
        SettingsLine::Header(t("Tray menus").into()),
        switch(
            "Open when the pointer rests on their icon", // i18n
            b.tray_on_hover,
            S::TrayOnHover,
        ),
    ]);
    if b.tray_on_hover {
        lines.extend(timing(3));
    }
    lines.extend([
        SettingsLine::Header(t("Session").into()),
        SettingsLine::Value {
            label: t("Opens").to_owned(),
            value: t("On a click only").to_owned(),
        },
        SettingsLine::Caption(
            t("Its actions lock, suspend or turn the computer off: it never opens by passing over it.")
                .into(),
        ),
    ]);
    lines
}

/// Agnosix (Réglages › Bar): the modules' place rows and the Bar's display,
/// panels and beyond-v2 tracks, as the mockup's `page === 'bar'` branch.
#[cfg(feature = "component-lab")]
fn bar_lines(facts: &SettingsFacts) -> Vec<SettingsLine> {
    use crate::deck::modules::{DeckModuleId as D, DeckModules};
    use crate::product_preferences::BarEdgePreference;
    use crate::surface_prefs::{
        BarPanelOpenMode, BarPanelsMode, BarRevealMode, BarSpread, LogoAnim,
    };
    use SurfaceSetting as S;

    #[derive(Clone, Copy)]
    enum Target {
        Bar(BarModule),
        Deck(D),
        Both {
            bar: Option<BarModule>,
            deck: Option<D>,
        },
        None,
    }
    struct Def {
        label: &'static str,
        target: Target,
        required: bool,
        can_deck: bool,
    }
    let defs = [
        Def {
            label: "Workspaces",
            target: Target::Bar(BarModule::Workspaces),
            required: false,
            can_deck: true,
        },
        Def {
            label: "Active window",
            target: Target::Bar(BarModule::ActiveWindow),
            required: false,
            can_deck: false,
        },
        Def {
            label: "Tray",
            target: Target::Bar(BarModule::Tray),
            required: false,
            can_deck: true,
        },
        Def {
            label: "Clock",
            target: Target::Bar(BarModule::Clock),
            required: false,
            can_deck: true,
        },
        Def {
            label: "Quick settings",
            target: Target::Bar(BarModule::StatusIcons),
            required: false,
            can_deck: true,
        },
        Def {
            label: "Notifications",
            target: Target::Bar(BarModule::Notifications),
            required: false,
            can_deck: true,
        },
        Def {
            label: "Clipboard",
            target: Target::None,
            required: false,
            can_deck: true,
        },
        Def {
            label: "Session",
            target: Target::Bar(BarModule::Power),
            required: true,
            can_deck: true,
        },
        Def {
            label: "Dictation",
            target: Target::Deck(D::Dictation),
            required: false,
            can_deck: true,
        },
        Def {
            label: "Settings",
            target: Target::Both {
                bar: Some(BarModule::Settings),
                deck: Some(D::Settings),
            },
            required: true,
            can_deck: true,
        },
        Def {
            label: "Applications",
            target: Target::Both {
                bar: Some(BarModule::Applications),
                deck: Some(D::AppStack),
            },
            required: true,
            can_deck: true,
        },
    ];

    let p = &facts.live.surfaces;
    let layout = facts
        .preferences
        .bar_overrides
        .modules
        .unwrap_or_else(default_module_layout);
    let raw = layout.groups();
    let filtered: Vec<Vec<BarModule>> = raw
        .iter()
        .map(|group| {
            group
                .iter()
                .copied()
                .filter(|m| *m != BarModule::Logo)
                .collect()
        })
        .collect();
    let deck_order: Vec<D> = facts
        .deck_modules
        .map(|(modules, _)| modules.order().to_vec())
        .unwrap_or_else(|| DeckModules::default().order().to_vec());

    let place_of_bar = |m: BarModule| -> Option<(usize, usize)> {
        for (g, group) in filtered.iter().enumerate() {
            if let Some(i) = group.iter().position(|x| *x == m) {
                return Some((g, i));
            }
        }
        None
    };
    let place_of_deck = |m: D| -> Option<usize> { deck_order.iter().position(|x| *x == m) };

    let hint = |required: bool| {
        required.then(|| t("Always there: it moves, it is never taken off.").to_owned())
    };
    let option = |label: String, active: bool, disabled: bool, action: Option<SettingsAction>| {
        ModuleOption {
            label,
            active,
            disabled,
            action,
        }
    };

    let mut rows = Vec::new();
    for def in defs {
        let (bar_module, deck_module) = match def.target {
            Target::Bar(m) => (Some(m), None),
            Target::Deck(d) => (None, Some(d)),
            Target::Both { bar, deck } => (bar, deck),
            Target::None => (None, None),
        };
        let bar_pos = bar_module.and_then(place_of_bar);
        let deck_pos = deck_module.and_then(place_of_deck);
        let (place, zone, list_len, at, zone_in_zone) = if let Some((g, i)) = bar_pos {
            (0u8, Some(g), filtered[g].len(), i, true)
        } else if let Some(i) = deck_pos {
            (1u8, None, deck_order.len(), i, false)
        } else {
            (2u8, None, 0usize, usize::MAX, false)
        };
        let off = place == 2;
        let at = if off { isize::MAX } else { at as isize };
        let len = if off { 0isize } else { list_len as isize };
        let first = at <= 0 && (!zone_in_zone || zone == Some(0));
        let last = off || (at >= len.saturating_sub(1) && (!zone_in_zone || zone == Some(2)));

        let place_action = |choice: u8| -> Option<SettingsAction> {
            if choice == place {
                return None;
            }
            match choice {
                0 => bar_module.map(|m| SettingsAction::ModulePlace(m, 0)),
                1 => {
                    if let Some(d) = deck_module {
                        if deck_pos.is_none() {
                            Some(SettingsAction::DeckModulePin(d))
                        } else {
                            None
                        }
                    } else {
                        bar_module.map(|m| SettingsAction::ModulePlace(m, 1))
                    }
                }
                2 => {
                    if let Some(m) = bar_module {
                        Some(SettingsAction::ModulePlace(m, 2))
                    } else if let Some(d) = deck_module {
                        d.removable().then_some(SettingsAction::DeckModulePin(d))
                    } else {
                        None
                    }
                }
                _ => None,
            }
        };
        let place_opts = vec![
            option(t("Bar").to_owned(), place == 0, false, place_action(0)),
            option(
                t("Deck").to_owned(),
                place == 1,
                !def.can_deck,
                if def.can_deck { place_action(1) } else { None },
            ),
            option(
                t("Off").to_owned(),
                place == 2,
                def.required,
                if def.required { None } else { place_action(2) },
            ),
        ];
        let zone_disabled = place != 0;
        let zone_opts = ["Start", "Centre", "End"]
            .iter()
            .enumerate()
            .map(|(i, label)| {
                option(
                    t(label).to_owned(),
                    !zone_disabled && zone == Some(i),
                    zone_disabled,
                    if zone_disabled {
                        None
                    } else {
                        bar_module.map(|m| SettingsAction::ModuleZone(m, i as u8))
                    },
                )
            })
            .collect();
        let up = (!first)
            .then(|| {
                if let Some(m) = bar_module {
                    bar_pos.map(|_| SettingsAction::ModuleOrder(m, -1))
                } else {
                    deck_module
                        .and_then(|d| deck_pos.map(|_| SettingsAction::DeckModuleOrder(d, -1)))
                }
            })
            .flatten();
        let down = (!last)
            .then(|| {
                if let Some(m) = bar_module {
                    bar_pos.map(|_| SettingsAction::ModuleOrder(m, 1))
                } else {
                    deck_module
                        .and_then(|d| deck_pos.map(|_| SettingsAction::DeckModuleOrder(d, 1)))
                }
            })
            .flatten();
        rows.push(SettingsLine::ModuleRow {
            label: t(def.label).to_owned(),
            hint: hint(def.required),
            place: place_opts,
            zone: zone_opts,
            zone_disabled,
            up,
            down,
        });
    }

    let seg =
        |label: &str, hint: Option<&str>, options: Vec<SegmentOption>| SettingsLine::Segment {
            label: label.to_owned(),
            hint: hint.map(str::to_owned),
            options,
        };
    let choice = |label: String, active: bool, setting: S, index: usize| SegmentOption {
        label,
        active,
        action: SettingsAction::Live(LiveControl::SurfaceChoice(setting, index as u8)),
    };
    let slider = |label: &str, value: String, fraction: f32, setting: S, disabled: bool| {
        SettingsLine::Slider {
            label: label.to_owned(),
            hint: None,
            value,
            fraction: fraction.clamp(0.0, 1.0),
            down: SettingsAction::Live(LiveControl::Surface(setting, -1)),
            up: SettingsAction::Live(LiveControl::Surface(setting, 1)),
            compact: false,
            disabled,
        }
    };
    let toggle = |label: &str, hint: Option<&str>, on: bool, setting: S| SettingsLine::Toggle {
        label: label.to_owned(),
        hint: hint.map(str::to_owned),
        on,
        action: SettingsAction::Live(LiveControl::Surface(setting, 1)),
    };

    let mut lines = vec![
        SettingsLine::Group(t("Modules").into()),
        // Module rows come before the group's remaining controls.
    ];
    // The group contains the module rows; the mockup places them directly
    // under the "Modules" heading.
    lines.extend(rows);
    let edge_index = match facts.preferences.bar_edge {
        Some(BarEdgePreference::Top) => 1,
        Some(BarEdgePreference::Right) => 2,
        Some(BarEdgePreference::Bottom) => 3,
        Some(BarEdgePreference::Left) | None => 0,
    };
    lines.push(seg(
        t("Spread"),
        Some(t("In zones: start, centre and end, the free space between them. Justified: the modules evenly spaced over the whole length.")),
        BarSpread::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| choice(t(v.label()).to_owned(), p.bar.spread == *v, S::BarSpread, i))
            .collect(),
    ));
    lines.push(SettingsLine::Group(t("Display").into()));
    lines.push(seg(
        t("Bar side"),
        None,
        ["Left", "Top", "Right", "Bottom"]
            .iter()
            .enumerate()
            .map(|(i, label)| SegmentOption {
                label: t(label).to_owned(),
                active: edge_index == i,
                action: SettingsAction::Live(LiveControl::BarSide(i as u8)),
            })
            .collect(),
    ));
    lines.push(slider(
        t("Bar thickness"),
        format!("{} px", p.bar.thickness_px),
        (p.bar.thickness_px as f32 - 40.0) / 32.0,
        S::BarThickness,
        false,
    ));
    lines.push(seg(
        t("Display"),
        None,
        BarRevealMode::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| choice(t(v.label()).to_owned(), p.bar.reveal == *v, S::BarReveal, i))
            .collect(),
    ));
    let hover_only = p.bar.reveal == BarRevealMode::Hover;
    lines.push(toggle(
        t("Reserve its space"),
        Some(t("On hover only: windows leave its band.")),
        p.bar.reveal_reserves,
        S::BarRevealReserves,
    ));
    lines.push(slider(
        t("Delay before hiding"),
        format!("{} ms", p.bar.hide_ms),
        p.bar.hide_ms as f32 / 2000.0,
        S::BarHideMs,
        !hover_only,
    ));
    lines.push(SettingsLine::Group(t("Panels").into()));
    lines.push(seg(
        t("Module panels"),
        Some(t("One envelope glides from one module to the next and changes its content; one panel per module comes out afresh.")),
        BarPanelsMode::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| choice(t(v.label()).to_owned(), p.bar.panels == *v, S::BarPanels, i))
            .collect(),
    ));
    lines.push(seg(
        t("Open a panel"),
        None,
        BarPanelOpenMode::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| {
                choice(
                    t(v.label()).to_owned(),
                    p.bar.panel_open == *v,
                    S::BarPanelOpen,
                    i,
                )
            })
            .collect(),
    ));
    lines.push(slider(
        t("Hover delay"),
        format!("{} ms", p.bar.panel_dwell_ms),
        p.bar.panel_dwell_ms as f32 / 800.0,
        S::BarPanelDwellMs,
        p.bar.panel_open != BarPanelOpenMode::Hover,
    ));
    lines.push(toggle(
        t("Panels snap to the corner"),
        Some(t(
            "A panel stands at its module; near a corner, it fuses with it.",
        )),
        p.bar.corner_snap,
        S::CornerSnap,
    ));
    lines.push(slider(
        t("Snap distance"),
        format!("{} px", p.bar.corner_snap_px),
        p.bar.corner_snap_px as f32 / 120.0,
        S::CornerSnapPx,
        !p.bar.corner_snap,
    ));
    lines.push(toggle(
        t("Panel glide"),
        Some(t("From one module to the next, the panel glides on its springs and its content passes; off: a cut. Instant with reduced motion.")),
        p.bar.env_glide,
        S::EnvGlide,
    ));
    lines.push(SettingsLine::Group(t("Beyond the v2").into()));
    lines.push(toggle(
        t("Modules as bumps"),
        Some(t(
            "The module hovered or open swells the matter; its panel is born out of the bump.",
        )),
        p.bar.bumps,
        S::BarBumps,
    ));
    lines.push(toggle(
        t("Direct manipulation"),
        Some(t("Dragging along the status module sets the volume (Shift: the brightness); the OSD is the module growing.")),
        p.bar.direct,
        S::BarDirect,
    ));
    lines.push(toggle(
        t("Budding modules"),
        Some(t("On hover, the status unfolds into its parts; its panel gathers them, and divides into them as it closes.")),
        p.bar.bud,
        S::BarBud,
    ));
    lines.push(toggle(
        t("Drops"),
        Some(t(
            "The tray’s apps hang as drops; a notification that leaves falls into the centre.",
        )),
        p.bar.drops,
        S::BarDrops,
    ));
    lines.push(seg(
        t("Cube animation"),
        Some(t("When the session opens, the Session button’s cube lifts its lid or turns a sixth of a turn.")),
        LogoAnim::ALL
            .iter()
            .enumerate()
            .map(|(i, v)| choice(t(v.label()).to_owned(), p.bar.logo_anim == *v, S::LogoAnim, i))
            .collect(),
    ));
    lines
}

/// ADR-001: the Advanced page, by group. This increment lands the
/// Extrusion group's material spring (the shells' analytic spring through
/// `in-gnu6-core`); the matter and frame groups follow in their own MRs and
/// the extrusion-only render controls stay web-only with the extrusion.
#[cfg(feature = "component-lab")]
/// ADR-025: the mockup's Mouvements page — the retile of a launch, then
/// every declared flight contract by its two ends: duration, path and turn
/// over the declared contract (an override, never a redefinition).
#[cfg(feature = "component-lab")]
fn motion_lines(p: &crate::surface_prefs::SurfacePrefs) -> Vec<SettingsLine> {
    use crate::motion_contracts::{ContractPath, ContractTurn};
    use SurfaceSetting as S;
    let place = |end: &str| -> String {
        if end == "*" {
            t("anywhere").to_owned()
        } else {
            end.replace('*', t("any"))
        }
    };
    let flights: Vec<_> = crate::motion_contracts::MotionRegistry::defaults()
        .flights()
        .cloned()
        .collect();
    let resolved = p.resolved_flights();
    let mut lines = vec![SettingsLine::Slider {
        label: t("Retile on launch").into(),
        hint: Some(
            t("The windows already there slide into place before the card touches down; the retile always ends 40 ms before the landing. 0: a jump.")
                .into(),
        ),
        value: format!("{} ms", p.motion_retile_ms),
        fraction: (p.motion_retile_ms as f32 / crate::motion_contracts::RETILE_MAX_MS as f32)
            .clamp(0.0, 1.0),
        down: SettingsAction::Live(LiveControl::Surface(S::MotionRetile, -1)),
        up: SettingsAction::Live(LiveControl::Surface(S::MotionRetile, 1)),
        compact: false,
        disabled: false,
    }];
    for (index, base) in flights.iter().enumerate() {
        let Ok(index_u8) = u8::try_from(index) else {
            break;
        };
        let current = resolved.get(index).cloned().unwrap_or_else(|| base.clone());
        let key = base.key();
        lines.push(SettingsLine::Group(format!(
            "{} → {}",
            place(base.from),
            place(base.to)
        )));
        if p.motion_overridden(&key) {
            lines.push(SettingsLine::Choice {
                label: t("Reset this contract").into(),
                value: t("Reset").into(),
                action: SettingsAction::Live(LiveControl::MotionReset(index_u8)),
            });
        }
        lines.push(SettingsLine::Slider {
            label: t("Duration").into(),
            hint: None,
            value: format!("{:.0} ms", current.dur_ms),
            fraction: ((current.dur_ms - crate::motion_contracts::DURATION_MIN_MS)
                / (crate::motion_contracts::DURATION_MAX_MS
                    - crate::motion_contracts::DURATION_MIN_MS))
                .clamp(0.0, 1.0),
            down: SettingsAction::Live(LiveControl::Surface(S::MotionDuration(index_u8), -1)),
            up: SettingsAction::Live(LiveControl::Surface(S::MotionDuration(index_u8), 1)),
            compact: true,
            disabled: false,
        });
        lines.push(SettingsLine::Segment {
            label: t("Path").into(),
            hint: None,
            options: vec![
                SegmentOption {
                    label: t("Straight").into(),
                    active: current.path == ContractPath::Straight,
                    action: SettingsAction::Live(LiveControl::SurfaceChoice(
                        S::MotionPath(index_u8),
                        0,
                    )),
                },
                SegmentOption {
                    label: t("Arc").into(),
                    active: current.path == ContractPath::Arc,
                    action: SettingsAction::Live(LiveControl::SurfaceChoice(
                        S::MotionPath(index_u8),
                        1,
                    )),
                },
            ],
        });
        lines.push(SettingsLine::Segment {
            label: t("Turn").into(),
            hint: None,
            options: ContractTurn::ALL
                .iter()
                .enumerate()
                .map(|(choice, turn)| SegmentOption {
                    label: match turn {
                        ContractTurn::None => t("None"),
                        ContractTurn::FlipX => t("Flipped"),
                        ContractTurn::FlipY => t("Tipped"),
                        ContractTurn::Fold => t("Folded"),
                    }
                    .to_owned(),
                    active: current.turn == *turn,
                    action: SettingsAction::Live(LiveControl::SurfaceChoice(
                        S::MotionTurn(index_u8),
                        choice as u8,
                    )),
                })
                .collect(),
        });
    }
    lines
}

/// ADR-025: the Contrôles page — the shortcut table by group (one chord
/// control per bind), the macros (name, Deck joker, a step chooser), the
/// commands and launchers, and the new-shortcut chooser. 93 controls on the
/// default facts: 79 `Shortcut`, 2 `Toggle`, 3 `Choice`, 9 `TextField`.
#[cfg(feature = "component-lab")]
fn controls_lines(
    p: &crate::surface_prefs::SurfacePrefs,
    prompt: Option<&(ShortcutTextField, String)>,
    hypr_conf: &str,
    gnosix_conf: &str,
) -> Vec<SettingsLine> {
    use crate::shortcuts::{ActionKind, DriftState, GROUPS};
    use LiveControl as L;
    let reg = p.shortcut_registry();
    let shown = |slot: ShortcutTextField, base: &str| -> String {
        match prompt {
            Some((active, typed)) if *active == slot => format!("{typed}▏"),
            _ => base.to_owned(),
        }
    };
    let block = {
        let dedicated = crate::shortcuts::read_block(gnosix_conf);
        if dedicated.found {
            dedicated
        } else {
            crate::shortcuts::read_block(hypr_conf)
        }
    };
    let mut live = crate::shortcuts::parse_binds(hypr_conf);
    live.extend(crate::shortcuts::parse_binds(gnosix_conf));
    let rows = crate::shortcuts::classify(&reg, &live);
    let count = |s: DriftState| rows.iter().filter(|r| r.state == s).count();
    let state_label = |s: DriftState| match s {
        DriftState::Owned => t("owned").to_owned(),
        DriftState::Adopted => t("adopted").to_owned(),
        DriftState::External => t("external").to_owned(),
        DriftState::Conflict => t("conflict").to_owned(),
        DriftState::Missing => t("missing").to_owned(),
    };
    let mut lines = vec![
        SettingsLine::Group(t("The signed block").into()),
        SettingsLine::BlockStatus {
            intact: block.intact,
            rev: block.rev,
            sig: block.sig.clone(),
        },
        SettingsLine::Button {
            label: t("Simulate a hand edit").into(),
            action: Some(SettingsAction::Live(L::ShortcutsSimulateHandEdit)),
            alt: true,
        },
        SettingsLine::Group(t("Drift from hyprland.conf").into()),
        SettingsLine::Counts {
            counts: crate::shortcuts::STATES
                .iter()
                .map(|s| (state_label(*s), count(*s)))
                .collect(),
        },
    ];
    for (drift_index, row) in rows
        .iter()
        .filter(|r| {
            matches!(
                r.state,
                DriftState::Conflict | DriftState::External | DriftState::Missing
            )
        })
        .enumerate()
    {
        let detail = match row.state {
            DriftState::Conflict => format!(
                "{} ({}).",
                t("Your file binds this shortcut differently from the table"),
                row.bind.as_ref().map_or_else(String::new, |b| {
                    reg.actions.get(&b.action).map_or_else(
                        || crate::shortcuts::action_label(&reg, &b.action),
                        |a| {
                            if a.kind == ActionKind::Launch {
                                format!("{} {}", t("Launch"), crate::shortcuts::app_name(&a.app))
                            } else {
                                crate::shortcuts::action_label(&reg, &b.action)
                            }
                        },
                    )
                })
            ),
            DriftState::External => t("A line of your file, outside the table.").to_owned(),
            _ => t("A shortcut of the table that Hyprland does not load.").to_owned(),
        };
        lines.push(SettingsLine::DriftCard {
            state: state_label(row.state),
            line: row.line(&reg).unwrap_or_default(),
            detail,
            primary: match row.state {
                DriftState::Conflict => t("Keep yours").to_owned(),
                _ => t("Adopt").to_owned(),
            },
            secondary: (row.state == DriftState::Conflict).then(|| t("Release").to_owned()),
            primary_action: u16::try_from(drift_index)
                .ok()
                .map(|i| SettingsAction::Live(L::ShortcutAdopt(i))),
            secondary_action: (row.state == DriftState::Conflict)
                .then(|| u16::try_from(drift_index).ok())
                .flatten()
                .map(|i| SettingsAction::Live(L::ShortcutRelease(i))),
        });
    }
    lines.push(SettingsLine::Spacer { height: 0.0 });
    lines.push(SettingsLine::Group(t("Receipts").into()));
    let stored = p.shortcut_receipts();
    if !stored.is_empty() {
        for receipt in stored {
            lines.push(SettingsLine::Receipt {
                at: receipt.at.clone(),
                text: format!(
                    "rev. {} · {} shortcuts · {} {} · {}",
                    receipt.rev,
                    receipt.n,
                    receipt.bad,
                    if receipt.bad > 1 {
                        t("conflicts")
                    } else {
                        t("conflict")
                    },
                    receipt.why
                ),
            });
        }
    } else if block.found {
        lines.push(SettingsLine::Receipt {
            at: chrono::Local::now().format("%H:%M:%S").to_string(),
            text: format!(
                "rev. {} · {} shortcuts · {} {} · {}",
                block.rev,
                reg.binds.len(),
                count(DriftState::Conflict) + count(DriftState::Missing),
                if count(DriftState::Conflict) + count(DriftState::Missing) > 1 {
                    t("conflicts")
                } else {
                    t("conflict")
                },
                t("start")
            ),
        });
    } else {
        lines.push(SettingsLine::Note(t("No receipt.").into()));
    }
    lines.push(SettingsLine::Spacer { height: 0.0 });
    lines.push(SettingsLine::Group(t("The table").into()));
    lines.push(SettingsLine::Search {
        value: t("Search: a name, an action, keys").into(),
    });
    for (group, label) in GROUPS {
        let mut started = false;
        for (index, bind) in reg.binds.iter().enumerate() {
            let Some(action) = reg.actions.get(&bind.action) else {
                continue;
            };
            if action.group != group {
                continue;
            }
            if !started {
                lines.push(SettingsLine::Group(t(label).into()));
                started = true;
            }
            let Ok(index_u16) = u16::try_from(index) else {
                break;
            };
            lines.push(SettingsLine::Shortcut {
                label: crate::shortcuts::action_label(&reg, &bind.action),
                chord: crate::shortcuts::chord_label(&bind.mods, &bind.key),
                state: None,
                action: SettingsAction::Live(L::ShortcutUnbind(index_u16)),
            });
        }
    }
    lines.push(SettingsLine::Group(t("Macros").into()));
    let macros: Vec<(String, crate::shortcuts::Action)> = reg
        .actions
        .iter()
        .filter(|(_, a)| a.kind == ActionKind::Macro)
        .map(|(id, a)| (id.clone(), a.clone()))
        .collect();
    for (index, (id, action)) in macros.iter().enumerate() {
        let Ok(index_u8) = u8::try_from(index) else {
            break;
        };
        let slot = ShortcutTextField::MacroName(index_u8);
        lines.push(SettingsLine::TextField {
            label: t("Macro name").into(),
            value: shown(slot, &action.name),
            action: Some(SettingsAction::Live(L::ShortcutText(slot))),
        });
        for step in &action.steps {
            lines.push(SettingsLine::Value {
                label: t("Step").into(),
                value: crate::shortcuts::action_label(&reg, step),
            });
        }
        lines.push(SettingsLine::Toggle {
            label: t("Joker in the Deck").into(),
            hint: None,
            on: p.shortcut_joker(id),
            action: SettingsAction::Live(L::ShortcutJoker(index_u8)),
        });
        lines.push(SettingsLine::Choice {
            label: t("Add a step").into(),
            value: t("Add").into(),
            action: SettingsAction::Live(L::MacroStepAdd(index_u8)),
        });
    }
    lines.push(SettingsLine::Group(t("Commands").into()));
    for (index, (_, action)) in reg
        .actions
        .iter()
        .filter(|(_, a)| a.kind == ActionKind::Command)
        .enumerate()
    {
        let Ok(index_u8) = u8::try_from(index) else {
            break;
        };
        let name_slot = ShortcutTextField::CommandName(index_u8);
        lines.push(SettingsLine::TextField {
            label: t("Command name").into(),
            value: shown(name_slot, &action.name),
            action: Some(SettingsAction::Live(L::ShortcutText(name_slot))),
        });
        let cmd_slot = ShortcutTextField::CommandLine(index_u8);
        lines.push(SettingsLine::TextField {
            label: t("Command line").into(),
            value: shown(cmd_slot, &action.cmd),
            action: Some(SettingsAction::Live(L::ShortcutText(cmd_slot))),
        });
    }
    lines.push(SettingsLine::Group(t("Launchers").into()));
    for (index, action) in reg
        .actions
        .iter()
        .filter(|(_, a)| a.kind == ActionKind::Launch)
        .map(|(_, a)| a)
        .enumerate()
    {
        let Ok(index_u8) = u8::try_from(index) else {
            break;
        };
        let slot = ShortcutTextField::LauncherCmd(index_u8);
        lines.push(SettingsLine::TextField {
            label: format!(
                "{} · {}",
                t("Fallback command"),
                crate::shortcuts::app_name(&action.app)
            ),
            value: shown(slot, &action.cmd),
            action: Some(SettingsAction::Live(L::ShortcutText(slot))),
        });
    }
    lines.push(SettingsLine::Group(t("New shortcut").into()));
    lines.push(SettingsLine::Choice {
        label: t("Add a shortcut").into(),
        value: t("Add").into(),
        action: SettingsAction::Live(L::ShortcutAddNext),
    });
    lines.push(SettingsLine::Button {
        label: t("Write the block to gnosix.conf").into(),
        action: Some(SettingsAction::Live(L::ShortcutsWrite)),
        alt: false,
    });
    lines.push(SettingsLine::Button {
        label: t("Roll back gnosix.conf").into(),
        action: Some(SettingsAction::Live(L::ShortcutsRollback)),
        alt: false,
    });
    lines
}

fn advanced_lines(p: &crate::surface_prefs::SurfacePrefs) -> Vec<SettingsLine> {
    use crate::surface_prefs::{
        ExtrudeContent, ExtrudeStyle, HoleCorner, MaterialSpring, MatterRender,
    };
    use SurfaceSetting as S;
    let span = |value: f32, min: f32, max: f32| ((value - min) / (max - min)).clamp(0.0, 1.0);
    let slider = |label: &str,
                  hint: Option<&str>,
                  value: String,
                  fraction: f32,
                  setting: S,
                  disabled: bool| SettingsLine::Slider {
        label: label.to_owned(),
        hint: hint.map(str::to_owned),
        value,
        fraction: fraction.clamp(0.0, 1.0),
        down: SettingsAction::Live(LiveControl::Surface(setting, -1)),
        up: SettingsAction::Live(LiveControl::Surface(setting, 1)),
        compact: false,
        disabled,
    };
    let segment = |label: &str, hint: &str, options: Vec<SegmentOption>| SettingsLine::Segment {
        label: label.to_owned(),
        hint: Some(hint.to_owned()),
        options,
    };
    let option = |label: String, active: bool, setting: S, choice: usize| SegmentOption {
        label,
        active,
        action: SettingsAction::Live(LiveControl::SurfaceChoice(setting, choice as u8)),
    };
    let shape = &p.shape;
    let spring = &p.material_spring;
    let (stiffness, damping_tenths, mass_tenths) = spring.effective();
    let decimal = |tenths: u32| {
        if tenths.is_multiple_of(10) {
            format!("{}", tenths / 10)
        } else {
            format!("{:.1}", tenths as f32 / 10.0)
        }
    };
    let custom = spring.preset == MaterialSpring::Regle;
    let lines = vec![
        SettingsLine::Group(t("The matter").into()),
        slider(
            t("Fillet"),
            Some(t("Minimum radius of the outline hollows.")),
            format!("{} px", shape.joint_fillet_px),
            span(shape.joint_fillet_px as f32, 16.0, 32.0),
            S::ShapeJointFillet,
            false,
        ),
        slider(
            t("Round"),
            Some(t("Minimum radius of the bumps.")),
            format!("{} px", shape.round_px),
            span(shape.round_px as f32, 6.0, 12.0),
            S::Round,
            false,
        ),
        slider(
            t("Margin around the cards"),
            None,
            format!("{} px", shape.deck_gap_px),
            span(shape.deck_gap_px as f32, 4.0, 10.0),
            S::DeckGap,
            false,
        ),
        slider(
            t("Cards’ inset from the edge"),
            Some(t(
                "The gap between the screen’s edge and the foot of the cards.",
            )),
            format!("{} px", shape.deck_pad_px),
            span(shape.deck_pad_px as f32, 4.0, 24.0),
            S::DeckPad,
            false,
        ),
        SettingsLine::Group(t("Extrusion").into()),
        segment(
            t("Extrusion style"),
            t(
                "How a surface comes out of its module: neck and depth together, the depth first at the module’s width, or the neck along the edge first. Closing runs the same way back.",
            ),
            ExtrudeStyle::ALL
                .iter()
                .enumerate()
                .map(|(i, style)| {
                    option(
                        t(style.label()).to_owned(),
                        p.extrude_style == *style,
                        S::ExtrudeStyle,
                        i,
                    )
                })
                .collect(),
        ),
        segment(
            t("The content"),
            t("Carried by the edge of the growing matter, or uncovered in place. Never a fade."),
            ExtrudeContent::ALL
                .iter()
                .enumerate()
                .map(|(i, content)| {
                    option(
                        t(content.label()).to_owned(),
                        p.extrude_content == *content,
                        S::ExtrudeContent,
                        i,
                    )
                })
                .collect(),
        ),
        segment(
            t("Matter spring"),
            t("The shell’s springs, same units. Instant with reduced motion."),
            MaterialSpring::ALL
                .iter()
                .enumerate()
                .map(|(i, preset)| {
                    option(
                        t(preset.label()).to_owned(),
                        spring.preset == *preset,
                        S::MaterialSpringPreset,
                        i,
                    )
                })
                .collect(),
        ),
        slider(
            t("Stiffness"),
            None,
            stiffness.to_string(),
            span(stiffness as f32, 50.0, 1500.0),
            S::MaterialStiffness,
            !custom,
        ),
        slider(
            t("Damping"),
            None,
            decimal(damping_tenths),
            span(damping_tenths as f32 / 10.0, 0.0, 120.0),
            S::MaterialDamping,
            !custom,
        ),
        slider(
            t("Mass"),
            None,
            decimal(mass_tenths),
            span(mass_tenths as f32 / 10.0, 0.2, 5.0),
            S::MaterialMass,
            !custom,
        ),
        SettingsLine::Group(t("The frame").into()),
        slider(
            t("Frame thickness"),
            Some(t("The material around the screen, outside the Bar.")),
            format!("{} px", shape.frame_thickness_px),
            span(shape.frame_thickness_px as f32, 4.0, 24.0),
            S::FrameThickness,
            false,
        ),
        slider(
            t("Frame rounding"),
            Some(t("The radius of the hole's corners where windows live.")),
            format!("{} px", shape.frame_rounding_px),
            span(shape.frame_rounding_px as f32, 8.0, 40.0),
            S::FrameRounding,
            false,
        ),
        segment(
            t("Hole corners"),
            t(
                "Circular: an arc of a circle. Continuous: a superellipse, with no break in curvature.",
            ),
            [HoleCorner::Circular, HoleCorner::Continuous]
                .iter()
                .enumerate()
                .map(|(i, corner)| {
                    let label = match corner {
                        HoleCorner::Circular => t("Circular"),
                        HoleCorner::Continuous => t("Continuous"),
                    };
                    option(
                        label.to_owned(),
                        shape.hole_corner == *corner,
                        S::HoleCorner,
                        i,
                    )
                })
                .collect(),
        ),
        segment(
            t("Material rendering"),
            t(
                "WebGL: a shader paints the matter from the contour's field. SVG: the fallback, a cut path.",
            ),
            MatterRender::ALL
                .iter()
                .enumerate()
                .map(|(i, render)| {
                    option(
                        t(render.label()).to_owned(),
                        p.matter_render == *render,
                        S::MatterRender,
                        i,
                    )
                })
                .collect(),
        ),
    ];
    lines
}

/// ADR-008: the installed applications a window rule can name, in the
/// AppStack's order: entry id, visible name, and the window class the rule
/// matches (`StartupWMClass`, else the entry id's last segment).
pub fn wm_apps(
    runtime: &crate::product_runtime::ProductRuntime,
) -> Vec<crate::wm_options::WmAppInfo> {
    let mut apps: Vec<_> = runtime
        .installed_applications()
        .into_iter()
        .map(|item| {
            let id = item.reference.entry().as_str().to_owned();
            let class = item
                .startup_wm_class
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    id.trim_end_matches(".desktop")
                        .rsplit('.')
                        .next()
                        .unwrap_or(id.as_str())
                        .to_owned()
                });
            crate::wm_options::WmAppInfo {
                id,
                name: item.name,
                class,
            }
        })
        .collect();
    apps.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    apps
}

/// Q4 (M6): the installed applications in the AppStack's order (visible
/// name, then entry id), with the entry id the prefs hide by.
#[cfg(feature = "component-lab")]
pub fn appstack_catalog(runtime: &crate::product_runtime::ProductRuntime) -> Vec<(String, String)> {
    let mut apps: Vec<_> = runtime
        .installed_applications()
        .into_iter()
        .map(|item| (item.reference.entry().as_str().to_owned(), item.name))
        .collect();
    apps.sort_by(|left, right| {
        left.1
            .to_lowercase()
            .cmp(&right.1.to_lowercase())
            .then_with(|| left.0.cmp(&right.0))
    });
    apps
}

/// ADR-017: the Deck's look on the Deck page, as the mockup's Deck › Cartes,
/// Modules and Composition groups show it. The controls write the same
/// `DeckLookPrefs` the renderer reads; dependent rows disappear while their
/// switch is off (S-005), their stored values stay.
#[cfg(feature = "component-lab")]
fn deck_look_lines(
    p: &crate::surface_prefs::SurfacePrefs,
    o: &BarPreferenceOverrides,
    writable: bool,
) -> Vec<SettingsLine> {
    use crate::surface_prefs::{CardFace, CardForm, DeckComposition, ModuleForm};
    use SurfaceSetting as S;
    let d = &p.deck_look;
    let choice = |setting: S, index: usize| {
        SettingsAction::Live(LiveControl::SurfaceChoice(setting, index as u8))
    };
    let option = |label: String, active: bool, action: SettingsAction| SegmentOption {
        label,
        active,
        action,
    };
    let segment = |label: &str, hint: &str, options: Vec<SegmentOption>| SettingsLine::Segment {
        label: label.to_owned(),
        hint: Some(hint.to_owned()),
        options,
    };
    let slider = |label: &str, hint: Option<&str>, value: String, fraction: f32, setting: S| {
        SettingsLine::Slider {
            label: label.to_owned(),
            hint: hint.map(str::to_owned),
            value,
            fraction: fraction.clamp(0.0, 1.0),
            down: SettingsAction::Live(LiveControl::Surface(setting, -1)),
            up: SettingsAction::Live(LiveControl::Surface(setting, 1)),
            compact: hint.is_none(),
            disabled: false,
        }
    };
    let mut lines = vec![
        SettingsLine::Group(t("Cards").into()),
        segment(
            t("Card form"),
            t("A square tile, a playing card, or a tall tarot card bearing its name."),
            CardForm::ALL
                .iter()
                .enumerate()
                .map(|(i, form)| {
                    let label = match form {
                        CardForm::Tile => t("Tile"),
                        CardForm::Playing => t("Card"),
                        CardForm::Tarot => t("Tarot"),
                    };
                    option(
                        label.to_owned(),
                        d.card_form == *form,
                        choice(S::DeckCardForm, i),
                    )
                })
                .collect(),
        ),
    ];
    if d.card_form != CardForm::Tile {
        lines.push(segment(
            t("Card face"),
            t("A tile has no face."),
            CardFace::ALL
                .iter()
                .enumerate()
                .map(|(i, face)| {
                    let label = match face {
                        CardFace::Ivory => t("Ivory"),
                        CardFace::Dark => t("Dark"),
                    };
                    option(
                        label.to_owned(),
                        d.card_face == *face,
                        choice(S::DeckCardFace, i),
                    )
                })
                .collect(),
        ));
    }
    lines.push(slider(
        t("Card size"),
        None,
        format!("{} px", d.card_size_px),
        (d.card_size_px.saturating_sub(36) as f32) / 36.0,
        S::DeckCardSize,
    ));
    let magnify = o
        .deck
        .map_or(shell_defaults::DECK_MAGNIFY, |w| i64::from(w.magnify.get()));
    let mag_v = magnify as f32 / 100.0;
    let mag_value = if (mag_v * 10.0 - (mag_v * 10.0).round()).abs() < 1e-3 {
        format!("{mag_v:.1}")
    } else {
        format!("{mag_v:.2}")
    };
    if writable {
        lines.push(SettingsLine::Slider {
            label: t("Magnification on hover").into(),
            hint: None,
            value: mag_value,
            fraction: ((magnify as f32 - 100.0) / 120.0).clamp(0.0, 1.0),
            down: SettingsAction::Step(ShellStep::DeckMagnify, -1),
            up: SettingsAction::Step(ShellStep::DeckMagnify, 1),
            compact: true,
            disabled: false,
        });
    } else {
        lines.push(SettingsLine::Value {
            label: t("Magnification on hover").into(),
            value: tempo(magnify),
        });
    }
    lines.push(SettingsLine::Toggle {
        label: t("Name on hover").into(),
        hint: Some(t("A tab of the matter, over the hovered card, carries its name.").into()),
        on: d.card_tab,
        action: SettingsAction::Live(LiveControl::Surface(S::DeckCardTab, 1)),
    });
    if d.card_tab {
        lines.push(slider(
            t("Name height"),
            None,
            format!("{} px", d.tab_height_px),
            (d.tab_height_px.saturating_sub(18) as f32) / 22.0,
            S::DeckTabHeight,
        ));
    }
    lines.push(SettingsLine::Group(t("Modules").into()));
    lines.push(segment(
        t("Module form"),
        t("Round tokens, cards, or one token that lists them; “by room” picks tokens or the menu."),
        ModuleForm::ALL
            .iter()
            .enumerate()
            .map(|(i, form)| {
                let label = match form {
                    ModuleForm::Tokens => t("Tokens"),
                    ModuleForm::Cards => t("Cards"),
                    ModuleForm::Menu => t("Button + menu"),
                    ModuleForm::Context => t("By room"),
                };
                option(
                    label.to_owned(),
                    d.module_form == *form,
                    choice(S::DeckModuleForm, i),
                )
            })
            .collect(),
    ));
    if d.module_form != ModuleForm::Cards {
        lines.push(slider(
            t("Token size"),
            Some(t(
                "Of a card’s shorter side; never under the minimum target.",
            )),
            format!("{:.2}×", d.module_scale_bp as f32 / 100.0),
            (d.module_scale_bp.saturating_sub(40) as f32) / 60.0,
            S::DeckModuleScale,
        ));
        lines.push(SettingsLine::Toggle {
            label: t("Tokens stacked at rest").into(),
            hint: Some(
                t("They overlap and spread when the pointer, the keyboard or an open surface approaches.")
                    .into(),
            ),
            on: d.tok_stack,
            action: SettingsAction::Live(LiveControl::Surface(S::DeckTokStack, 1)),
        });
    }
    if d.module_form == ModuleForm::Context {
        lines.push(slider(
            t("Menu threshold"),
            Some(
                t("The share of the Deck the hand and the cache take before the modules move into the menu."),
            ),
            format!("{:.2}", d.ctx_share_bp as f32 / 100.0),
            (d.ctx_share_bp.saturating_sub(30) as f32) / 60.0,
            S::DeckCtxShare,
        ));
    }
    lines.push(SettingsLine::Group(t("Composition").into()));
    lines.push(segment(
        t("Composition of the hand"),
        t("The fan tilts the hand only; the module cards and the cache stay straight."),
        DeckComposition::ALL
            .iter()
            .enumerate()
            .map(|(i, composition)| {
                let label = match composition {
                    DeckComposition::Row => t("Row"),
                    DeckComposition::Fan => t("Fan"),
                };
                option(
                    label.to_owned(),
                    d.composition == *composition,
                    choice(S::DeckComposition, i),
                )
            })
            .collect(),
    ));
    if d.composition == DeckComposition::Fan {
        lines.push(slider(
            t("Fan arc"),
            None,
            format!("{:.2}", d.fan_arc_bp as f32 / 100.0),
            d.fan_arc_bp as f32 / 100.0,
            S::DeckFanArc,
        ));
        lines.push(slider(
            t("Maximum rotation"),
            None,
            format!("{}°", d.fan_rotation_deg),
            d.fan_rotation_deg as f32 / 20.0,
            S::DeckFanRotation,
        ));
        lines.push(slider(
            t("Centre lift"),
            None,
            format!("{} px", d.fan_lift_px),
            d.fan_lift_px as f32 / 30.0,
            S::DeckFanLift,
        ));
    }
    lines
}

/// ADR-018: what separates the Deck's groups (one segment).
#[cfg(feature = "component-lab")]
fn deck_groups_lines(p: &crate::surface_prefs::SurfacePrefs) -> Vec<SettingsLine> {
    use crate::surface_prefs::DeckGroups;
    let d = &p.deck_look;
    vec![
        SettingsLine::Group(t("Groups").into()),
        SettingsLine::Segment {
            label: t("Between the groups").into(),
            hint: Some(
                t("Between the hand, the module cards and the cache: a space, or a groove in the matter. Never a line.")
                    .into(),
            ),
            options: DeckGroups::ALL
                .iter()
                .enumerate()
                .map(|(i, group)| SegmentOption {
                    label: match group {
                        DeckGroups::Space => t("A space"),
                        DeckGroups::Groove => t("A groove"),
                    }
                    .to_owned(),
                    active: d.deck_groups == *group,
                    action: SettingsAction::Live(LiveControl::SurfaceChoice(
                        SurfaceSetting::DeckGroups,
                        i as u8,
                    )),
                })
                .collect(),
        },
    ]
}

/// Q4 (M6): the AppStack's behaviour on the Deck page, as the mockup puts
/// it there, then the applications it is shown.
#[cfg(feature = "component-lab")]
fn appstack_lines(
    p: &crate::surface_prefs::SurfacePrefs,
    apps: &[(String, String, bool)],
) -> Vec<SettingsLine> {
    use SurfaceSetting as S;
    let on_off = |on: bool| if on { t("On") } else { t("Off") }.to_owned();
    let a = &p.appstack;
    let mut lines = vec![
        SettingsLine::Header(t("AppStack").into()),
        live_choice(
            t("Close after launch"),
            on_off(a.close_on_launch),
            LiveControl::Surface(S::AppstackCloseOnLaunch, 1),
        ),
        live_choice(
            t("A press on the hand keeps it open"),
            on_off(a.keep_on_hand),
            LiveControl::Surface(S::AppstackKeepOnHand, 1),
        ),
        SettingsLine::Caption(
            t("For dropping a card from the hand and disarming it.").into(),
        ),
        live_choice(
            t("Mark open applications"),
            on_off(a.show_open),
            LiveControl::Surface(S::AppstackShowOpen, 1),
        ),
        SettingsLine::Caption(
            t("The armed mark is always there; this adds the open one. The Deck never shows what runs.")
                .into(),
        ),
        SettingsLine::Header(t("Shown in the AppStack").into()),
    ];
    for (index, (_, name, shown)) in apps.iter().enumerate() {
        if let Ok(index) = u8::try_from(index) {
            lines.push(live_choice(
                name,
                on_off(*shown),
                LiveControl::Surface(S::AppstackAppShown(index), 1),
            ));
        }
    }
    lines
}

/// SET-02A: what each surface shows (how each answers the pointer is
/// BEHAVIOUR-01's page).
#[cfg(feature = "component-lab")]
fn surface_lines(p: &crate::surface_prefs::SurfacePrefs) -> Vec<SettingsLine> {
    use SurfaceSetting as S;
    let on_off = |on: bool| if on { t("On") } else { t("Off") }.to_owned();
    let secs = |ms: u32| format!("{:.1} s", f64::from(ms) / 1000.0);
    let switch = |label: &'static str, on: bool, s: S| {
        live_choice(t(label), on_off(on), LiveControl::Surface(s, 1))
    };
    let step = |label: &'static str, value: String, s: S| SettingsLine::Stepper {
        label: t(label).to_owned(),
        value,
        down: SettingsAction::Live(LiveControl::Surface(s, -1)),
        up: SettingsAction::Live(LiveControl::Surface(s, 1)),
    };
    let pct = |p: u32| format!("{p} %");
    let mut lines = vec![
        SettingsLine::Header(t("On-screen display").into()),
        switch(
            "Show volume and brightness changes",
            p.osd_shown,
            S::OsdShown,
        ),
        step("Stays for", secs(p.osd_dwell_ms), S::OsdDwell), // i18n
        SettingsLine::Header(t("Session").into()),
        step(
            "Hold to log out, reboot or power off",
            secs(p.session_hold_ms),
            S::SessionHold,
        ),
        SettingsLine::Header(t("Dashboard").into()),
        step(
            "Width", // i18n
            format!("{} px", p.dashboard_width),
            S::DashboardWidth,
        ),
    ];
    for (i, tab) in crate::dashboard_panel::DashTab::ALL.iter().enumerate() {
        if let Ok(i) = u8::try_from(i) {
            lines.push(live_choice(
                tab.label(),
                on_off(!p.dashboard_hidden_tabs.contains(tab.slug())),
                LiveControl::Surface(S::DashboardTab(i), 1),
            ));
        }
    }
    lines.extend([
        SettingsLine::Header(t("Workspaces panel").into()),
        step(
            "View", // i18n
            t(p.workspaces_view.label()).to_owned(),
            S::WorkspacesView,
        ),
        step(
            "Miniature height", // i18n
            format!("{} px", p.workspaces_tile_px),
            S::WorkspacesTile,
        ),
        step(
            "Windows listed per workspace", // i18n
            p.workspaces_windows.to_string(),
            S::WorkspacesWindows,
        ),
        SettingsLine::Header(t("Desktop").into()),
        switch("Clock", p.desktop_clock, S::DesktopClock),
        step("Clock size", pct(p.clock_scale_pct), S::ClockScale), // i18n
        switch("Date under the clock", p.clock_date, S::ClockDate), // i18n
        switch("Seconds on the clock", p.clock_seconds, S::ClockSeconds), // i18n // i18n
        switch(
            "Audio visualiser",
            p.desktop_visualiser,
            S::DesktopVisualiser,
        ),
        step(
            "Visualiser size", // i18n
            pct(p.visualiser_scale_pct),
            S::VisualiserScale,
        ),
        SettingsLine::Header(t("Utilities tiles").into()),
    ]);
    let tiles_at = lines.len();
    let fit = &p.bar_fit;
    let mut fit_lines = vec![
        SettingsLine::Header(t("When the Bar is too short").into()),
        switch(
            "Hide the modules that do not fit", // i18n
            fit.hide_what_does_not_fit,
            S::BarFitHide,
        ),
        SettingsLine::Caption(t("Modules give way in this order:").into()),
    ];
    for (n, slug) in fit.order().into_iter().enumerate() {
        let Some(i) = crate::surface_prefs::BAR_MODULES
            .iter()
            .position(|(s, _)| *s == slug)
            .and_then(|i| u8::try_from(i).ok())
        else {
            continue;
        };
        let label = crate::surface_prefs::BAR_MODULES[usize::from(i)].1;
        fit_lines.push(step(label, format!("{}", n + 1), S::BarGiveWay(i)));
    }
    // Before the tiles: the Bar's section reads with the material.
    lines.splice(tiles_at - 1..tiles_at - 1, fit_lines);
    for (i, kind) in crate::utilities_panel::ToggleKind::ALL.iter().enumerate() {
        if let Ok(i) = u8::try_from(i) {
            lines.push(live_choice(
                kind.label(),
                on_off(p.tile_shown(kind.slug())),
                LiveControl::Surface(S::Tile(i), 1),
            ));
        }
    }
    lines.push(SettingsLine::Caption(
        t("Turning the visualiser off also stops its audio capture.").into(),
    ));
    lines
}

/// WALL-01: the wallpaper Gnosix draws on each output's desktop layer.
fn wallpaper_lines(live: &LiveFacts) -> Vec<SettingsLine> {
    let Some((enabled, name, fit, count, folder)) = &live.wallpaper else {
        return vec![SettingsLine::Caption(
            t("Reading the wallpaper settings…").into(),
        )];
    };
    let mut lines = vec![
        SettingsLine::Header(t("Wallpaper").into()),
        live_choice(
            t("Gnosix draws the wallpaper"),
            if *enabled { t("On") } else { t("Off") }.into(),
            LiveControl::WallpaperEnabled,
        ),
        SettingsLine::Stepper {
            label: t("Picture").into(),
            value: name.clone(),
            down: SettingsAction::Live(LiveControl::WallpaperPicture(-1)),
            up: SettingsAction::Live(LiveControl::WallpaperPicture(1)),
        },
        live_choice(t("Fit"), t(fit).into(), LiveControl::WallpaperFit),
        SettingsLine::Caption(tf(
            "{count} pictures in {folder}",
            &[("count", count), ("folder", folder)],
        )),
    ];
    if !enabled {
        lines.push(SettingsLine::Caption(
            t("While it is off, another program may draw the wallpaper.").into(),
        ));
    }
    lines
}

/// I18N-01: the shell's language.
fn language_lines(live: &LiveFacts) -> Vec<SettingsLine> {
    let name = |code: &str| {
        gnos_i18n::LANGUAGES
            .iter()
            .find(|(c, _)| *c == code)
            .map_or(code.to_owned(), |(_, n)| (*n).to_owned())
    };
    let value = match &live.language_choice {
        Some(code) => name(code),
        None => tf(
            "System ({language})",
            &[("language", &name(&live.language_active))],
        ),
    };
    let mut lines = vec![
        SettingsLine::Header(t("Language").into()),
        live_choice(t("Shell language"), value, LiveControl::Language),
        SettingsLine::Caption(
            t("Applies at once; a few texts follow at their next change.").into(),
        ),
        live_choice(t("Region"), region_value(live), LiveControl::Region),
        SettingsLine::Caption(t("Dates and time follow the region.").into()),
    ];
    lines.extend(keyboard_lines(&live.keyboard));
    lines
}

/// Q4 (M6): the region whose formats the shell follows. The names are
/// translated through the catalogue; the system's region stands when none was
/// chosen.
fn region_label(code: &str) -> &'static str {
    match code {
        "CA" => t("Canada"),
        "FR" => t("France"),
        "US" => t("United States"),
        "GB" => t("United Kingdom"),
        _ => t("Canada"),
    }
}

fn region_value(live: &LiveFacts) -> String {
    match &live.region_choice {
        Some(code) => region_label(code).to_owned(),
        None => tf(
            "System ({region})",
            &[("region", region_label(&live.region_active))],
        ),
    }
}

/// GNOSIX-INPUT-02: the keyboard layout the profile holds, a picker over
/// every layout `xkb` describes, and what the profile authority said of the
/// last change. Nothing here is written but through that authority.
fn keyboard_lines(keyboard: &crate::settings_keyboard::KeyboardFacts) -> Vec<SettingsLine> {
    let mut lines = vec![SettingsLine::Header(t("Keyboard").into())];
    if !keyboard.writable {
        lines.push(SettingsLine::Caption(
            t("This build cannot change the keyboard layout.").into(),
        ));
        return lines;
    }
    let current = match &keyboard.current {
        _ if keyboard.busy => t("Reading…").into(),
        None => t("Unknown: the profile authority is not available").into(),
        Some(None) => t("The compositor's own").into(),
        Some(Some(label)) => label.clone(),
    };
    let ready = keyboard.current.is_some() && !keyboard.busy;
    match &keyboard.picker {
        Some(picker) => {
            lines.push(live_choice(
                t("Keyboard layout"),
                current,
                LiveControl::KeyboardPicker,
            ));
            lines.push(SettingsLine::Value {
                label: t("Search").into(),
                value: format!("{}|", picker.query),
            });
            lines.push(SettingsLine::Caption(
                t("Type to filter. Enter takes the first, Escape closes.").into(),
            ));
            if let Some(error) = &picker.error {
                lines.push(SettingsLine::Caption(tf(
                    "The layout list cannot be read: {reason}",
                    &[("reason", error)],
                )));
            } else if picker.shown.is_empty() {
                lines.push(SettingsLine::Caption(t("No layout matches.").into()));
            }
            for (index, (label, is_current)) in picker.shown.iter().enumerate() {
                let Ok(index) = u8::try_from(index) else {
                    break;
                };
                lines.push(if *is_current {
                    SettingsLine::Value {
                        label: label.clone(),
                        value: t("Current").into(),
                    }
                } else if ready {
                    live_choice(label, t("Use").into(), LiveControl::KeyboardChoose(index))
                } else {
                    SettingsLine::Value {
                        label: label.clone(),
                        value: String::new(),
                    }
                });
            }
            if picker.more > 0 {
                lines.push(SettingsLine::Caption(tf(
                    "{count} more: refine the search.",
                    &[("count", &picker.more.to_string())],
                )));
            }
        }
        None if ready => lines.push(live_choice(
            t("Keyboard layout"),
            current,
            LiveControl::KeyboardPicker,
        )),
        None => lines.push(SettingsLine::Value {
            label: t("Keyboard layout").into(),
            value: current,
        }),
    }
    if ready && matches!(keyboard.current, Some(Some(_))) {
        lines.push(live_choice(
            t("Use the compositor's layout"),
            t("Clear").into(),
            LiveControl::KeyboardClear,
        ));
    }
    if let Some(status) = &keyboard.status {
        lines.push(SettingsLine::Caption(status.clone()));
    }
    lines.push(SettingsLine::Caption(
        t("Your profile keeps it; a layout is kept only if it compiles.").into(),
    ));
    lines
}

/// APPS-01: one choice per role; a click moves to the next installed
/// application that can take it.
fn default_app_lines(live: &LiveFacts) -> Vec<SettingsLine> {
    use gnosix_application_catalog::defaults::DefaultRole;
    let mut lines = vec![SettingsLine::Header(t("Default applications").into())];
    for (index, role) in DefaultRole::ALL.iter().enumerate() {
        let (current, choices) = live.default_apps.get(index).cloned().unwrap_or((None, 0));
        let value = current.unwrap_or_else(|| t("None").into());
        let Ok(index) = u8::try_from(index) else {
            break;
        };
        lines.push(if choices > 0 {
            live_choice(t(role.label()), value, LiveControl::DefaultApp(index))
        } else {
            SettingsLine::Value {
                label: t(role.label()).to_owned(),
                value: tf("{value} (no other installed)", &[("value", &value)]),
            }
        });
    }
    lines.push(SettingsLine::Caption(
        t("Written to mimeapps.list: every application that opens files and links follows it.")
            .into(),
    ));
    lines
}

/// SETTINGS-03B: do not disturb, the toast life, critical notifications,
/// and one rule per application.
fn notification_lines(live: &LiveFacts) -> Vec<SettingsLine> {
    let prefs = &live.notification_prefs;
    let mut lines = vec![SettingsLine::Header(t("Notifications").into())];
    if let Some(owner) = &live.notification_service {
        lines.push(SettingsLine::Caption(tf(
            "Another program serves notifications ({owner}): these settings apply once Gnosix does.",
            &[("owner", owner)],
        )));
    }
    lines.push(live_choice(
        t("Do not disturb"),
        on_off_live(Some(live.do_not_disturb)),
        LiveControl::DoNotDisturb,
    ));
    lines.push(SettingsLine::Stepper {
        label: t("Toasts stay").into(),
        value: format!("{} s", prefs.toast_secs),
        down: SettingsAction::Live(LiveControl::NotificationToast(-1)),
        up: SettingsAction::Live(LiveControl::NotificationToast(1)),
    });
    lines.push(live_choice(
        t("Urgent ones through do not disturb"),
        if prefs.critical_through_dnd {
            t("On")
        } else {
            t("Off")
        }
        .into(),
        LiveControl::NotificationCritical,
    ));
    lines.push(SettingsLine::Header(t("Applications").into()));
    if live.notification_apps.is_empty() {
        lines.push(SettingsLine::Caption(
            t("Applications appear here once they have sent a notification.").into(),
        ));
    }
    for (index, app) in live.notification_apps.iter().enumerate() {
        if let Ok(index) = u8::try_from(index) {
            lines.push(live_choice(
                app,
                prefs.rule(app).label().into(),
                LiveControl::NotificationApp(index),
            ));
        }
    }
    lines.push(SettingsLine::Caption(
        t("Silent: no toast, kept in the centre. Off: not kept at all.").into(),
    ));
    lines
}

/// A delay, or "Off".
fn delay_label(secs: Option<u32>) -> String {
    match secs {
        None => t("Off").to_owned(),
        Some(_) => gnos_lock::minutes_label(secs),
    }
}

/// LOCK-01: every lock screen setting. They apply from the next lock (the
/// idle delay and lock-before-sleep apply at once).
fn lock_lines(config: &gnos_lock::LockConfig) -> Vec<SettingsLine> {
    use gnos_lock::LockSetting as S;
    let step = |label: &str, value: String, setting: S| SettingsLine::Stepper {
        label: label.to_owned(),
        value,
        down: SettingsAction::Live(LiveControl::Lock(setting, -1)),
        up: SettingsAction::Live(LiveControl::Lock(setting, 1)),
    };
    let toggle = |label: &str, on: bool, setting: S| {
        live_choice(
            label,
            if on { t("On") } else { t("Off") }.into(),
            LiveControl::Lock(setting, 1),
        )
    };
    vec![
        SettingsLine::Header(t("Lock style").into()),
        live_choice(
            t("Style"),
            match config.style {
                gnos_lock::LockStyle::Veil => t("Veil"),
                gnos_lock::LockStyle::Panel => t("Panel"),
                gnos_lock::LockStyle::Filter => t("Filter"),
            }
            .into(),
            LiveControl::Lock(S::Style, 1),
        ),
        SettingsLine::Caption(
            t("One style for every output, the same identity everywhere.").into(),
        ),
        SettingsLine::Caption(
            t("Veil: the full matter. Panel: the identity on a plaque. Filter: what was behind, blurred and tinted.")
                .into(),
        ),
        SettingsLine::Header(t("When it locks").into()),
        step(
            t("Lock after being idle"),
            delay_label(config.idle_lock_secs),
            S::IdleLock,
        ),
        toggle(
            t("Lock before sleep"),
            config.lock_before_sleep,
            S::LockBeforeSleep,
        ),
        step(
            t("Screens off after locking"),
            delay_label(config.screens_off_secs),
            S::ScreensOff,
        ),
        SettingsLine::Header(t("What it shows").into()),
        toggle(t("Clock"), config.show_clock, S::ShowClock),
        toggle(t("Date"), config.show_date, S::ShowDate),
        live_choice(
            t("Clock cycle"),
            match config.clock_24h {
                None => t("System"),
                Some(false) => "12 hour",
                Some(true) => "24 hour",
            }
            .into(),
            LiveControl::Lock(S::ClockCycle, 1),
        ),
        toggle(t("User name"), config.show_user, S::ShowUser),
        toggle(
            t("One dot per typed character"),
            config.show_typed_length,
            S::ShowTypedLength,
        ),
        SettingsLine::Header(t("Wrong passwords").into()),
        step(
            t("Attempts before waiting"),
            config.attempts_before_wait.to_string(),
            S::Attempts,
        ),
        step(t("Wait"), delay_label(Some(config.wait_secs)), S::Wait),
        SettingsLine::Caption(
            t("The message shown under the clock is set in the lock.json file for now.").into(),
        ),
    ]
}

/// SETTINGS-02: each display's and backlight's brightness, stepped 5 %.
fn display_lines(live: &LiveFacts) -> Vec<SettingsLine> {
    use gnos_utilities::{DisplaySetting as D, Side, rate_label, rotation_label, side_of};
    let mut lines = Vec::new();
    if let Some(secs) = live.display_revert_in {
        lines.push(SettingsLine::Header(
            t("Keep these display settings?").into(),
        ));
        lines.push(live_choice(
            t("Keep"),
            t("Keep").into(),
            LiveControl::DisplayKeep,
        ));
        lines.push(live_choice(
            t("Revert"),
            format!("in {secs} s"),
            LiveControl::DisplayRevert,
        ));
    }
    for (index, output) in live.displays.iter().enumerate() {
        let Ok(i) = u8::try_from(index) else {
            break;
        };
        let step = |label: &str, value: String, setting: D| SettingsLine::Stepper {
            label: label.to_owned(),
            value,
            down: SettingsAction::Live(LiveControl::Display(i, setting, -1)),
            up: SettingsAction::Live(LiveControl::Display(i, setting, 1)),
        };
        lines.push(SettingsLine::Header(if output.description.is_empty() {
            output.name.clone()
        } else {
            format!("{} · {}", output.name, output.description)
        }));
        lines.push(step(
            t("Resolution"),
            format!("{} × {}", output.mode.width, output.mode.height),
            D::Size,
        ));
        lines.push(step(
            t("Refresh rate"),
            rate_label(output.mode.refresh_mhz),
            D::Rate,
        ));
        lines.push(step(
            t("Scale"),
            format!("{:.0} %", output.scale * 100.0),
            D::Scale,
        ));
        lines.push(live_choice(
            t("Rotation"),
            rotation_label(output.transform),
            LiveControl::Display(i, D::Rotation, 1),
        ));
        if index > 0
            && let Some(first) = live.displays.first()
        {
            let side: Side = side_of(output, first);
            lines.push(live_choice(
                t("Position"),
                format!("{} {}", t(side.label()), first.name),
                LiveControl::Display(i, D::Position, 1),
            ));
        }
    }
    if !live.displays.is_empty() {
        lines.push(SettingsLine::Caption(
            t("A change applies at once and goes back by itself unless you keep it.").into(),
        ));
    }
    lines.push(SettingsLine::Header(t("Brightness").into()));
    if live.brightness.is_empty() {
        lines.push(SettingsLine::Caption(
            if live.reading_brightness {
                t("Reading the displays…")
            } else {
                t("No display reports its brightness (DDC/CI or a backlight).")
            }
            .into(),
        ));
    }
    for (index, (label, level)) in live.brightness.iter().enumerate() {
        let Ok(index) = u8::try_from(index) else {
            break;
        };
        lines.push(SettingsLine::Stepper {
            label: label.clone(),
            value: level.map_or("…".into(), |l| format!("{l} %")),
            down: SettingsAction::Live(LiveControl::Brightness(index, -1)),
            up: SettingsAction::Live(LiveControl::Brightness(index, 1)),
        });
    }
    lines
}

fn on_off(value: Option<bool>) -> String {
    match value {
        Some(true) => t("On").into(),
        Some(false) => t("Off").into(),
        None => t("Default").into(),
    }
}

/// MODS-01: the modules the hull booted from their manifests, and what the
/// mods folder holds (listed, never run).
fn plugin_lines(registry: &'static gnos_modules::Registry) -> Vec<SettingsLine> {
    let place = |p: gnos_modules::Place| match p {
        gnos_modules::Place::Bar => t("Bar"),
        gnos_modules::Place::WorkspaceManager => t("Workspace manager"),
        gnos_modules::Place::Desktop => t("Desktop"),
        gnos_modules::Place::Deck => t("Deck"),
    };
    let not_run = |r: &gnos_modules::Refusal| match r {
        gnos_modules::Refusal::NotNative => {
            t("Not run: third-party modules do not run yet").to_owned()
        }
        other => tf("Not run: {reason}", &[("reason", &other.to_string())]),
    };
    let mut lines = vec![
        SettingsLine::Header(t("Modules").into()),
        SettingsLine::Caption(t("Booted by the hull from their manifests.").into()),
    ];
    for m in &registry.booted {
        let places: Vec<&str> = m.places.iter().map(|p| place(*p)).collect();
        lines.push(SettingsLine::Value {
            label: t(m.name.as_str()).to_owned(),
            value: format!("{} · {}", places.join(", "), t("Native")),
        });
    }
    for (origin, refusal) in &registry.refused {
        lines.push(SettingsLine::Value {
            label: origin.label(),
            value: not_run(refusal),
        });
    }
    lines.push(SettingsLine::Header(t("Mods").into()));
    if let Some(dir) = gnos_modules::mods_dir() {
        lines.push(SettingsLine::Value {
            label: t("Folder").into(),
            value: dir.display().to_string(),
        });
    }
    if registry.found.is_empty() {
        lines.push(SettingsLine::Caption(
            t("No mods found. Third-party modules do not run yet.").into(),
        ));
    }
    for found in &registry.found {
        lines.push(SettingsLine::Value {
            label: found
                .manifest
                .as_ref()
                .map_or_else(|| found.origin.label(), |m| m.name.clone()),
            value: not_run(&found.refusal),
        });
    }
    lines
}

/// ADR-006 / ADR-007 / S-006: Réglages › Fenêtres — the eleven typed
/// Hyprland window options, the edge's resize switch and the focus frame.
#[cfg(feature = "component-lab")]
fn wm_lines(
    wm: &crate::wm_options::WmPrefs,
    apps: &[crate::wm_options::WmAppInfo],
    colour_prompt: Option<&(crate::wm_options::FrameField, String)>,
) -> Vec<SettingsLine> {
    use crate::wm_options::{FrameField as F, RuleField as RF, RuleWorkspace, WmOption as O};
    let options = &wm.options;
    let frame = &wm.frame;
    let mut lines = vec![
        SettingsLine::Header(t("Windows").into()),
        SettingsLine::Caption(
            t("These options are kept by Gnosix and applied to Hyprland's window layout.").into(),
        ),
    ];
    let mut group: Option<String> = None;
    for option in O::ALL {
        let current = t(option.group()).to_owned();
        if group.as_deref() != Some(current.as_str()) {
            lines.push(SettingsLine::Header(current.clone()));
            group = Some(current);
        }
        let label = t(option.label()).to_owned();
        let on_off = |on: bool| {
            if on {
                t("On").to_owned()
            } else {
                t("Off").to_owned()
            }
        };
        let value = match option {
            O::Layout => t(options.layout.label()).to_owned(),
            O::GapsIn => format!("{} px", options.gaps_in),
            O::GapsOut => format!("{} px", options.gaps_out),
            O::PreserveSplit => on_off(options.preserve_split),
            O::SmartSplit => on_off(options.smart_split),
            O::ForceSplit => t(options.force_split.label()).to_owned(),
            O::Mfact => format!("{:.2}", options.mfact),
            O::Orientation => t(options.orientation.label()).to_owned(),
            O::FollowMouse => t(options.follow_mouse.label()).to_owned(),
            O::DimInactive => on_off(options.dim_inactive),
            O::DimStrength => format!("{:.2}", options.dim_strength),
        };
        if option.is_stepper() {
            lines.push(SettingsLine::Stepper {
                label,
                value,
                down: SettingsAction::Live(LiveControl::Wm(option, -1)),
                up: SettingsAction::Live(LiveControl::Wm(option, 1)),
            });
        } else {
            lines.push(SettingsLine::Choice {
                label,
                value,
                action: SettingsAction::Live(LiveControl::Wm(option, 1)),
            });
        }
        if option == O::FollowMouse {
            lines.push(SettingsLine::Caption(t(options.follow_mouse.hint()).into()));
        }
        if option == O::DimStrength {
            lines.push(SettingsLine::Caption(
                t("The veil only applies while inactive windows are veiled.").into(),
            ));
        }
    }
    // ADR-007: the mockup's « Bord » then « Cadre de focus ».
    lines.push(SettingsLine::Header(t("Edge").into()));
    lines.push(SettingsLine::Choice {
        label: t(F::ResizeOnBorder.label()).to_owned(),
        value: if frame.resize_on_border {
            t("On")
        } else {
            t("Off")
        }
        .to_owned(),
        action: SettingsAction::Live(LiveControl::WmFrame(F::ResizeOnBorder, 1)),
    });
    lines.push(SettingsLine::Caption(
        t("From the keyboard: Super+Ctrl+arrows.").into(),
    ));
    lines.push(SettingsLine::Header(t("Focus frame").into()));
    lines.push(SettingsLine::Caption(
        t("The focus frame colours are written to Hyprland's active and inactive borders.").into(),
    ));
    if let Some((field, typed)) = colour_prompt {
        lines.push(SettingsLine::Value {
            label: format!("{} ({})", t("Colour"), t(field.label())),
            value: format!("{typed}|"),
        });
        lines.push(SettingsLine::Caption(
            t("Type a token name (primary, ink, tertiary, error, secondary ink, outline) or #rrggbb. Enter applies, Escape cancels.")
                .into(),
        ));
    }
    let colour_value = |c: crate::wm_options::FrameColor| format!("{} · {}", t(c.label()), c.hex());
    for field in [F::ActiveA, F::ActiveB, F::Angle, F::Inactive] {
        let label = t(field.label()).to_owned();
        let value = match field {
            F::ActiveA => colour_value(frame.active_a),
            F::ActiveB => colour_value(frame.active_b),
            F::Inactive => colour_value(frame.inactive),
            F::Angle => format!("{}°", frame.angle),
            F::ResizeOnBorder => unreachable!(),
        };
        if field.is_stepper() {
            lines.push(SettingsLine::Stepper {
                label,
                value,
                down: SettingsAction::Live(LiveControl::WmFrame(field, -1)),
                up: SettingsAction::Live(LiveControl::WmFrame(field, 1)),
            });
        } else {
            lines.push(SettingsLine::Choice {
                label,
                value,
                action: if matches!(field, F::ActiveA | F::ActiveB | F::Inactive) {
                    SettingsAction::Live(LiveControl::WmFrameColour(field))
                } else {
                    SettingsAction::Live(LiveControl::WmFrame(field, 1))
                },
            });
        }
    }
    // ADR-008: the mockup's « Règles d'application ».
    lines.push(SettingsLine::Header(t("Application rules").into()));
    lines.push(SettingsLine::Caption(
        t("One rule per application: floating, size, pin, workspace and silent launch.").into(),
    ));
    let on_off = |on: bool| if on { t("On") } else { t("Off") }.to_owned();
    for (index, rule) in wm.rules.iter().enumerate() {
        let Ok(index) = u16::try_from(index) else {
            break;
        };
        let name = apps
            .iter()
            .find(|app| app.id == rule.app)
            .map_or_else(|| rule.app.clone(), |app| app.name.clone());
        lines.push(SettingsLine::Header(tf(
            "Rule for {app}",
            &[("app", &name)],
        )));
        let step =
            |field: RF, dir: i8| SettingsAction::Live(LiveControl::WmRule(index, field, dir));
        lines.push(SettingsLine::Choice {
            label: t("Floating").into(),
            value: on_off(rule.float),
            action: step(RF::Float, 1),
        });
        if rule.float {
            lines.push(SettingsLine::Stepper {
                label: t("Width").into(),
                value: format!("{} px", rule.width),
                down: step(RF::Width, -1),
                up: step(RF::Width, 1),
            });
            lines.push(SettingsLine::Stepper {
                label: t("Height").into(),
                value: format!("{} px", rule.height),
                down: step(RF::Height, -1),
                up: step(RF::Height, 1),
            });
            lines.push(SettingsLine::Choice {
                label: t("Pinned").into(),
                value: on_off(rule.pin),
                action: step(RF::Pin, 1),
            });
        } else {
            lines.push(SettingsLine::Value {
                label: t("Width").into(),
                value: format!("{} px", rule.width),
            });
            lines.push(SettingsLine::Value {
                label: t("Height").into(),
                value: format!("{} px", rule.height),
            });
            lines.push(SettingsLine::Value {
                label: t("Pinned").into(),
                value: t("Off").into(),
            });
        }
        let workspace = match rule.ws {
            None => t("None").to_owned(),
            Some(RuleWorkspace::Number(n)) => n.to_string(),
            Some(RuleWorkspace::Special) => t("Special").to_owned(),
        };
        lines.push(SettingsLine::Choice {
            label: t("Workspace").into(),
            value: workspace,
            action: step(RF::Workspace, 1),
        });
        if rule.ws.is_some() {
            lines.push(SettingsLine::Choice {
                label: t("Launch without switching").into(),
                value: on_off(rule.silent),
                action: step(RF::Silent, 1),
            });
        } else {
            lines.push(SettingsLine::Value {
                label: t("Launch without switching").into(),
                value: t("Off").into(),
            });
        }
        lines.push(SettingsLine::Choice {
            label: t("Remove this rule").into(),
            value: t("Remove").into(),
            action: SettingsAction::Live(LiveControl::WmRuleRemove(index)),
        });
    }
    let free = apps
        .iter()
        .enumerate()
        .find(|(_, app)| !wm.rules.iter().any(|rule| rule.app == app.id));
    match free {
        Some((index, app)) => {
            if let Ok(index) = u16::try_from(index) {
                lines.push(SettingsLine::Choice {
                    label: t("New rule for").into(),
                    value: app.name.clone(),
                    action: SettingsAction::Live(LiveControl::WmRuleAdd(index)),
                });
            }
        }
        None if apps.is_empty() => lines.push(SettingsLine::Caption(
            t("No installed applications to make a rule for.").into(),
        )),
        None => lines.push(SettingsLine::Caption(
            t("Every installed application has a rule.").into(),
        )),
    }
    lines
}

pub fn page_lines(page: PageId, facts: &SettingsFacts<'_>) -> Vec<SettingsLine> {
    if let Some(reason) = page.missing_power() {
        return vec![SettingsLine::UnderConstruction {
            reason: reason.to_owned(),
        }];
    }
    let p = facts.preferences;
    let value = |label: &str, value: String| SettingsLine::Value {
        label: label.to_owned(),
        value,
    };
    match page {
        PageId::Appearance => {
            let motion = &facts.live.reduced_motion;
            let reduce = match motion.current {
                Some(ReducedMotionPreference::Reduce) => true,
                Some(ReducedMotionPreference::FollowSystem) | None => false,
            };
            let mut lines = vec![
                SettingsLine::Group(t("Appearance").into()),
                SettingsLine::Segment {
                    label: t("Reduced motion").into(),
                    hint: Some(if motion.busy {
                        t("Reading…").to_owned()
                    } else {
                        t("Always: flights, retiling and macros go straight to the point.")
                            .to_owned()
                    }),
                    options: vec![
                        SegmentOption {
                            label: t("Follow the system").into(),
                            active: !reduce,
                            action: SettingsAction::Live(LiveControl::ReducedMotionSet(false)),
                        },
                        SegmentOption {
                            label: t("Always").into(),
                            active: reduce,
                            action: SettingsAction::Live(LiveControl::ReducedMotionSet(true)),
                        },
                    ],
                },
                SettingsLine::Note(
                    t("The colour scheme is the material’s tint; the text scale follows gnosix.ds tokens (not adjustable here).")
                        .into(),
                ),
            ];
            #[cfg(feature = "component-lab")]
            {
                let m = &facts.live.surfaces.material;
                lines.push(SettingsLine::Group(t("The matter").into()));
                lines.push(SettingsLine::Segment {
                    label: t("Tint").into(),
                    hint: Some(t("Ivory: the light theme, over the whole lab.").into()),
                    options: crate::surface_prefs::Tint::APPEARANCE
                        .iter()
                        .enumerate()
                        .map(|(index, tint)| SegmentOption {
                            label: t(tint.appearance_label()).to_owned(),
                            active: m.tint == *tint,
                            action: SettingsAction::Live(LiveControl::SurfaceChoice(
                                SurfaceSetting::Tint,
                                index as u8,
                            )),
                        })
                        .collect(),
                });
                let opacity = format!("{:.2}", f32::from(m.shell_opacity_pct as u16) / 100.0);
                lines.push(SettingsLine::Slider {
                    label: t("Opacity").into(),
                    hint: Some(t("How much of the wallpaper shows through the material.").into()),
                    value: opacity,
                    fraction: ((f32::from(m.shell_opacity_pct as u16) / 100.0 - 0.3) / 0.7)
                        .clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::ShellOpacity,
                        -1,
                    )),
                    up: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::ShellOpacity, 1)),
                    compact: false,
                    disabled: false,
                });
                lines.push(SettingsLine::Slider {
                    label: t("Wallpaper blur").into(),
                    hint: None,
                    value: format!("{} px", m.blur_radius_px),
                    fraction: (m.blur_radius_px as f32 / 48.0).clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialBlurRadius,
                        -1,
                    )),
                    up: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialBlurRadius,
                        1,
                    )),
                    compact: true,
                    disabled: false,
                });
                lines.push(SettingsLine::Slider {
                    label: t("Edge light").into(),
                    hint: Some(t("The light line along the material’s outline.").into()),
                    value: format!("{:.2}", m.edge_light_bp as f32 / 100.0),
                    fraction: (m.edge_light_bp as f32 / 100.0).clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::EdgeLight, -1)),
                    up: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::EdgeLight, 1)),
                    compact: false,
                    disabled: false,
                });
                lines.push(SettingsLine::Group(t("The material").into()));
                let decimal = |hundredths: u32| {
                    let v = hundredths as f32 / 100.0;
                    if (v - v.round()).abs() < 0.005 {
                        format!("{}", v.round() as i32)
                    } else {
                        format!("{v:.2}")
                    }
                };
                lines.push(SettingsLine::Slider {
                    label: t("Light").into(),
                    hint: Some(
                        t("The rim of the matter that faces the light brightens. WebGL paint.")
                            .into(),
                    ),
                    value: decimal(m.light_pct),
                    fraction: (m.light_pct as f32 / 100.0).clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialLight,
                        -1,
                    )),
                    up: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialLight,
                        1,
                    )),
                    compact: false,
                    disabled: false,
                });
                lines.push(SettingsLine::Slider {
                    label: t("Light direction").into(),
                    hint: Some(t("0°: from above, clockwise.").into()),
                    value: format!("{}°", m.light_angle_deg),
                    fraction: (m.light_angle_deg as f32 / 360.0).clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::LightAngle,
                        -1,
                    )),
                    up: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::LightAngle, 1)),
                    compact: false,
                    disabled: false,
                });
                lines.push(SettingsLine::Slider {
                    label: t("Grain").into(),
                    hint: Some(
                        t("A grain fixed to the pixel, which does not move with the matter.")
                            .into(),
                    ),
                    value: decimal(m.grain_bp),
                    fraction: (m.grain_bp as f32 / 12.0).clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialGrain,
                        -1,
                    )),
                    up: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialGrain,
                        1,
                    )),
                    compact: false,
                    disabled: false,
                });
                lines.push(SettingsLine::Slider {
                    label: t("Glass").into(),
                    hint: Some(t("The rim bends what it shows, like a lens.").into()),
                    value: format!("{} px", m.glass_px),
                    fraction: (m.glass_px as f32 / 24.0).clamp(0.0, 1.0),
                    down: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialGlass,
                        -1,
                    )),
                    up: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::MaterialGlass,
                        1,
                    )),
                    compact: false,
                    disabled: false,
                });
            }
            lines
        }
        PageId::Bar => {
            #[cfg(feature = "component-lab")]
            {
                bar_lines(facts)
            }
            #[cfg(not(feature = "component-lab"))]
            {
                let o = &p.bar_overrides;
                let edge = format!(
                    "{} ({})",
                    match p.bar_edge {
                        Some(BarEdgePreference::Top) => t("Top"),
                        Some(BarEdgePreference::Right) => t("Right"),
                        Some(BarEdgePreference::Bottom) => t("Bottom"),
                        Some(BarEdgePreference::Left) => t("Left"),
                        None => t("Unknown"),
                    },
                    source(p.bar_edge_source)
                );
                let count = o
                    .workspace_count
                    .map_or(t("Default").into(), |c| c.get().to_string());
                let display = o
                    .workspace_display
                    .map_or(t("Default").into(), |m| format!("{m:?}"));
                #[cfg(feature = "component-lab")]
                let bar_locked = facts.live.surfaces.bar_layout_locked;
                #[cfg(not(feature = "component-lab"))]
                let bar_locked = false;
                let bar_writable = facts.profile_writes && facts.profile_ready && !bar_locked;
                let mut lines = vec![SettingsLine::Header(t("Bar").into())];
                if facts.profile_writes && facts.profile_ready {
                    let choice = |label: &str, value: String, action| SettingsLine::Choice {
                        label: label.to_owned(),
                        value,
                        action,
                    };
                    lines.extend([
                        choice(t("Edge"), edge, SettingsAction::CycleEdge),
                        choice(
                            t("Always visible"),
                            on_off(o.persistent),
                            SettingsAction::CyclePersistent,
                        ),
                        choice(
                            t("Show on hover"),
                            on_off(o.show_on_hover),
                            SettingsAction::CycleShowOnHover,
                        ),
                        choice(
                            t("Reserve space when shown"),
                            on_off(o.reveal_reserves),
                            SettingsAction::CycleRevealReserves,
                        ),
                        SettingsLine::Stepper {
                            label: t("Workspaces shown").into(),
                            value: count,
                            down: SettingsAction::WorkspaceCountDown,
                            up: SettingsAction::WorkspaceCountUp,
                        },
                        choice(
                            t("Workspace display"),
                            display,
                            SettingsAction::CycleWorkspaceDisplay,
                        ),
                        choice(
                            t("Compact tray"),
                            on_off(o.tray_compact),
                            SettingsAction::CycleTrayCompact,
                        ),
                    ]);
                    lines.extend(shell_lines(o, bar_writable));
                } else {
                    lines.extend([
                        value(t("Edge"), edge),
                        value(t("Always visible"), on_off(o.persistent)),
                        value(t("Show on hover"), on_off(o.show_on_hover)),
                        value(t("Reserve space when shown"), on_off(o.reveal_reserves)),
                        value(t("Workspaces shown"), count),
                        value(t("Workspace display"), display),
                        value(t("Compact tray"), on_off(o.tray_compact)),
                    ]);
                    lines.extend(shell_lines(o, bar_writable));
                }
                #[cfg(feature = "component-lab")]
                {
                    let locked = facts.live.surfaces.bar_layout_locked;
                    lines.push(live_choice(
                        t("Lock the Bar layout"),
                        if locked { t("On") } else { t("Off") }.into(),
                        LiveControl::Surface(SurfaceSetting::BarLayoutLocked, 1),
                    ));
                    lines.push(SettingsLine::Caption(
                        t("Locked: dragging and Shift+arrows keep the modules where they are.")
                            .into(),
                    ));
                }
                lines.push(value(
                    t("Profile"),
                    facts
                        .profile_status
                        .map_or_else(|| projection(p.projection_state).to_owned(), str::to_owned),
                ));
                lines.push(SettingsLine::Caption(if !facts.profile_writes {
                    t("Read-only here: this build has no profile client to write.").into()
                } else if facts.profile_ready {
                    t("A click steps a value; each change goes to your profile authority.").into()
                } else {
                    t("Waiting for the profile authority; values are read-only meanwhile.").into()
                }));
                lines
            }
        }
        PageId::Deck => {
            // The profile controls render as controls where the profile
            // client is compiled in (the Agnosix Deck page), even while the
            // authority is still loading; a build without it shows values.
            let controls = facts.profile_writes;
            let mut lines = Vec::new();
            #[cfg(feature = "component-lab")]
            {
                let surfaces = &facts.live.surfaces;
                lines.extend(deck_place_lines(
                    p.bar_edge,
                    &p.bar_overrides,
                    Some(surfaces.deck_look.reserve_deck),
                    controls,
                ));
                lines.extend(deck_look_lines(surfaces, &p.bar_overrides, controls));
                lines.extend(deck_wave_lines(&p.bar_overrides, controls));
                lines.extend(deck_groups_lines(surfaces));
                if let Some((modules, store_writable)) = facts.deck_modules {
                    lines.extend(deck_module_lines(modules, store_writable));
                }
                lines.extend(appstack_lines(surfaces, &facts.live.appstack_apps));
            }
            #[cfg(not(feature = "component-lab"))]
            {
                lines.extend(deck_place_lines(
                    p.bar_edge,
                    &p.bar_overrides,
                    None,
                    controls,
                ));
                lines.extend(deck_wave_lines(&p.bar_overrides, controls));
                if let Some((modules, store_writable)) = facts.deck_modules {
                    lines.extend(deck_module_lines(modules, store_writable));
                }
            }
            lines.push(value(
                t("Profile"),
                facts
                    .profile_status
                    .map_or_else(|| projection(p.projection_state).to_owned(), str::to_owned),
            ));
            lines.push(SettingsLine::Caption(
                t("The Deck's magnification wave; each value stays within a range that keeps it coherent.")
                    .into(),
            ));
            lines
        }
        PageId::Network => {
            let mut lines = live_info_lines(
                InfoPopout::network(facts.network),
                t("Wi-Fi"),
                LiveControl::Wifi,
            );
            lines.extend(wifi_lines(facts.live));
            lines
        }
        PageId::Bluetooth => {
            let mut lines = live_info_lines(
                InfoPopout::bluetooth(facts.bluetooth),
                t("Bluetooth"),
                LiveControl::Bluetooth,
            );
            lines.push(SettingsLine::Header(t("Paired devices").into()));
            if facts.live.bluetooth.is_empty() {
                lines.push(SettingsLine::Caption(t("No paired device.").into()));
            }
            for (index, (alias, connected)) in facts.live.bluetooth.iter().enumerate() {
                if let Ok(index) = u8::try_from(index) {
                    lines.push(live_choice(
                        alias,
                        if *connected {
                            t("Disconnect")
                        } else {
                            t("Connect")
                        }
                        .into(),
                        LiveControl::BluetoothDevice(index),
                    ));
                }
            }
            lines.push(SettingsLine::Caption(
                t("Pairing a new device is not yet offered (it needs a pairing agent).").into(),
            ));
            lines
        }
        PageId::Power => power_lines(facts),
        PageId::Audio => audio_lines(facts.audio),
        PageId::Display => display_lines(facts.live),
        PageId::Lock => lock_lines(&facts.live.lock),
        PageId::Notifications => notification_lines(facts.live),
        PageId::Apps => default_app_lines(facts.live),
        PageId::LanguageAndRegion => language_lines(facts.live),
        PageId::WallpaperAndStyle => wallpaper_lines(facts.live),
        #[cfg(feature = "component-lab")]
        PageId::Surfaces => surface_lines(&facts.live.surfaces),
        #[cfg(not(feature = "component-lab"))]
        PageId::Surfaces => unreachable!("answered by missing_power"),
        #[cfg(feature = "component-lab")]
        PageId::Behaviour => behaviour_lines(&facts.live.surfaces, &facts.live.thumbnail_apps),
        #[cfg(not(feature = "component-lab"))]
        PageId::Behaviour => unreachable!("answered by missing_power"),
        #[cfg(feature = "component-lab")]
        PageId::Dictation => dictation_lines(&facts.live.surfaces),
        #[cfg(not(feature = "component-lab"))]
        PageId::Dictation => unreachable!("answered by missing_power"),
        PageId::Plugins => plugin_lines(crate::modules::registry()),
        #[cfg(feature = "component-lab")]
        PageId::Advanced => advanced_lines(&facts.live.surfaces),
        #[cfg(not(feature = "component-lab"))]
        PageId::Advanced => unreachable!("answered by missing_power"),
        #[cfg(feature = "component-lab")]
        PageId::Windows => wm_lines(
            &facts.live.wm,
            &facts.live.wm_apps,
            facts.live.wm_colour_prompt.as_ref(),
        ),
        #[cfg(not(feature = "component-lab"))]
        PageId::Windows => unreachable!("answered by missing_power"),
        #[cfg(feature = "component-lab")]
        PageId::Motion => motion_lines(&facts.live.surfaces),
        #[cfg(not(feature = "component-lab"))]
        PageId::Motion => unreachable!("answered by missing_power"),
        #[cfg(feature = "component-lab")]
        PageId::Controls => controls_lines(
            &facts.live.surfaces,
            facts.live.shortcut_text_prompt.as_ref(),
            &facts.live.shortcuts_hypr_conf,
            &facts.live.shortcuts_gnosix_conf,
        ),
        #[cfg(not(feature = "component-lab"))]
        PageId::Controls => unreachable!("answered by missing_power"),
        PageId::About => vec![
            SettingsLine::Header(t("Gnosix").into()),
            value(
                t("Shell"),
                format!("gnos-ux-gpui {}", env!("CARGO_PKG_VERSION")),
            ),
            value(t("Profile"), projection(p.projection_state).to_owned()),
            SettingsLine::Header(t("Observed services").into()),
            value(
                t("Network"),
                if facts.network.provider == gnos_network::NetworkProviderState::Available {
                    t("NetworkManager").into()
                } else {
                    t("Unavailable").into()
                },
            ),
            value(
                t("Bluetooth"),
                if facts.bluetooth.provider == gnos_bluetooth::BluetoothProviderState::Available {
                    t("BlueZ").into()
                } else {
                    t("Unavailable").into()
                },
            ),
            value(
                t("Power"),
                if facts.power == PowerSnapshot::Unavailable {
                    t("Unavailable").into()
                } else {
                    t("UPower").into()
                },
            ),
            value(
                t("Audio"),
                if facts.audio.provider == AudioProviderState::Available {
                    t("PipeWire").into()
                } else {
                    t("Unavailable").into()
                },
            ),
        ],
        _ => Vec::new(),
    }
}

fn audio_lines(audio: &AudioSnapshot) -> Vec<SettingsLine> {
    if audio.provider != AudioProviderState::Available {
        return vec![
            SettingsLine::Header(t("Audio").into()),
            SettingsLine::Caption(t("Audio status unavailable").into()),
        ];
    }
    let model = crate::bar_audio_popout::AudioPopoutModel::from_snapshot(audio);
    let mut lines = vec![SettingsLine::Header(t("Volume").into())];
    if let Some(output) = model.output {
        lines.push(SettingsLine::Stepper {
            label: t("Output").into(),
            value: output
                .level
                .map_or("…".into(), |l| format!("{:.0} %", l * 100.0)),
            down: SettingsAction::Live(LiveControl::OutputVolume(-1)),
            up: SettingsAction::Live(LiveControl::OutputVolume(1)),
        });
        lines.push(live_choice(
            t("Output muted"),
            if output.muted { t("Yes") } else { t("No") }.into(),
            LiveControl::OutputMute,
        ));
    }
    if let Some(input) = model.input {
        lines.push(live_choice(
            t("Microphone"),
            if input.muted { t("Muted") } else { t("On") }.into(),
            LiveControl::Microphone,
        ));
    }
    for (kind, header, default) in [
        (
            AudioEndpointKind::Output,
            t("Output devices"),
            audio.defaults.output.effective.resolved,
        ),
        (
            AudioEndpointKind::Input,
            t("Input devices"),
            audio.defaults.input.effective.resolved,
        ),
    ] {
        lines.push(SettingsLine::Header(header.into()));
        let mut endpoints: Vec<_> = audio
            .endpoints
            .values()
            .filter(|e| e.kind == kind)
            .collect();
        endpoints.sort_by(|a, b| a.display_name.cmp(&b.display_name));
        if endpoints.is_empty() {
            lines.push(SettingsLine::Caption(t("None").into()));
        }
        for endpoint in endpoints {
            let is_default = Some(endpoint.id) == default;
            lines.push(live_choice(
                &endpoint.display_name,
                if is_default { t("Default") } else { t("Use") }.into(),
                LiveControl::DefaultDevice(endpoint.id, kind),
            ));
        }
    }
    lines.push(SettingsLine::Caption(
        t("Choose a device to make it the default.").into(),
    ));
    lines
}

/// BAR-01E: a bounded value as a stepper when the profile can be written,
/// as a value otherwise.
#[cfg(not(feature = "component-lab"))]
fn bounded_line(label: &str, value: String, step: ShellStep, writable: bool) -> SettingsLine {
    if writable {
        SettingsLine::Stepper {
            label: label.to_owned(),
            value,
            down: SettingsAction::Step(step, -1),
            up: SettingsAction::Step(step, 1),
        }
    } else {
        SettingsLine::Value {
            label: label.to_owned(),
            value,
        }
    }
}

#[cfg(not(feature = "component-lab"))]
fn toggle_line(label: &str, on: bool, action: SettingsAction, writable: bool) -> SettingsLine {
    let value = if on { t("On") } else { t("Off") }.to_owned();
    if writable {
        SettingsLine::Choice {
            label: label.to_owned(),
            value,
            action,
        }
    } else {
        SettingsLine::Value {
            label: label.to_owned(),
            value,
        }
    }
}

fn tempo(percent: i64) -> String {
    format!("x{:.2}", percent as f32 / 100.0)
}

/// The Bar page's shell preferences (B03): thickness, density, motion,
/// clock, title, status icons and the modules.
#[cfg(not(feature = "component-lab"))]
fn shell_lines(o: &BarPreferenceOverrides, writable: bool) -> Vec<SettingsLine> {
    use shell_defaults as d;
    let n = |v: Option<i64>, default: i64| v.unwrap_or(default);
    let clock = o.clock.unwrap_or_default();
    let icons = o.status_icons.unwrap_or_default();
    let mut lines = vec![
        SettingsLine::Header(t("Size and motion").into()),
        bounded_line(
            t("Thickness"),
            format!(
                "{} px",
                n(o.thickness.map(|v| i64::from(v.get())), d::THICKNESS)
            ),
            ShellStep::Thickness,
            writable,
        ),
        bounded_line(
            t("Density"),
            format!("{} %", n(o.density.map(|v| i64::from(v.get())), d::DENSITY)),
            ShellStep::Density,
            writable,
        ),
        bounded_line(
            t("Travel speed"),
            tempo(n(o.travel_tempo.map(|v| i64::from(v.get())), d::TEMPO)),
            ShellStep::TravelTempo,
            writable,
        ),
        bounded_line(
            t("Motion speed"),
            tempo(n(o.spring_tempo.map(|v| i64::from(v.get())), d::TEMPO)),
            ShellStep::SpringTempo,
            writable,
        ),
        SettingsLine::Header(t("Clock and status").into()),
        toggle_line(
            "24-hour clock",
            clock.hour24,
            SettingsAction::CycleClock(ClockField::Hour24),
            writable,
        ),
        toggle_line(
            t("Date"),
            clock.date,
            SettingsAction::CycleClock(ClockField::Date),
            writable,
        ),
        bounded_line(
            t("Title width"),
            format!(
                "{} px",
                n(o.title_max.map(|v| i64::from(v.get())), d::TITLE_MAX)
            ),
            ShellStep::TitleMax,
            writable,
        ),
    ];
    for (label, on, field) in [
        (t("Keyboard locks"), icons.lock, StatusField::Lock),
        (t("Network"), icons.network, StatusField::Network),
        (t("Bluetooth"), icons.bluetooth, StatusField::Bluetooth),
        (t("Battery"), icons.battery, StatusField::Battery),
    ] {
        lines.push(toggle_line(
            label,
            on,
            SettingsAction::ToggleStatus(field),
            writable,
        ));
    }
    lines.extend(module_catalogue(
        &o.modules.unwrap_or_else(default_module_layout),
        writable,
    ));
    lines
}

/// MODS-01B: the Bar's module catalogue, from the manifests the hull booted:
/// the modules on the Bar in its order, then those available. Each shows
/// its icon, name, what it is and where it can stand; its place cycles
/// start, centre, end and off the Bar, and two arrows move it earlier or
/// later. Only the modules the hull boots for the Bar are offered (the
/// profile may still name others, such as the donor's logo button).
#[cfg(not(feature = "component-lab"))]
fn module_catalogue(layout: &BarModuleLayout, writable: bool) -> Vec<SettingsLine> {
    let registry = crate::modules::registry();
    let manifest = |m: BarModule| {
        registry
            .module(module_slug(m))
            .filter(|man| man.places.contains(&gnos_modules::Place::Bar))
    };
    let place_name = |p: gnos_modules::Place| match p {
        gnos_modules::Place::Bar => t("Bar"),
        gnos_modules::Place::WorkspaceManager => t("Workspace manager"),
        gnos_modules::Place::Desktop => t("Desktop"),
        gnos_modules::Place::Deck => t("Deck"),
    };
    let line = |m: BarModule, place: String| {
        let man = manifest(m)?;
        let places: Vec<&str> = man.places.iter().map(|p| place_name(*p)).collect();
        Some(SettingsLine::Module {
            icon: man.icon.clone(),
            label: t(man.name.as_str()).to_owned(),
            detail: format!("{} · {}", t(man.description.as_str()), places.join(", ")),
            place,
            actions: writable.then_some([
                SettingsAction::ModuleGroup(m),
                SettingsAction::ModuleOrder(m, -1),
                SettingsAction::ModuleOrder(m, 1),
            ]),
            fixed: false,
        })
    };
    let groups = layout.groups();
    let group_names = [t("Start"), t("Centre"), t("End")];
    let mut on_bar = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        for (i, m) in group.iter().filter(|m| manifest(**m).is_some()).enumerate() {
            on_bar.extend(line(*m, format!("{} {}", group_names[g], i + 1)));
        }
    }
    let available: Vec<SettingsLine> = BarModule::ALL
        .into_iter()
        .filter(|m| !groups.iter().any(|g| g.contains(m)))
        .filter_map(|m| line(m, t("Off the Bar").to_owned()))
        .collect();
    let mut lines = vec![SettingsLine::Header(t("Modules on the Bar").into())];
    if on_bar.is_empty() {
        lines.push(SettingsLine::Caption(
            t("No module stands on the Bar.").into(),
        ));
    }
    lines.extend(on_bar);
    if !available.is_empty() {
        lines.push(SettingsLine::Header(t("Available modules").into()));
        lines.extend(available);
    }
    lines
}

/// DECK-MOD-01: what a Settings action makes of the Deck's modules. `None`
/// for an action that is not about them; a refusal is kept as it is typed.
pub fn deck_module_edit(
    action: SettingsAction,
    modules: &crate::deck_modules::DeckModules,
) -> Option<Result<crate::deck_modules::DeckModules, crate::deck_modules::ModuleEditRefusal>> {
    match action {
        SettingsAction::DeckModulePin(module) => Some(if modules.is_pinned(module) {
            modules.unpin(module)
        } else {
            modules.pin(module)
        }),
        SettingsAction::DeckModuleOrder(module, direction) => {
            let Some(at) = modules.order().iter().position(|m| *m == module) else {
                return Some(Err(crate::deck_modules::ModuleEditRefusal::NotPinned));
            };
            let to = if direction < 0 {
                at.saturating_sub(1)
            } else {
                at + 1
            };
            Some(modules.moved(module, to))
        }
        _ => None,
    }
}

/// DECK-MOD-01: the Deck's modules as a catalogue (operator, 2026-11-12):
/// the pinned ones in row order, then those that can be pinned back. The
/// AppStack and Settings are always in the Deck; they only move.
fn deck_module_lines(
    modules: &crate::deck_modules::DeckModules,
    writable: bool,
) -> Vec<SettingsLine> {
    let registry = crate::modules::registry();
    // The AppStack and Settings never leave the Deck: their place is not a
    // button to press and be refused (L13: eleven refused clicks).
    let line = |module: crate::deck_modules::DeckModuleId, place: String| {
        let manifest = registry
            .booted
            .iter()
            .find(|m| m.id == module.manifest_id());
        SettingsLine::Module {
            icon: module.icon().to_owned(),
            label: t(manifest.map_or(module.name(), |m| m.name.as_str())).to_owned(),
            detail: manifest.map_or(String::new(), |m| t(m.description.as_str()).to_owned()),
            place,
            actions: writable.then_some([
                SettingsAction::DeckModulePin(module),
                SettingsAction::DeckModuleOrder(module, -1),
                SettingsAction::DeckModuleOrder(module, 1),
            ]),
            fixed: !module.removable(),
        }
    };
    let mut lines = vec![
        SettingsLine::Header(t("Modules").into()),
        SettingsLine::Caption(
            t("The Deck's own cards, after your applications. A click on its place pins or unpins a module; the arrows move it.").into(),
        ),
    ];
    for (index, module) in modules.order().iter().enumerate() {
        let n = (index + 1).to_string();
        let place = if module.removable() {
            tf("In the Deck · {n}", &[("n", &n)])
        } else {
            tf("Always in the Deck · {n}", &[("n", &n)])
        };
        lines.push(line(*module, place));
    }
    for module in modules.unpinned() {
        lines.push(line(module, t("Not in the Deck").to_owned()));
    }
    lines
}

/// ADR-017: the Deck page's Place group, in the mockup's order: the edge,
/// the reserved band, and the hidden-until-edge choice. The profile controls
/// stay read-only values until the profile authority can write.
fn deck_place_lines(
    bar_edge: Option<BarEdgePreference>,
    o: &BarPreferenceOverrides,
    reserve_deck: Option<bool>,
    writable: bool,
) -> Vec<SettingsLine> {
    let current_edge = o.deck_edge;
    let bar = bar_edge.unwrap_or(BarEdgePreference::Left);
    let opposite = |edge: BarEdgePreference| match edge {
        BarEdgePreference::Bottom => BarEdgePreference::Top,
        BarEdgePreference::Top => BarEdgePreference::Bottom,
        BarEdgePreference::Left => BarEdgePreference::Right,
        BarEdgePreference::Right => BarEdgePreference::Left,
    };
    let wanted = current_edge.unwrap_or(BarEdgePreference::Bottom);
    let edge_now = if wanted == bar { opposite(bar) } else { wanted };
    let here = match edge_now {
        BarEdgePreference::Bottom => t("Here: at the bottom."),
        BarEdgePreference::Top => t("Here: at the top."),
        BarEdgePreference::Left => t("Here: on the left."),
        BarEdgePreference::Right => t("Here: on the right."),
    };
    let edge_hint = format!(
        "{here} {}{}",
        t("The Bar keeps its own edge: the Deck then takes the opposite one."),
        ""
    );
    let mut lines = vec![SettingsLine::Group(t("Place").into())];
    if writable {
        let options = [
            (None, t("Auto")),
            (Some(BarEdgePreference::Bottom), t("Bottom")),
            (Some(BarEdgePreference::Top), t("Top")),
            (Some(BarEdgePreference::Left), t("Left")),
            (Some(BarEdgePreference::Right), t("Right")),
        ]
        .into_iter()
        .map(|(edge, label)| SegmentOption {
            label: label.to_owned(),
            active: current_edge == edge,
            action: SettingsAction::SetDeckEdge(edge),
        })
        .collect();
        lines.push(SettingsLine::Segment {
            label: t("Deck edge").into(),
            hint: Some(edge_hint),
            options,
        });
    } else {
        let value: String = match current_edge {
            None => t("Auto (opposite the Bar's edge, else the bottom)").into(),
            Some(BarEdgePreference::Bottom) => t("Bottom").into(),
            Some(BarEdgePreference::Top) => t("Top").into(),
            Some(BarEdgePreference::Left) => t("Left").into(),
            Some(BarEdgePreference::Right) => t("Right").into(),
        };
        lines.push(SettingsLine::Value {
            label: t("Deck edge").into(),
            value,
        });
    }
    if let Some(reserve) = reserve_deck {
        if writable {
            lines.push(SettingsLine::Toggle {
                label: t("Reserve its space").into(),
                hint: Some(t("Windows leave it its band instead of passing under it.").into()),
                on: reserve,
                action: SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckReserve, 1)),
            });
        } else {
            lines.push(SettingsLine::Value {
                label: t("Reserve its space").into(),
                value: on_off(Some(reserve)),
            });
            lines.push(SettingsLine::Caption(
                t("Windows leave it its band instead of passing under it.").into(),
            ));
        }
    }
    let hides = o.deck_hides.unwrap_or(false);
    if writable {
        lines.push(SettingsLine::Toggle {
            label: t("Hidden until the edge").into(),
            hint: Some(
                t("The Deck withdraws into the frame; the pointer at the edge brings it up.")
                    .into(),
            ),
            on: hides,
            action: SettingsAction::CycleDeckHides,
        });
    } else {
        lines.push(SettingsLine::Value {
            label: t("Hidden until the edge").into(),
            value: on_off(Some(hides)),
        });
        lines.push(SettingsLine::Caption(
            t("The Deck withdraws into the frame; the pointer at the edge brings it up.").into(),
        ));
    }
    lines
}

/// ADR-017: the Deck page's wave group: the reach and tempo of the
/// magnification wave (the profile's bounded Deck values).
fn deck_wave_lines(o: &BarPreferenceOverrides, writable: bool) -> Vec<SettingsLine> {
    use shell_defaults as d;
    let (r, speed) = o.deck.map_or((d::DECK_REACH, d::DECK_TEMPO), |wave| {
        (i64::from(wave.reach.get()), i64::from(wave.tempo.get()))
    });
    let reach = format!("{:.1} {}", r as f32 / 10.0, t("cards"));
    let tempo_value = format!("{:.2}", speed as f32 / 100.0);
    let mut lines = vec![SettingsLine::Group(t("The wave").into())];
    if writable {
        lines.push(SettingsLine::Slider {
            label: t("Reach of the wave").into(),
            hint: Some(t("How many cards around the pointer grow with it.").into()),
            value: reach,
            fraction: ((r as f32 / 10.0 - 1.0) / 4.0).clamp(0.0, 1.0),
            down: SettingsAction::Step(ShellStep::DeckReach, -1),
            up: SettingsAction::Step(ShellStep::DeckReach, 1),
            compact: false,
            disabled: false,
        });
        lines.push(SettingsLine::Slider {
            label: t("Tempo").into(),
            hint: Some(t("The speed of the wave and of the Bar’s reveal.").into()),
            value: tempo_value,
            fraction: ((speed as f32 / 100.0 - 0.4) / 1.6).clamp(0.0, 1.0),
            down: SettingsAction::Step(ShellStep::DeckTempo, -1),
            up: SettingsAction::Step(ShellStep::DeckTempo, 1),
            compact: false,
            disabled: false,
        });
    } else {
        lines.push(SettingsLine::Value {
            label: t("Reach of the wave").into(),
            value: reach,
        });
        lines.push(SettingsLine::Value {
            label: t("Tempo").into(),
            value: tempo_value,
        });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    static LIVE: LiveFacts = LiveFacts {
        do_not_disturb: false,
        keep_awake: false,
        brightness: Vec::new(),
        reading_brightness: false,
        wifi: Vec::new(),
        reading_wifi: false,
        notification_prefs: gnos_notifications::prefs::NotificationPrefs {
            toast_secs: 5,
            critical_through_dnd: true,
            apps: std::collections::BTreeMap::new(),
        },
        notification_apps: Vec::new(),
        notification_service: None,
        default_apps: Vec::new(),
        language_choice: None,
        language_active: String::new(),
        region_choice: None,
        region_active: String::new(),
        wallpaper: None,
        #[cfg(feature = "component-lab")]
        surfaces: crate::surface_prefs::SurfacePrefs::DEFAULT,
        #[cfg(feature = "component-lab")]
        thumbnail_apps: Vec::new(),
        #[cfg(feature = "component-lab")]
        appstack_apps: Vec::new(),
        displays: Vec::new(),
        display_revert_in: None,
        lock: gnos_lock::LockConfig {
            idle_lock_secs: None,
            lock_before_sleep: false,
            screens_off_secs: None,
            show_clock: false,
            show_date: false,
            clock_24h: None,
            show_user: false,
            message: String::new(),
            attempts_before_wait: 1,
            wait_secs: 5,
            show_typed_length: false,
            style: gnos_lock::LockStyle::Veil,
        },
        bluetooth: Vec::new(),
        prompt: None,
        keyboard: crate::settings_keyboard::KeyboardFacts::NONE,
        reduced_motion: crate::settings_motion::MotionFacts::NONE,
        #[cfg(feature = "component-lab")]
        wm: crate::wm_options::WmPrefs::DEFAULT,
        #[cfg(feature = "component-lab")]
        wm_apps: Vec::new(),
        #[cfg(feature = "component-lab")]
        wm_colour_prompt: None,
        #[cfg(feature = "component-lab")]
        shortcut_text_prompt: None,
        #[cfg(feature = "component-lab")]
        shortcuts_hypr_conf: String::new(),
        #[cfg(feature = "component-lab")]
        shortcuts_gnosix_conf: String::new(),
    };

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_behaviour_page_lists_thumbnails_and_each_application_concerned() {
        let mut p = crate::surface_prefs::SurfacePrefs::default();
        let apps = vec![
            ("kitty".to_owned(), None),
            ("keepassxc".to_owned(), Some("keepassxc".to_owned())),
            ("pinentry-qt".to_owned(), Some("pinentry*".to_owned())),
        ];
        let choice = |lines: &[SettingsLine], label: &str| {
            lines.iter().find_map(|l| match l {
                SettingsLine::Choice {
                    label: l,
                    value,
                    action,
                } if l == label => Some((value.clone(), *action)),
                _ => None,
            })
        };
        let lines = behaviour_lines(&p, &apps);
        let (value, _) = choice(&lines, "Live window thumbnails").expect("switch");
        assert_eq!(value, "On");
        assert_eq!(
            choice(&lines, "kitty"),
            Some((
                "Shown".to_owned(),
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::ThumbnailApp(0), 1))
            ))
        );
        assert_eq!(choice(&lines, "keepassxc").unwrap().0, "Not shown");
        assert_eq!(
            choice(&lines, "pinentry-qt").unwrap().0,
            "Not shown (pinentry*)"
        );
        // Off, the page keeps the switch alone.
        p.thumbnails.live = false;
        let lines = behaviour_lines(&p, &apps);
        assert!(choice(&lines, "Live window thumbnails").is_some());
        assert!(choice(&lines, "kitty").is_none());
    }

    #[test]
    fn the_display_page_offers_each_output_and_asks_to_keep_a_change() {
        use gnos_utilities::{DisplayMode, DisplayOutput, DisplaySetting as D};
        let output = |name: &str, x: i32| DisplayOutput {
            name: name.into(),
            description: "Panel".into(),
            mode: DisplayMode {
                width: 1920,
                height: 1080,
                refresh_mhz: 60000,
            },
            modes: vec![DisplayMode {
                width: 1920,
                height: 1080,
                refresh_mhz: 60000,
            }],
            x,
            y: 0,
            scale: 1.0,
            transform: 0,
            disabled: false,
        };
        let mut live = LiveFacts {
            displays: vec![output("HDMI-A-1", 0), output("DP-2", 1920)],
            ..LiveFacts::default()
        };
        let lines = display_lines(&live);
        let actions: Vec<_> = lines
            .iter()
            .filter_map(|l| match l {
                SettingsLine::Stepper {
                    up: SettingsAction::Live(c),
                    ..
                }
                | SettingsLine::Choice {
                    action: SettingsAction::Live(c),
                    ..
                } => Some(*c),
                _ => None,
            })
            .collect();
        assert!(actions.contains(&LiveControl::Display(0, D::Size, 1)));
        assert!(actions.contains(&LiveControl::Display(1, D::Rate, 1)));
        assert!(actions.contains(&LiveControl::Display(0, D::Rotation, 1)));
        // Only the second output is placed against the first.
        assert!(!actions.contains(&LiveControl::Display(0, D::Position, 1)));
        assert!(actions.contains(&LiveControl::Display(1, D::Position, 1)));
        assert!(lines.iter().any(
            |l| matches!(l, SettingsLine::Choice { value, .. } if value == "Right of HDMI-A-1")
        ));
        assert!(!actions.contains(&LiveControl::DisplayKeep));
        live.display_revert_in = Some(12);
        let lines = display_lines(&live);
        assert!(
            matches!(&lines[0], SettingsLine::Header(h) if h == "Keep these display settings?")
        );
        assert!(lines.iter().any(|l| matches!(l, SettingsLine::Choice { value, action: SettingsAction::Live(LiveControl::DisplayRevert), .. } if value == "in 12 s")));
    }

    #[test]
    fn live_pages_offer_controls_for_the_powers_that_exist() {
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        let live = |page| {
            page_lines(page, &f)
                .into_iter()
                .filter_map(|line| match line {
                    SettingsLine::Choice {
                        action: SettingsAction::Live(c),
                        ..
                    } => Some(c),
                    SettingsLine::Stepper {
                        up: SettingsAction::Live(c),
                        ..
                    } => Some(c),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            live(PageId::Notifications),
            [
                LiveControl::DoNotDisturb,
                LiveControl::NotificationToast(1),
                LiveControl::NotificationCritical
            ]
        );
        assert_eq!(
            live(PageId::Power),
            [LiveControl::PowerProfile, LiveControl::KeepAwake]
        );
        // Nothing read yet: the Display page says so and offers no stepper.
        assert!(live(PageId::Display).is_empty());
        let reading = LiveFacts {
            brightness: vec![("Private A".into(), Some(40)), ("eDP".into(), None)],
            ..LiveFacts::default()
        };
        let lines = display_lines(&reading);
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Stepper { value, up: SettingsAction::Live(LiveControl::Brightness(0, 1)), .. }
                if value == "40 %")));
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Stepper { value, down: SettingsAction::Live(LiveControl::Brightness(1, -1)), .. }
                if value == "…")));
        // A live control is never a profile write.
        assert_eq!(
            bar_edit(
                SettingsAction::Live(LiveControl::Wifi),
                None,
                &BarPreferenceOverrides::default()
            ),
            None
        );
    }

    #[test]
    fn reduced_motion_is_a_profile_choice_when_this_build_carries_the_client() {
        use crate::settings_motion::MotionFacts;
        use in_gnu_os_desktop_profiles::ReducedMotionPreference as M;
        let (p, n, b, a) = empty();
        fn pages<'a>(
            p: &'a EffectiveProductPreferences,
            n: &'a NetworkSnapshot,
            b: &'a BluetoothSnapshot,
            a: &'a AudioSnapshot,
            live: &'a LiveFacts,
        ) -> SettingsFacts<'a> {
            SettingsFacts {
                preferences: p,
                network: n,
                bluetooth: b,
                power: PowerSnapshot::Profile(gnos_power::PowerProfile::Balanced),
                audio: a,
                profile_writes: true,
                profile_status: None,
                profile_ready: true,
                live,
                deck_modules: None,
            }
        }
        let choice = |lines: &[SettingsLine]| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Segment { label, options, .. } if label == "Reduced motion" => Some(
                    options
                        .iter()
                        .map(|o| (o.label.clone(), o.active, o.action))
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
        };

        let reduce_live = LiveFacts {
            reduced_motion: MotionFacts {
                writable: true,
                busy: false,
                current: Some(M::Reduce),
                status: Some("Saved.".into()),
            },
            ..LiveFacts::default()
        };
        let lines = page_lines(PageId::Appearance, &pages(&p, &n, &b, &a, &reduce_live));
        assert_eq!(
            choice(&lines),
            Some(vec![
                (
                    "Follow the system".to_owned(),
                    false,
                    SettingsAction::Live(LiveControl::ReducedMotionSet(false))
                ),
                (
                    "Always".to_owned(),
                    true,
                    SettingsAction::Live(LiveControl::ReducedMotionSet(true))
                ),
            ])
        );

        let follow_live = LiveFacts {
            reduced_motion: MotionFacts {
                writable: true,
                current: Some(M::FollowSystem),
                ..MotionFacts::NONE
            },
            ..LiveFacts::default()
        };
        let lines = page_lines(PageId::Appearance, &pages(&p, &n, &b, &a, &follow_live));
        assert_eq!(
            choice(&lines),
            Some(vec![
                (
                    "Follow the system".to_owned(),
                    true,
                    SettingsAction::Live(LiveControl::ReducedMotionSet(false))
                ),
                (
                    "Always".to_owned(),
                    false,
                    SettingsAction::Live(LiveControl::ReducedMotionSet(true))
                ),
            ])
        );

        for motion in [
            MotionFacts {
                writable: true,
                busy: true,
                current: Some(M::Reduce),
                ..MotionFacts::NONE
            },
            MotionFacts {
                writable: true,
                ..MotionFacts::NONE
            },
        ] {
            let live = LiveFacts {
                reduced_motion: motion,
                ..LiveFacts::default()
            };
            let lines = page_lines(PageId::Appearance, &pages(&p, &n, &b, &a, &live));
            assert!(choice(&lines).is_some());
            assert!(lines.iter().any(|line| matches!(
                line,
                SettingsLine::Segment { hint: Some(hint), .. } if !hint.is_empty()
            )));
        }
    }

    fn facts<'a>(
        preferences: &'a EffectiveProductPreferences,
        network: &'a NetworkSnapshot,
        bluetooth: &'a BluetoothSnapshot,
        audio: &'a AudioSnapshot,
    ) -> SettingsFacts<'a> {
        SettingsFacts {
            preferences,
            network,
            bluetooth,
            power: PowerSnapshot::Profile(gnos_power::PowerProfile::Balanced),
            audio,
            profile_writes: false,
            profile_status: None,
            profile_ready: false,
            live: &LIVE,
            deck_modules: None,
        }
    }

    fn empty() -> (
        EffectiveProductPreferences,
        NetworkSnapshot,
        BluetoothSnapshot,
        AudioSnapshot,
    ) {
        (
            EffectiveProductPreferences::default(),
            NetworkSnapshot {
                provider: gnos_network::NetworkProviderState::Unavailable,
                generation: 0,
                provider_owner: None,
                globals: None,
                devices: Default::default(),
                active_connections: Default::default(),
                settings_connections: Default::default(),
            },
            BluetoothSnapshot {
                provider: gnos_bluetooth::BluetoothProviderState::Unavailable,
                generation: 0,
                provider_owner: None,
                adapters: Default::default(),
                devices: Default::default(),
            },
            AudioSnapshot {
                provider: AudioProviderState::Unavailable,
                generation: 0,
                endpoints: Default::default(),
                defaults: Default::default(),
            },
        )
    }

    #[test]
    fn every_page_has_content_and_powerless_pages_say_what_they_wait_for() {
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        let mut construction = 0;
        for (page, _) in PAGES {
            let lines = page_lines(page, &f);
            assert!(!lines.is_empty(), "{page:?}");
            if let [SettingsLine::UnderConstruction { reason }] = lines.as_slice() {
                assert!(reason.contains("yet"), "{page:?}");
                construction += 1;
            }
        }
        // Updates only: Plugins lists the booted modules (MODS-01); a build
        // without the shell's surfaces has no Surfaces, Behaviour, Dictation
        // or Windows page.
        let expected = if cfg!(feature = "component-lab") {
            1
        } else {
            7
        };
        assert_eq!(construction, expected);
        let plugins = page_lines(PageId::Plugins, &f);
        assert!(plugins.contains(&SettingsLine::Value {
            label: "Clock".into(),
            value: "Bar, Desktop · Native".into()
        }));
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_advanced_page_offers_the_material_spring_and_dims_preset_values() {
        use crate::surface_prefs::MaterialSpring;
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        let lines = page_lines(PageId::Advanced, &f);
        let sliders: Vec<(String, String, bool)> = lines
            .iter()
            .filter_map(|line| match line {
                SettingsLine::Slider {
                    label,
                    value,
                    disabled,
                    down: SettingsAction::Live(LiveControl::Surface(_, -1)),
                    up: SettingsAction::Live(LiveControl::Surface(_, 1)),
                    ..
                } => Some((label.clone(), value.clone(), *disabled)),
                _ => None,
            })
            .collect();
        assert_eq!(
            sliders,
            [
                ("Fillet".to_owned(), "30 px".to_owned(), false),
                ("Round".to_owned(), "10 px".to_owned(), false),
                (
                    "Margin around the cards".to_owned(),
                    "10 px".to_owned(),
                    false
                ),
                (
                    "Cards’ inset from the edge".to_owned(),
                    "10 px".to_owned(),
                    false
                ),
                ("Stiffness".to_owned(), "400".to_owned(), false),
                ("Damping".to_owned(), "40".to_owned(), false),
                ("Mass".to_owned(), "1".to_owned(), false),
                ("Frame thickness".to_owned(), "10 px".to_owned(), false),
                ("Frame rounding".to_owned(), "25 px".to_owned(), false),
            ]
        );
        let segments: Vec<(String, Vec<(String, bool)>)> = lines
            .iter()
            .filter_map(|line| match line {
                SettingsLine::Segment { label, options, .. } => Some((
                    label.clone(),
                    options
                        .iter()
                        .map(|o| (o.label.clone(), o.active))
                        .collect(),
                )),
                _ => None,
            })
            .collect();
        let segment = |label: &str| {
            segments
                .iter()
                .find(|(l, _)| l == label)
                .map(|(_, o)| o.clone())
                .unwrap_or_default()
        };
        assert_eq!(
            segment("Extrusion style"),
            [
                ("Push".to_owned(), true),
                ("Stem".to_owned(), false),
                ("Sheet".to_owned(), false)
            ]
        );
        assert_eq!(
            segment("The content"),
            [
                ("Carried".to_owned(), true),
                ("Uncovered".to_owned(), false)
            ]
        );
        assert_eq!(
            segment("Matter spring"),
            [
                ("Crisp".to_owned(), false),
                ("Supple".to_owned(), false),
                ("Brisk".to_owned(), false),
                ("Heavy".to_owned(), false),
                ("Custom".to_owned(), true)
            ]
        );
        assert_eq!(
            segment("Hole corners"),
            [
                ("Circular".to_owned(), true),
                ("Continuous".to_owned(), false)
            ]
        );
        assert_eq!(
            segment("Material rendering"),
            [("WebGL".to_owned(), true), ("SVG".to_owned(), false)]
        );
        // A named preset dims the three custom sliders, still showing the
        // preset's values; Custom enables them again.
        let mut preset = LiveFacts::default();
        preset.surfaces.material_spring.preset = MaterialSpring::Net;
        let facts = SettingsFacts {
            preferences: &p,
            network: &n,
            bluetooth: &b,
            power: PowerSnapshot::Profile(gnos_power::PowerProfile::Balanced),
            audio: &a,
            profile_writes: false,
            profile_status: None,
            profile_ready: false,
            live: &preset,
            deck_modules: None,
        };
        let lines = page_lines(PageId::Advanced, &facts);
        let spring = |label: &str| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Slider {
                    label: l,
                    value,
                    disabled,
                    ..
                } if l == label => Some((value.clone(), *disabled)),
                _ => None,
            })
        };
        assert_eq!(spring("Stiffness"), Some(("600".to_owned(), true)));
        assert_eq!(spring("Damping"), Some(("49".to_owned(), true)));
        assert_eq!(spring("Mass"), Some(("1".to_owned(), true)));
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Segment { label, options, .. }
                if label == "Matter spring"
                    && options.iter().any(|o| o.label == "Crisp" && o.active)
        )));
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_deck_page_carries_the_appstack_behaviour_and_shown_applications() {
        let (p, n, b, a) = empty();
        let live = LiveFacts {
            appstack_apps: vec![
                ("alpha.desktop".into(), "Alpha".into(), true),
                ("beta.desktop".into(), "Beta".into(), false),
            ],
            ..LiveFacts::default()
        };
        let facts = SettingsFacts {
            preferences: &p,
            network: &n,
            bluetooth: &b,
            power: PowerSnapshot::Profile(gnos_power::PowerProfile::Balanced),
            audio: &a,
            profile_writes: false,
            profile_status: None,
            profile_ready: false,
            live: &live,
            deck_modules: None,
        };
        let lines = page_lines(PageId::Deck, &facts);
        let choice = |label: &str| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Choice {
                    label: l,
                    value,
                    action,
                } if l == label => Some((value.clone(), *action)),
                _ => None,
            })
        };
        assert_eq!(
            choice("Close after launch"),
            Some((
                "On".to_owned(),
                SettingsAction::Live(LiveControl::Surface(
                    SurfaceSetting::AppstackCloseOnLaunch,
                    1
                ))
            ))
        );
        assert_eq!(
            choice("A press on the hand keeps it open"),
            Some((
                "On".to_owned(),
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::AppstackKeepOnHand, 1))
            ))
        );
        assert_eq!(
            choice("Mark open applications"),
            Some((
                "Off".to_owned(),
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::AppstackShowOpen, 1))
            ))
        );
        assert_eq!(
            choice("Alpha"),
            Some((
                "On".to_owned(),
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::AppstackAppShown(0), 1))
            ))
        );
        assert_eq!(
            choice("Beta"),
            Some((
                "Off".to_owned(),
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::AppstackAppShown(1), 1))
            ))
        );
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_material_lives_on_the_fused_appearance_page() {
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        let appearance = page_lines(PageId::Appearance, &f);
        assert!(appearance.iter().any(|line| matches!(
            line,
            SettingsLine::Group(group) if group == "The matter"
        )));
        assert!(appearance.iter().any(|line| matches!(
            line,
            SettingsLine::Segment { label, .. } if label == "Tint"
        )));
        assert!(appearance.iter().any(|line| matches!(
            line,
            SettingsLine::Slider { label, .. } if label == "Opacity"
        )));
        let surfaces = page_lines(PageId::Surfaces, &f);
        assert!(!surfaces.iter().any(|line| matches!(
            line,
            SettingsLine::Header(header) if header == "Material"
        )));
        assert!(surfaces.iter().any(|line| matches!(
            line,
            SettingsLine::Header(header) if header == "On-screen display"
        )));
    }

    #[test]
    fn settings_pages_name_the_advanced_page_and_its_controls() {
        assert_eq!(PAGES.len(), 23);
        let advanced: Vec<_> = PAGES
            .iter()
            .filter(|(page, _)| *page == PageId::Advanced)
            .copied()
            .collect();
        assert_eq!(advanced, [(PageId::Advanced, Category::Shell)]);
        assert_eq!(PageId::Advanced.slug(), "advanced");
        assert_eq!(PageId::Advanced.title(), "Advanced");
        // ADR-001: the Extrusion group's material spring is live; the other
        // groups arrive by their own ADR-001 increment.
        #[cfg(feature = "component-lab")]
        {
            let (p, n, b, a) = empty();
            let f = facts(&p, &n, &b, &a);
            let lines = page_lines(PageId::Advanced, &f);
            let labels: Vec<_> = lines
                .iter()
                .filter_map(|line| match line {
                    SettingsLine::Choice { label, .. }
                    | SettingsLine::Stepper { label, .. }
                    | SettingsLine::Segment { label, .. }
                    | SettingsLine::Slider { label, .. }
                    | SettingsLine::Value { label, .. } => Some(label.as_str()),
                    _ => None,
                })
                .collect();
            assert!(labels.contains(&"Fillet"));
            assert!(labels.contains(&"Round"));
            assert!(labels.contains(&"Margin around the cards"));
            assert!(labels.contains(&"Cards’ inset from the edge"));
            assert!(labels.contains(&"Extrusion style"));
            assert!(labels.contains(&"The content"));
            assert!(labels.contains(&"Matter spring"));
            assert!(labels.contains(&"Stiffness"));
            assert!(labels.contains(&"Damping"));
            assert!(labels.contains(&"Mass"));
            assert!(labels.contains(&"Frame thickness"));
            assert!(labels.contains(&"Frame rounding"));
            assert!(labels.contains(&"Hole corners"));
            assert!(labels.contains(&"Material rendering"));
            for header in ["The matter", "Extrusion", "The frame"] {
                assert!(lines.iter().any(|line| matches!(
                    line,
                    SettingsLine::Group(h) if h == header
                )));
            }
        }
        #[cfg(not(feature = "component-lab"))]
        assert!(PageId::Advanced.missing_power().is_some());
    }

    #[test]
    fn windows_page_shows_the_typed_wm_options_and_focus_frame() {
        assert_eq!(PageId::Windows.slug(), "windows");
        assert_eq!(PageId::Windows.title(), "Windows");
        #[cfg(feature = "component-lab")]
        {
            let (p, n, b, a) = empty();
            let f = facts(&p, &n, &b, &a);
            let lines = page_lines(PageId::Windows, &f);
            let controls: Vec<_> = lines
                .iter()
                .filter_map(|line| match line {
                    SettingsLine::Choice {
                        label,
                        value,
                        action,
                    } => Some((label.as_str(), value.as_str(), *action)),
                    SettingsLine::Stepper { label, value, .. } => {
                        Some((label.as_str(), value.as_str(), SettingsAction::CycleEdge))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(
                controls.len(),
                crate::wm_options::WmOption::ALL.len() + crate::wm_options::FrameField::ALL.len()
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Layout" && *v == "Dwindle")
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Gap between windows" && *v == "5 px")
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Screen margin" && *v == "10 px")
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, _, _)| *l == "Keyboard and pointer")
            );
            assert!(controls.iter().any(|(l, _, _)| *l == "Veil strength"));
            let headers: Vec<_> = lines
                .iter()
                .filter_map(|line| match line {
                    SettingsLine::Header(h) => Some(h.as_str()),
                    _ => None,
                })
                .collect();
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Resize at the edge" && *v == "On")
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Active, first colour" && *v == "Primary · #ff6a00")
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Gradient angle" && *v == "45°")
            );
            assert!(
                controls
                    .iter()
                    .any(|(l, v, _)| *l == "Inactive" && *v == "Outline · #30373e")
            );
            for g in [
                "Windows",
                "Layout",
                "Dwindle",
                "Master",
                "Input",
                "Decoration",
                "Edge",
                "Focus frame",
            ] {
                assert!(headers.contains(&g), "missing group {g}: {headers:?}");
            }
            let stepper = lines.iter().find_map(|line| match line {
                SettingsLine::Stepper { label, up, .. } if label == "Gap between windows" => {
                    Some(*up)
                }
                _ => None,
            });
            assert_eq!(
                stepper,
                Some(SettingsAction::Live(LiveControl::Wm(
                    crate::wm_options::WmOption::GapsIn,
                    1
                )))
            );
        }
        #[cfg(not(feature = "component-lab"))]
        assert!(PageId::Windows.missing_power().is_some());
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn windows_page_shows_application_rules_and_offers_the_free_app() {
        let (p, n, b, a) = empty();
        let mut prefs = crate::wm_options::WmPrefs::default();
        assert!(prefs.add_rule("files.desktop", "files"));
        let live = LiveFacts {
            wm: prefs,
            wm_apps: vec![
                crate::wm_options::WmAppInfo {
                    id: "files.desktop".into(),
                    name: "Files".into(),
                    class: "files".into(),
                },
                crate::wm_options::WmAppInfo {
                    id: "browser.desktop".into(),
                    name: "Browser".into(),
                    class: "browser".into(),
                },
            ],
            ..LiveFacts::default()
        };
        let base = facts(&p, &n, &b, &a);
        let f = SettingsFacts {
            live: &live,
            ..base
        };
        let lines = page_lines(PageId::Windows, &f);
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::Header(h) if h == "Application rules"
        )));
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::Header(h) if h == "Rule for Files"
        )));
        let actions: Vec<_> = lines
            .iter()
            .filter_map(|l| match l {
                SettingsLine::Choice {
                    label,
                    value,
                    action,
                } => Some((label.as_str(), value.as_str(), *action)),
                _ => None,
            })
            .collect();
        assert!(
            actions
                .iter()
                .any(|(l, v, _)| *l == "Floating" && *v == "Off")
        );
        assert!(
            !actions.iter().any(|(l, _, _)| *l == "Pinned"),
            "pinned is a value, not a control, while floating is off"
        );
        assert!(
            actions
                .iter()
                .any(|(l, v, _)| *l == "New rule for" && *v == "Browser")
        );
        assert!(
            actions
                .iter()
                .any(|(l, v, _)| *l == "Remove this rule" && *v == "Remove")
        );
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::Value { label, value } if label == "Width" && value == "800 px"
        )));
        assert_eq!(
            actions
                .iter()
                .find(|(l, _, _)| *l == "Floating")
                .map(|(_, _, a)| *a),
            Some(SettingsAction::Live(LiveControl::WmRule(
                0,
                crate::wm_options::RuleField::Float,
                1
            )))
        );
        assert_eq!(
            actions
                .iter()
                .find(|(l, _, _)| *l == "New rule for")
                .map(|(_, _, a)| *a),
            Some(SettingsAction::Live(LiveControl::WmRuleAdd(1)))
        );
        assert_eq!(
            actions
                .iter()
                .find(|(l, _, _)| *l == "Remove this rule")
                .map(|(_, _, a)| *a),
            Some(SettingsAction::Live(LiveControl::WmRuleRemove(0)))
        );
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn windows_page_edits_frame_colours_as_text_and_shows_the_prompt() {
        let (p, n, b, a) = empty();
        let live = LiveFacts {
            wm_colour_prompt: Some((crate::wm_options::FrameField::ActiveA, "1234".to_owned())),
            ..LiveFacts::default()
        };
        let base = facts(&p, &n, &b, &a);
        let f = SettingsFacts {
            live: &live,
            ..base
        };
        let lines = page_lines(PageId::Windows, &f);
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::Value { label, value }
                if label == "Colour (Active, first colour)" && value == "1234|"
        )));
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::Caption(c) if c.starts_with("Type a token name")
        )));
        let colour_action = lines.iter().find_map(|l| match l {
            SettingsLine::Choice { label, action, .. } if label == "Active, first colour" => {
                Some(*action)
            }
            _ => None,
        });
        assert_eq!(
            colour_action,
            Some(SettingsAction::Live(LiveControl::WmFrameColour(
                crate::wm_options::FrameField::ActiveA
            )))
        );
    }

    /// The surface's inventory and its ratchet (gnosix.ds SUR-012): every
    /// page is named by subject, and the whole Settings surface offers at
    /// most 253 choice and stepper controls (ADR-025: Mouvements 37 then
    /// Contrôles 93; 160 today after Mouvements, 123 before it; 90 on the default facts, 91
    /// with the profile client, 105 with the shell's surfaces, 121 with the
    /// Fenêtres window options, focus frame and edge switch). Adding one
    /// takes another's place, or an ADR raises the ratchet and says why
    /// (ADR-001: the Advanced page, 11 of 11 native controls landed —
    /// material spring, Congé, Arrondi, Marge autour des cartes, Retrait des
    /// cartes du bord, frame thickness and rounding, Coins du trou; ADR-005:
    /// the 105 ceiling; ADR-002: the Region choice; ADR-003: the Reduced
    /// motion choice of Appearance; ADR-004: the AppStack behaviour on the
    /// Deck page, 94; ADR-006: Fenêtres and its eleven typed window options,
    /// 21 pages and 116; ADR-007: the focus frame and the edge switch, 121;
    /// ADR-008: application-rule rows follow the installed catalogue and
    /// the operator's stored rules, so the default facts add no control;
    /// ADR-009: the three colour rows open a text prompt for a token or
    /// `#rrggbb`, so the count stays 121; ADR-017: the Deck look controls,
    /// 113 to 121 on the default facts, with the three fan sliders only in
    /// the Fan composition; ADR-018: stacked tokens and the group gap,
    /// 121 to 123 on the default facts; ADR-025 raises the ceiling to 253
    /// for S-006's Mouvements (37) then Contrôles (93) pages).
    #[cfg(feature = "component-lab")]
    #[test]
    fn the_motion_page_exposes_the_twelve_flight_contracts_and_retile() {
        use crate::surface_prefs::SurfacePrefs;
        let (p, n, b, a) = empty();
        let mut live = LiveFacts {
            surfaces: SurfacePrefs::default(),
            ..LiveFacts::default()
        };
        let lines_for = |live: &LiveFacts| {
            page_lines(
                PageId::Motion,
                &SettingsFacts {
                    live,
                    ..facts(&p, &n, &b, &a)
                },
            )
        };
        let lines = lines_for(&live);
        assert_eq!(PageId::Motion.slug(), "motion");
        assert_eq!(PageId::Motion.title(), "Motion");
        assert!(PAGES.contains(&(PageId::Motion, Category::Shell)));
        let counted = lines
            .iter()
            .filter(|line| {
                matches!(
                    line,
                    SettingsLine::Choice { .. }
                        | SettingsLine::Toggle { .. }
                        | SettingsLine::Stepper { .. }
                        | SettingsLine::Segment { .. }
                        | SettingsLine::Slider { .. }
                )
            })
            .count();
        assert_eq!(counted, 37, "1 retile + 12 flights x 3 controls");
        let labels: Vec<_> = lines.iter().map(|l| l.label()).collect();
        assert!(labels.contains(&"Retile on launch"));
        assert!(labels.contains(&"Duration"));
        assert!(labels.contains(&"Path"));
        assert!(labels.contains(&"Turn"));
        let first = lines.iter().find_map(|l| match l {
            SettingsLine::Slider { label, value, .. } if label == "Duration" => Some(value.clone()),
            _ => None,
        });
        assert_eq!(first.as_deref(), Some("340 ms"));
        // Changing an override changes the row and exposes the reset action.
        let mut prefs = live.surfaces.clone();
        assert!(prefs.step_motion_duration(0, 1));
        assert!(prefs.set_motion_path(0, 0));
        assert!(prefs.set_motion_turn(0, 1));
        live.surfaces = prefs.clone();
        let lines = lines_for(&live);
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Choice { label, action, .. }
                if label == "Reset this contract"
                    && *action == SettingsAction::Live(LiveControl::MotionReset(0))
        )));
        let first_dur = lines.iter().find_map(|l| match l {
            SettingsLine::Slider { label, value, .. } if label == "Duration" => Some(value.clone()),
            _ => None,
        });
        assert_eq!(first_dur.as_deref(), Some("350 ms"));
        let first_path = lines.iter().find_map(|l| match l {
            SettingsLine::Segment { label, options, .. } if label == "Path" => {
                Some(options.clone())
            }
            _ => None,
        });
        assert!(
            first_path
                .unwrap()
                .iter()
                .any(|o| o.label == "Straight" && o.active)
        );
        // Reset clears the override and the reset row.
        assert!(prefs.reset_motion(0));
        live.surfaces = prefs;
        let lines = lines_for(&live);
        assert!(!lines.iter().any(|l| matches!(l,
            SettingsLine::Choice { label, .. } if label == "Reset this contract"
        )));
    }

    #[test]
    fn settings_controls_hold_their_ratchet() {
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        let mut controls = 0;
        for (page, _) in PAGES {
            controls += page_lines(page, &f)
                .iter()
                .filter(|line| {
                    matches!(
                        line,
                        SettingsLine::Choice { .. }
                            | SettingsLine::Toggle { .. }
                            | SettingsLine::Stepper { .. }
                            | SettingsLine::Segment { .. }
                            | SettingsLine::Slider { .. }
                            | SettingsLine::Shortcut { .. }
                            | SettingsLine::TextField { .. }
                    )
                })
                .count();
        }
        assert!(
            controls <= SETTINGS_CONTROLS_RATCHET,
            "{controls} controls, ratchet {SETTINGS_CONTROLS_RATCHET}: a new control takes another's place, or an ADR raises the ratchet"
        );
    }

    const SETTINGS_CONTROLS_RATCHET: usize = 272;

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_bar_page_ports_the_mockups_modules_group_and_controls() {
        use super::SurfaceSetting as S;
        let (p, n, b, a) = empty();
        let lines = page_lines(PageId::Bar, &facts(&p, &n, &b, &a));
        assert_eq!(lines[0], SettingsLine::Group("Modules".into()));
        let rows: Vec<(
            &str,
            &[crate::settings_pages::ModuleOption],
            &[crate::settings_pages::ModuleOption],
            bool,
            Option<String>,
            Option<SettingsAction>,
            Option<SettingsAction>,
        )> = lines
            .iter()
            .filter_map(|line| match line {
                SettingsLine::ModuleRow {
                    label,
                    hint,
                    place,
                    zone,
                    zone_disabled,
                    up,
                    down,
                } => Some((
                    label.as_str(),
                    place.as_slice(),
                    zone.as_slice(),
                    *zone_disabled,
                    hint.clone(),
                    *up,
                    *down,
                )),
                _ => None,
            })
            .collect();
        let labels: Vec<_> = rows.iter().map(|r| r.0).collect();
        assert_eq!(
            labels,
            [
                "Workspaces",
                "Active window",
                "Tray",
                "Clock",
                "Quick settings",
                "Notifications",
                "Clipboard",
                "Session",
                "Dictation",
                "Settings",
                "Applications",
            ]
        );
        let opt = |opts: &[crate::settings_pages::ModuleOption], label: &str| {
            opts.iter().find(|o| o.label == label).cloned().unwrap()
        };
        // Workspaces: Bar, start zone, up disabled at the zone head, down live.
        let ws = &rows[0];
        assert!(opt(ws.1, "Bar").active && !opt(ws.1, "Bar").disabled);
        assert!(opt(ws.2, "Start").active && !ws.3);
        assert!(ws.5.is_none());
        assert!(matches!(ws.6, Some(SettingsAction::ModuleOrder(_, 1))));
        assert!(
            matches!(
                opt(ws.1, "Off").action,
                Some(SettingsAction::ModulePlace(BarModule::Workspaces, 2))
            ),
            "Off action"
        );
        // Active window cannot stand on the Deck: the option is dimmed.
        assert!(opt(rows[1].1, "Deck").disabled);
        // Clipboard is off (lab-only module native does not carry): zone and
        // arrows are dimmed.
        let clip = &rows[6];
        assert!(opt(clip.1, "Off").active);
        assert!(clip.3 && clip.5.is_none() && clip.6.is_none());
        // Session is required: Off is dimmed and it carries the hint.
        let session = &rows[7];
        assert!(opt(session.1, "Off").disabled);
        assert_eq!(
            session.4.as_deref(),
            Some("Always there: it moves, it is never taken off.")
        );
        // Dictation lives in the Deck.
        let dict = &rows[8];
        assert!(opt(dict.1, "Deck").active);
        assert!(dict.3, "no Bar zone outside the Bar");

        // The Bar's own surface controls, below the module rows.
        let controls: Vec<_> = lines
            .iter()
            .filter(|line| {
                matches!(
                    line,
                    SettingsLine::Segment { .. }
                        | SettingsLine::Slider { .. }
                        | SettingsLine::Toggle { .. }
                )
            })
            .map(|line| line.label().to_owned())
            .collect();
        assert_eq!(
            controls,
            [
                "Spread",
                "Bar side",
                "Bar thickness",
                "Display",
                "Reserve its space",
                "Delay before hiding",
                "Module panels",
                "Open a panel",
                "Hover delay",
                "Panels snap to the corner",
                "Snap distance",
                "Panel glide",
                "Modules as bumps",
                "Direct manipulation",
                "Budding modules",
                "Drops",
                "Cube animation",
            ]
        );
        for (label, setting) in [
            ("Bar thickness", S::BarThickness),
            ("Delay before hiding", S::BarHideMs),
            ("Hover delay", S::BarPanelDwellMs),
            ("Snap distance", S::CornerSnapPx),
        ] {
            assert!(lines.iter().any(|line| matches!(
                line,
                SettingsLine::Slider {
                    label: l,
                    up: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if l == label && *s == setting
            )));
        }
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Segment { label, options, .. }
                if label == "Spread"
                    && options.iter().any(|o| o.active
                        && o.action == SettingsAction::Live(LiveControl::SurfaceChoice(S::BarSpread, 0)))
        )));
    }

    #[test]
    fn shell_edits_step_within_their_ranges() {
        let none = BarPreferenceOverrides::default();
        let edit = |action, from: &BarPreferenceOverrides| match bar_edit(action, None, from) {
            Some(BarEdit::Overrides(o)) => Some(o),
            _ => None,
        };
        let up = edit(SettingsAction::Step(ShellStep::Thickness, 1), &none).unwrap();
        assert_eq!(up.thickness.unwrap().get(), 64);
        // SET-03: up to the widened bound.
        let mut top = up;
        while let Some(next) = edit(SettingsAction::Step(ShellStep::Thickness, 1), &top) {
            top = next;
        }
        assert_eq!(top.thickness.unwrap().get(), 120);
        assert!(
            edit(SettingsAction::Step(ShellStep::Thickness, 1), &top).is_none(),
            "the end"
        );
        let deck = edit(SettingsAction::Step(ShellStep::DeckMagnify, -1), &none).unwrap();
        let t = deck.deck.unwrap();
        assert_eq!(
            (
                t.magnify.get(),
                t.reach.get(),
                t.tempo.get(),
                t.shoulder.get()
            ),
            (140, 25, 100, 24)
        );
        let clock = edit(SettingsAction::CycleClock(ClockField::Date), &none).unwrap();
        assert_eq!(clock.clock.map(|c| (c.hour24, c.date)), Some((false, true)));
        let status = edit(SettingsAction::ToggleStatus(StatusField::Bluetooth), &none).unwrap();
        assert!(!status.status_icons.unwrap().bluetooth && status.status_icons.unwrap().battery);
    }

    #[cfg(not(feature = "component-lab"))]
    #[test]
    fn the_module_catalogue_lists_the_bar_in_order_then_what_is_available() {
        use in_gnu_os_settings_read_model::BarModule as M;
        let layout = BarModuleLayout::from_groups([
            &[M::Logo, M::Workspaces, M::ActiveWindow],
            &[],
            &[M::StatusIcons, M::Power],
        ])
        .expect("valid layout");
        let lines = module_catalogue(&layout, true);
        let modules: Vec<(&str, &str)> = lines
            .iter()
            .filter_map(|l| match l {
                SettingsLine::Module { label, place, .. } => Some((label.as_str(), place.as_str())),
                _ => None,
            })
            .collect();
        // The donor's logo button is not booted: never offered.
        assert_eq!(
            modules,
            vec![
                ("Workspaces", "Start 1"),
                ("Active window", "Start 2"),
                ("Quick settings", "End 1"),
                ("Session", "End 2"),
                ("Tray", "Off the Bar"),
                ("Clock", "Off the Bar"),
                ("Notifications", "Off the Bar"),
                ("Settings", "Off the Bar"),
                ("Applications", "Off the Bar"),
            ]
        );
        let SettingsLine::Module {
            icon,
            detail,
            actions,
            ..
        } = &lines[1]
        else {
            panic!("a module line first");
        };
        assert_eq!(icon, "layout-grid");
        assert!(detail.ends_with("Bar, Workspace manager"), "{detail}");
        assert_eq!(
            *actions,
            Some([
                SettingsAction::ModuleGroup(M::Workspaces),
                SettingsAction::ModuleOrder(M::Workspaces, -1),
                SettingsAction::ModuleOrder(M::Workspaces, 1),
            ])
        );
        // Without a profile client, the place only.
        assert!(module_catalogue(&layout, false).iter().all(|l| !matches!(
            l,
            SettingsLine::Module {
                actions: Some(_),
                ..
            }
        )));
    }

    #[test]
    fn modules_move_between_groups_and_within_them() {
        use in_gnu_os_settings_read_model::BarModule as M;
        let none = BarPreferenceOverrides::default();
        let edit = |action, from: &BarPreferenceOverrides| match bar_edit(action, None, from) {
            Some(BarEdit::Overrides(o)) => Some(o),
            _ => None,
        };
        // The clock leaves the end group: hidden.
        let hidden = edit(SettingsAction::ModuleGroup(M::Clock), &none).unwrap();
        assert!(!hidden.modules.unwrap().groups()[2].contains(&M::Clock));
        assert!(
            hidden
                .modules
                .unwrap()
                .groups()
                .iter()
                .all(|g| !g.contains(&M::Clock))
        );
        // Hidden -> start, at its end.
        let start = edit(SettingsAction::ModuleGroup(M::Clock), &hidden).unwrap();
        assert_eq!(
            start.modules.unwrap().groups()[0],
            [M::Logo, M::Workspaces, M::Clock]
        );
        let earlier = edit(SettingsAction::ModuleOrder(M::Clock, -1), &start).unwrap();
        assert_eq!(
            earlier.modules.unwrap().groups()[0],
            [M::Logo, M::Clock, M::Workspaces]
        );
        assert!(
            edit(SettingsAction::ModuleOrder(M::Logo, -1), &earlier).is_none(),
            "first"
        );
    }

    #[test]
    fn module_place_and_zone_actions_edit_the_profile_layout_directly() {
        use in_gnu_os_settings_read_model::BarModule as M;
        let none = BarPreferenceOverrides::default();
        let edit = |action, from: &BarPreferenceOverrides| match bar_edit(action, None, from) {
            Some(BarEdit::Overrides(o)) => Some(o),
            _ => None,
        };
        let hidden = edit(SettingsAction::ModulePlace(M::Clock, 2), &none).unwrap();
        assert!(
            hidden
                .modules
                .as_ref()
                .unwrap()
                .groups()
                .iter()
                .all(|g| !g.contains(&M::Clock))
        );
        let shown = edit(SettingsAction::ModulePlace(M::Clock, 0), &hidden).unwrap();
        assert_eq!(
            shown.modules.unwrap().groups()[2].last().copied(),
            Some(M::Clock)
        );
        let centred = edit(SettingsAction::ModuleZone(M::Clock, 1), &none).unwrap();
        assert!(centred.modules.unwrap().groups()[1].contains(&M::Clock));
        assert!(
            edit(SettingsAction::ModulePlace(M::Clock, 1), &none).is_none(),
            "the Deck carrier is not invented for arbitrary Bar modules"
        );
    }

    #[test]
    fn the_deck_page_steps_the_wave_when_writable() {
        let (p, n, b, a) = empty();
        let mut f = facts(&p, &n, &b, &a);
        let read_only = page_lines(PageId::Deck, &f);
        assert!(read_only.contains(&SettingsLine::Value {
            label: "Magnification on hover".into(),
            value: "x1.50".into()
        }));
        assert!(read_only.contains(&SettingsLine::Value {
            label: "Reach of the wave".into(),
            value: "2.5 cards".into()
        }));
        f.profile_writes = true;
        f.profile_ready = true;
        let lines = page_lines(PageId::Deck, &f);
        assert_eq!(
            lines
                .iter()
                .filter(|l| matches!(l, SettingsLine::Slider { .. }))
                .count(),
            6,
            "Card size, Magnification, Name height, Token size, Reach and Tempo"
        );
        let edge = lines
            .iter()
            .find_map(|l| match l {
                SettingsLine::Segment { label, options, .. } if label == "Deck edge" => {
                    Some(options)
                }
                _ => None,
            })
            .expect("Deck edge segment");
        assert_eq!(
            edge.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(),
            ["Auto", "Bottom", "Top", "Left", "Right"]
        );
        assert_eq!(
            edge[1].action,
            SettingsAction::SetDeckEdge(Some(BarEdgePreference::Bottom))
        );
        assert_eq!(edge[0].action, SettingsAction::SetDeckEdge(None));
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Toggle {
                label,
                on: false,
                action: SettingsAction::CycleDeckHides,
                ..
            } if label == "Hidden until the edge"
        )));
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Toggle {
                label,
                on: false,
                action: SettingsAction::Live(LiveControl::Surface(
                    SurfaceSetting::DeckReserve,
                    1
                )),
                ..
            } if label == "Reserve its space"
        )));
    }

    #[test]
    fn set_deck_edge_writes_the_exact_edge_or_auto() {
        let step = |edge| match bar_edit(
            SettingsAction::SetDeckEdge(edge),
            None,
            &BarPreferenceOverrides::default(),
        ) {
            Some(BarEdit::Overrides(next)) => next.deck_edge,
            _ => panic!("the Deck's edge is an override"),
        };
        assert_eq!(step(None), None);
        assert_eq!(
            step(Some(BarEdgePreference::Left)),
            Some(BarEdgePreference::Left)
        );
        assert_eq!(SettingsAction::SetDeckEdge(None).slug(), "deck_edge_auto");
        assert_eq!(
            SettingsAction::SetDeckEdge(Some(BarEdgePreference::Top)).slug(),
            "deck_edge_top"
        );
    }

    #[test]
    fn the_deck_hides_steps_through_on_off_and_default() {
        let step = |action, from: &BarPreferenceOverrides| match bar_edit(action, None, from) {
            Some(BarEdit::Overrides(next)) => Some(next),
            _ => None,
        };
        let none = BarPreferenceOverrides::default();
        let on = step(SettingsAction::CycleDeckHides, &none).unwrap();
        assert_eq!(on.deck_hides, Some(true));
        let off = step(SettingsAction::CycleDeckHides, &on).unwrap();
        assert_eq!(off.deck_hides, Some(false));
        assert_eq!(
            step(SettingsAction::CycleDeckHides, &off)
                .unwrap()
                .deck_hides,
            None
        );
        assert_eq!(SettingsAction::CycleDeckHides.slug(), "deck_hides");
    }

    #[test]
    fn the_decks_form_steps_through_apart_fused_and_default() {
        let step = |action, from: &BarPreferenceOverrides| match bar_edit(action, None, from) {
            Some(BarEdit::Overrides(next)) => Some(next),
            _ => None,
        };
        let none = BarPreferenceOverrides::default();
        let apart = step(SettingsAction::CycleDeckForm, &none).unwrap();
        assert_eq!(apart.deck_form, Some(DeckForm::Apart));
        let fused = step(SettingsAction::CycleDeckForm, &apart).unwrap();
        assert_eq!(fused.deck_form, Some(DeckForm::Fused));
        assert_eq!(
            step(SettingsAction::CycleDeckForm, &fused)
                .unwrap()
                .deck_form,
            None
        );
        assert_eq!(SettingsAction::CycleDeckForm.slug(), "deck_form");
    }

    #[test]
    fn the_decks_edge_steps_through_every_edge_and_auto() {
        let step = |from: &BarPreferenceOverrides| match bar_edit(
            SettingsAction::CycleDeckEdge,
            None,
            from,
        ) {
            Some(BarEdit::Overrides(next)) => next,
            _ => panic!("the Deck's edge is an override"),
        };
        let mut at = BarPreferenceOverrides::default();
        let mut seen = Vec::new();
        for _ in 0..5 {
            at = step(&at);
            seen.push(at.deck_edge);
        }
        assert_eq!(
            seen,
            [
                Some(BarEdgePreference::Bottom),
                Some(BarEdgePreference::Top),
                Some(BarEdgePreference::Left),
                Some(BarEdgePreference::Right),
                None,
            ]
        );
        assert_eq!(SettingsAction::CycleDeckEdge.slug(), "deck_edge");
    }

    #[cfg(not(feature = "component-lab"))]
    #[test]
    fn a_ready_profile_turns_bar_values_into_controls() {
        let (p, n, b, a) = empty();
        let mut f = facts(&p, &n, &b, &a);
        f.profile_writes = true;
        f.profile_ready = true;
        f.profile_status = Some("Current");
        let kinds: Vec<_> = page_lines(PageId::Bar, &f)
            .iter()
            .map(SettingsLine::name)
            .collect();
        // Edge, always visible, show on hover, reserve space when shown
        // (BAR-03A), then the workspaces.
        assert_eq!(
            &kinds[..8],
            [
                "header", "choice", "choice", "choice", "choice", "stepper", "choice", "choice"
            ]
        );
        assert_eq!(&kinds[kinds.len() - 2..], ["value", "caption"]);
        // BAR-01E: the shell preferences follow as controls.
        let lines = page_lines(PageId::Bar, &f);
        for label in [
            "Thickness",
            "Density",
            "Travel speed",
            "Motion speed",
            "Title width",
        ] {
            assert!(
                lines
                    .iter()
                    .any(|l| matches!(l, SettingsLine::Stepper { label: x, .. } if x == label)),
                "{label}"
            );
        }
        // MODS-01B: the clock in the catalogue, at its place, movable.
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Module { label, place, actions: Some(_), .. }
                if label == "Clock" && place == "End 2")));
        f.profile_ready = false;
        let waiting = page_lines(PageId::Bar, &f);
        assert!(waiting.iter().all(|l| !matches!(
            l,
            SettingsLine::Module {
                actions: Some(_),
                ..
            }
        )));
        let lock_choice = |line: &SettingsLine| {
            matches!(
                line,
                SettingsLine::Choice {
                    action: SettingsAction::Live(LiveControl::Surface(
                        SurfaceSetting::BarLayoutLocked,
                        1
                    )),
                    ..
                }
            )
        };
        assert!(
            waiting
                .iter()
                .filter(|line| !lock_choice(line))
                .all(|l| !matches!(l, SettingsLine::Choice { .. }))
        );
        assert!(waiting.last().unwrap().label().contains("Waiting"));
    }

    #[test]
    fn actions_step_through_the_typed_domain_only() {
        use in_gnu_os_settings_read_model::{WorkspaceDisplayCount, WorkspaceDisplayMode};
        let none = BarPreferenceOverrides::default();
        assert_eq!(
            bar_edit(
                SettingsAction::CycleEdge,
                Some(BarEdgePreference::Left),
                &none
            ),
            Some(BarEdit::Edge(BarEdgePreference::Top))
        );
        let step = |action, from: &BarPreferenceOverrides| match bar_edit(action, None, from) {
            Some(BarEdit::Overrides(next)) => Some(next),
            _ => None,
        };
        let on = step(SettingsAction::CyclePersistent, &none).unwrap();
        assert_eq!(on.persistent, Some(true));
        let off = step(SettingsAction::CyclePersistent, &on).unwrap();
        assert_eq!(off.persistent, Some(false));
        assert_eq!(step(SettingsAction::CyclePersistent, &off).unwrap(), none);
        // BAR-03A: the reservation of a Bar shown on hover, and nothing else.
        let reserves = step(SettingsAction::CycleRevealReserves, &none).unwrap();
        assert_eq!(reserves.reveal_reserves, Some(true));
        let overlays = step(SettingsAction::CycleRevealReserves, &reserves).unwrap();
        assert_eq!(overlays.reveal_reserves, Some(false));
        assert_eq!(
            step(SettingsAction::CycleRevealReserves, &overlays).unwrap(),
            none
        );
        let six = step(SettingsAction::WorkspaceCountUp, &none).unwrap();
        assert_eq!(six.workspace_count.map(|c| c.get()), Some(6));
        let mut one = none.clone();
        one.workspace_count = Some(WorkspaceDisplayCount::try_from(1i64).unwrap());
        assert_eq!(step(SettingsAction::WorkspaceCountDown, &one), None);
        let mut icons = none.clone();
        icons.workspace_display = Some(WorkspaceDisplayMode::Icons);
        assert_eq!(
            step(SettingsAction::CycleWorkspaceDisplay, &icons)
                .unwrap()
                .workspace_display,
            None
        );
    }

    #[test]
    fn connectivity_pages_reuse_the_popout_rows() {
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        assert_eq!(
            page_lines(PageId::Power, &f)[1],
            SettingsLine::Info {
                kind: InfoRowKind::Text,
                label: "Power profile: Balanced".into()
            }
        );
        assert_eq!(
            page_lines(PageId::Network, &f)[1].label(),
            "Network status unavailable"
        );
        assert_eq!(
            page_lines(PageId::Audio, &f)[1].label(),
            "Audio status unavailable"
        );
    }

    fn keyboard_actions(lines: &[SettingsLine]) -> Vec<LiveControl> {
        lines
            .iter()
            .filter_map(|line| match line {
                SettingsLine::Choice {
                    action: SettingsAction::Live(control),
                    ..
                } => Some(*control),
                _ => None,
            })
            .filter(|control| {
                matches!(
                    control,
                    LiveControl::KeyboardPicker
                        | LiveControl::KeyboardChoose(_)
                        | LiveControl::KeyboardClear
                )
            })
            .collect()
    }

    #[test]
    fn the_keyboard_section_offers_nothing_this_build_or_moment_cannot_do() {
        use crate::settings_keyboard::KeyboardFacts;
        // No profile client compiled in: said, never offered.
        let lines = keyboard_lines(&KeyboardFacts::NONE);
        assert!(keyboard_actions(&lines).is_empty());
        assert!(lines.iter().any(|l| matches!(l, SettingsLine::Caption(_))));
        // Unknown (authority unavailable) or busy: shown, not actionable.
        for facts in [
            KeyboardFacts {
                writable: true,
                ..KeyboardFacts::NONE
            },
            KeyboardFacts {
                writable: true,
                busy: true,
                current: Some(Some("ca fr".into())),
                ..KeyboardFacts::NONE
            },
        ] {
            assert!(keyboard_actions(&keyboard_lines(&facts)).is_empty());
        }
    }

    #[test]
    fn the_keyboard_layout_opens_a_picker_and_clears_only_what_the_profile_holds() {
        use crate::settings_keyboard::{KeyboardFacts, KeyboardPickerFacts};
        let none = KeyboardFacts {
            writable: true,
            current: Some(None),
            ..KeyboardFacts::NONE
        };
        assert_eq!(
            keyboard_actions(&keyboard_lines(&none)),
            [LiveControl::KeyboardPicker]
        );
        let held = KeyboardFacts {
            current: Some(Some("ca fr".into())),
            status: Some("Saved.".into()),
            ..none.clone()
        };
        let lines = keyboard_lines(&held);
        assert_eq!(
            keyboard_actions(&lines),
            [LiveControl::KeyboardPicker, LiveControl::KeyboardClear]
        );
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Choice { value, .. } if value == "ca fr")));
        assert!(lines.contains(&SettingsLine::Caption("Saved.".into())));

        let open = KeyboardFacts {
            picker: Some(KeyboardPickerFacts {
                query: "can".into(),
                shown: vec![
                    ("French (Canada) · ca".into(), false),
                    ("French (Canada, legacy) · ca fr-legacy".into(), true),
                    ("English (Canada) · ca eng".into(), false),
                ],
                more: 4,
                error: None,
            }),
            ..held
        };
        let lines = keyboard_lines(&open);
        assert_eq!(
            keyboard_actions(&lines),
            [
                LiveControl::KeyboardPicker,
                LiveControl::KeyboardChoose(0),
                LiveControl::KeyboardChoose(2),
                LiveControl::KeyboardClear,
            ]
        );
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Value { label, value } if label.contains("legacy") && value == "Current")));
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Value { value, .. } if value == "can|")));
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Caption(text) if text.starts_with("4 "))));
    }

    #[test]
    fn an_unreadable_layout_list_is_said_on_the_page() {
        use crate::settings_keyboard::{KeyboardFacts, KeyboardPickerFacts};
        let facts = KeyboardFacts {
            writable: true,
            current: Some(None),
            picker: Some(KeyboardPickerFacts {
                error: Some("/usr/share/X11/xkb/rules/evdev.lst: not found".into()),
                ..KeyboardPickerFacts::default()
            }),
            ..KeyboardFacts::NONE
        };
        let lines = keyboard_lines(&facts);
        assert_eq!(keyboard_actions(&lines), [LiveControl::KeyboardPicker]);
        assert!(lines.iter().any(|l| matches!(l,
            SettingsLine::Caption(text) if text.contains("evdev.lst"))));
    }

    // DECK-MOD-01: the Deck's modules in Settings › Deck.

    #[test]
    fn the_deck_page_lists_its_modules_pinned_first_then_those_to_pin_back() {
        use crate::deck_modules::{DeckModuleId as M, DeckModules};
        let (p, n, b, a) = empty();
        let modules = DeckModules::default().unpin(M::Dictation).unwrap();
        let mut f = facts(&p, &n, &b, &a);
        f.deck_modules = Some((&modules, true));
        let lines = page_lines(PageId::Deck, &f);
        let found: Vec<(&str, &str, bool, bool)> = lines
            .iter()
            .filter_map(|line| match line {
                SettingsLine::Module {
                    icon,
                    place,
                    actions,
                    fixed,
                    ..
                } => Some((icon.as_str(), place.as_str(), actions.is_some(), *fixed)),
                _ => None,
            })
            .collect();
        // The AppStack and Settings move but their place is no control.
        assert_eq!(
            found,
            vec![
                ("settings", "Always in the Deck · 1", true, true),
                ("apps", "Always in the Deck · 2", true, true),
                ("microphone", "Not in the Deck", true, false),
            ]
        );
        // A store that cannot be written shows the modules without actions.
        f.deck_modules = Some((&modules, false));
        assert!(page_lines(PageId::Deck, &f).iter().all(|line| !matches!(
            line,
            SettingsLine::Module {
                actions: Some(_),
                ..
            }
        )));
        // No Deck: no modules section.
        f.deck_modules = None;
        assert!(
            !page_lines(PageId::Deck, &f)
                .iter()
                .any(|line| matches!(line, SettingsLine::Module { .. }))
        );
    }

    #[test]
    fn deck_module_actions_pin_unpin_and_move_with_typed_refusals() {
        use crate::deck_modules::{DeckModuleId as M, DeckModules, ModuleEditRefusal as R};
        let all = DeckModules::default();
        let unpinned = deck_module_edit(SettingsAction::DeckModulePin(M::Dictation), &all)
            .unwrap()
            .unwrap();
        assert_eq!(unpinned.order(), &[M::Settings, M::AppStack]);
        let back = deck_module_edit(SettingsAction::DeckModulePin(M::Dictation), &unpinned)
            .unwrap()
            .unwrap();
        assert_eq!(back, all);
        assert_eq!(
            deck_module_edit(SettingsAction::DeckModulePin(M::AppStack), &all),
            Some(Err(R::NotRemovable))
        );
        let earlier = deck_module_edit(SettingsAction::DeckModuleOrder(M::AppStack, -1), &all)
            .unwrap()
            .unwrap();
        assert_eq!(earlier.order(), &[M::Dictation, M::AppStack, M::Settings]);
        // At an end, a move changes nothing.
        assert_eq!(
            deck_module_edit(SettingsAction::DeckModuleOrder(M::AppStack, 1), &all),
            Some(Ok(all.clone()))
        );
        assert_eq!(
            deck_module_edit(SettingsAction::DeckModuleOrder(M::Dictation, 1), &unpinned),
            Some(Err(R::NotPinned))
        );
        assert_eq!(deck_module_edit(SettingsAction::CycleEdge, &all), None);
    }
    #[test]
    fn the_bar_layout_lock_closes_settings_module_edits_too() {
        use in_gnu_os_settings_read_model::BarModule as M;
        assert!(bar_layout_edit_allowed(
            SettingsAction::ModuleGroup(M::Clock),
            false
        ));
        assert!(bar_layout_edit_allowed(
            SettingsAction::ModuleOrder(M::Clock, 1),
            false
        ));
        assert!(!bar_layout_edit_allowed(
            SettingsAction::ModuleGroup(M::Clock),
            true
        ));
        assert!(!bar_layout_edit_allowed(
            SettingsAction::ModuleOrder(M::Clock, -1),
            true
        ));
        // Non-layout Bar settings stay reachable; only module edits close.
        assert!(bar_layout_edit_allowed(SettingsAction::CycleEdge, true));
        assert!(bar_layout_edit_allowed(
            SettingsAction::WorkspaceCountUp,
            true
        ));
    }
    #[cfg(feature = "component-lab")]
    #[test]
    fn the_round_setting_reaches_the_page_the_render_radius_and_survives_a_reload() {
        use super::SurfaceSetting as S;
        use crate::surface_prefs::{MaterialSpring, SurfacePrefs, parse_surfaces};
        fn advanced(prefs: &SurfacePrefs) -> Vec<SettingsLine> {
            let (p, n, b, a) = empty();
            let live = LiveFacts {
                surfaces: prefs.clone(),
                ..LiveFacts::default()
            };
            let facts = SettingsFacts {
                live: &live,
                ..facts(&p, &n, &b, &a)
            };
            page_lines(PageId::Advanced, &facts)
        }
        let value = |lines: &[SettingsLine], setting: S| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Slider {
                    value,
                    up: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if *s == setting => Some(value.clone()),
                SettingsLine::Segment { options, .. } => options
                    .iter()
                    .find(|o| {
                        o.action == SettingsAction::Live(LiveControl::SurfaceChoice(setting, 1))
                    })
                    .map(|_| String::new()),
                _ => None,
            })
        };
        let defaults = SurfacePrefs::default();
        assert_eq!(
            value(&advanced(&defaults), S::Round).as_deref(),
            Some("10 px")
        );
        assert_eq!(
            crate::product_design::ProductRadius::control_for(&defaults),
            10.0
        );

        // Set Arrondi to 7: page value -> render radius -> save/reload ->
        // page value -> back to the default.
        let mut p = SurfacePrefs::default();
        p.shape.round_px = 7;
        assert_eq!(value(&advanced(&p), S::Round).as_deref(), Some("7 px"));
        assert_eq!(crate::product_design::ProductRadius::control_for(&p), 7.0);

        let saved = serde_json::to_string(&p).unwrap();
        let reloaded = parse_surfaces(&saved);
        assert_eq!(reloaded.shape.round_px, 7);
        assert_eq!(
            crate::product_design::ProductRadius::control_for(&reloaded),
            7.0
        );
        assert_eq!(
            value(&advanced(&reloaded), S::Round).as_deref(),
            Some("7 px")
        );

        let back = parse_surfaces(&serde_json::to_string(&SurfacePrefs::default()).unwrap());
        assert_eq!(
            crate::product_design::ProductRadius::control_for(&back),
            10.0
        );
        assert_eq!(value(&advanced(&back), S::Round).as_deref(), Some("10 px"));

        // S-005 dependency: the custom spring exposes its three controls;
        // a named preset shows them as read-only values.
        assert_eq!(defaults.material_spring.preset, MaterialSpring::Regle);
        let lines = advanced(&defaults);
        for setting in [S::MaterialStiffness, S::MaterialDamping, S::MaterialMass] {
            assert!(
                value(&lines, setting).is_some(),
                "{setting:?} is live on Custom"
            );
        }
        let mut named = SurfacePrefs::default();
        named.material_spring.preset = MaterialSpring::Net;
        let lines = advanced(&named);
        for setting in [S::MaterialStiffness, S::MaterialDamping, S::MaterialMass] {
            assert!(
                lines.iter().any(|line| matches!(
                    line,
                    SettingsLine::Slider { label, disabled: true, .. }
                        if matches!(
                            (label.as_str(), setting),
                            ("Stiffness", S::MaterialStiffness)
                                | ("Damping", S::MaterialDamping)
                                | ("Mass", S::MaterialMass)
                        )
                )),
                "{setting:?} is dimmed on Crisp"
            );
        }
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_dictation_distance_only_applies_to_the_companion_bubble() {
        use super::SurfaceSetting as S;
        use crate::surface_prefs::SurfacePrefs;
        let page = |prefs: &SurfacePrefs| {
            let (p, n, b, a) = empty();
            let live = LiveFacts {
                surfaces: prefs.clone(),
                ..LiveFacts::default()
            };
            let facts = SettingsFacts {
                live: &live,
                ..facts(&p, &n, &b, &a)
            };
            page_lines(PageId::Dictation, &facts)
        };
        let actions = |lines: &[SettingsLine]| {
            lines
                .iter()
                .filter_map(|line| match line {
                    SettingsLine::Stepper {
                        up: SettingsAction::Live(LiveControl::Surface(s, _)),
                        ..
                    } => Some(*s),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let mut prefs = SurfacePrefs::default();
        assert_eq!(prefs.dictation_bubble, 0);
        let lines = page(&prefs);
        assert!(actions(&lines).contains(&S::DictationCompanionGap));
        for form in [1, 2] {
            prefs.dictation_bubble = form;
            let lines = page(&prefs);
            assert!(
                !actions(&lines).contains(&S::DictationCompanionGap),
                "form {form} offers no companion distance control"
            );
            assert!(lines.iter().any(|line| matches!(
                line,
                SettingsLine::Value { label, .. } if label.contains("distance")
            )));
            assert!(actions(&lines).contains(&S::DictationBubble));
        }
    }
    #[cfg(feature = "component-lab")]
    #[test]
    fn the_frame_and_deck_settings_reach_the_render_values_and_survive_a_reload() {
        use super::SurfaceSetting as S;
        use crate::surface_prefs::{MaterialSpring, SurfacePrefs, parse_surfaces};
        fn advanced(prefs: &SurfacePrefs) -> Vec<SettingsLine> {
            let (p, n, b, a) = empty();
            let live = LiveFacts {
                surfaces: prefs.clone(),
                ..LiveFacts::default()
            };
            let facts = SettingsFacts {
                live: &live,
                ..facts(&p, &n, &b, &a)
            };
            page_lines(PageId::Advanced, &facts)
        }
        let value = |lines: &[SettingsLine], setting: S| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Slider {
                    value,
                    up: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if *s == setting => Some(value.clone()),
                SettingsLine::Choice {
                    value,
                    action: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if *s == setting => Some(value.clone()),
                _ => None,
            })
        };
        let defaults = SurfacePrefs::default();
        let lines = advanced(&defaults);
        assert_eq!(value(&lines, S::FrameThickness).as_deref(), Some("10 px"));
        assert_eq!(value(&lines, S::FrameRounding).as_deref(), Some("25 px"));
        assert_eq!(value(&lines, S::DeckGap).as_deref(), Some("10 px"));
        assert_eq!(value(&lines, S::DeckPad).as_deref(), Some("10 px"));
        assert_eq!(value(&lines, S::ShapeJointFillet).as_deref(), Some("30 px"));
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Segment { label, options, .. }
                if label == "Hole corners"
                    && options.iter().any(|o| o.label == "Circular" && o.active)
        )));
        assert_eq!(crate::reference_bar::border_thickness_for(&defaults), 10.0);
        assert_eq!(crate::reference_bar::border_rounding_for(&defaults), 25.0);
        assert_eq!(crate::deck::gap_for(&defaults), 10.0);
        assert_eq!(crate::deck::pad_for(&defaults), 10.0);
        assert_eq!(crate::shell_field_paint::joint_fillet_for(&defaults), 30.0);
        assert!(crate::shell_field_paint::enabled_for(&defaults));

        // Move every frame/deck control, including the hole's corner shape:
        // page value -> render function -> save/reload -> same everywhere.
        let mut p = SurfacePrefs::default();
        p.shape.frame_thickness_px = 14;
        p.shape.frame_rounding_px = 32;
        p.shape.deck_gap_px = 6;
        p.shape.deck_pad_px = 12;
        p.shape.joint_fillet_px = 20;
        p.shape.step_hole_corner();
        p.shape.round_px = 7;
        p.material.shell_field = false;
        assert!(p.is_valid());
        let lines = advanced(&p);
        assert_eq!(value(&lines, S::FrameThickness).as_deref(), Some("14 px"));
        assert_eq!(value(&lines, S::FrameRounding).as_deref(), Some("32 px"));
        assert_eq!(value(&lines, S::DeckGap).as_deref(), Some("6 px"));
        assert_eq!(value(&lines, S::DeckPad).as_deref(), Some("12 px"));
        assert_eq!(value(&lines, S::ShapeJointFillet).as_deref(), Some("20 px"));
        assert_eq!(value(&lines, S::Round).as_deref(), Some("7 px"));
        assert_eq!(crate::reference_bar::border_thickness_for(&p), 14.0);
        assert_eq!(crate::reference_bar::border_rounding_for(&p), 32.0);
        assert_eq!(crate::deck::gap_for(&p), 6.0);
        assert_eq!(crate::deck::pad_for(&p), 12.0);
        assert_eq!(crate::shell_field_paint::joint_fillet_for(&p), 20.0);
        assert!(!crate::shell_field_paint::enabled_for(&p));
        assert_ne!(
            crate::reference_bar::hole_corner_for(&p),
            crate::reference_bar::hole_corner_for(&defaults)
        );
        assert_eq!(crate::panel_rail::radius_for(&p), 7.0);

        let reloaded = parse_surfaces(&serde_json::to_string(&p).unwrap());
        assert_eq!(reloaded, p);
        assert_eq!(crate::reference_bar::border_thickness_for(&reloaded), 14.0);
        assert_eq!(crate::reference_bar::border_rounding_for(&reloaded), 32.0);
        assert_eq!(crate::deck::gap_for(&reloaded), 6.0);
        assert_eq!(crate::deck::pad_for(&reloaded), 12.0);
        assert_eq!(crate::shell_field_paint::joint_fillet_for(&reloaded), 20.0);
        assert_eq!(
            crate::reference_bar::hole_corner_for(&reloaded),
            crate::reference_bar::hole_corner_for(&p)
        );

        // Extrusion preset -> page -> spring config -> reload -> default.
        let mut spring = SurfacePrefs::default();
        spring.material_spring.preset = MaterialSpring::Vif;
        let custom = spring.material_spring.spring_config();
        let default_spring = defaults.material_spring.spring_config();
        assert_ne!(custom.stiffness, default_spring.stiffness);
        let lines = advanced(&spring);
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Slider { label, disabled: true, .. } if label == "Stiffness"
        )));
        let reloaded = parse_surfaces(&serde_json::to_string(&spring).unwrap());
        assert_eq!(reloaded.material_spring, spring.material_spring);
        assert_eq!(reloaded.material_spring.spring_config(), custom);
        let back = parse_surfaces(&serde_json::to_string(&SurfacePrefs::default()).unwrap());
        assert_eq!(back, defaults);
        assert_eq!(crate::reference_bar::border_thickness_for(&back), 10.0);
        assert_eq!(back.material_spring.spring_config(), default_spring);
    }
    #[cfg(feature = "component-lab")]
    #[test]
    fn the_surfaces_page_values_reach_the_render_and_survive_a_reload() {
        use super::SurfaceSetting as S;
        use crate::surface_prefs::{SurfacePrefs, parse_surfaces};
        fn surfaces(prefs: &SurfacePrefs) -> Vec<SettingsLine> {
            let (p, n, b, a) = empty();
            let live = LiveFacts {
                surfaces: prefs.clone(),
                ..LiveFacts::default()
            };
            let facts = SettingsFacts {
                live: &live,
                ..facts(&p, &n, &b, &a)
            };
            page_lines(PageId::Surfaces, &facts)
        }
        let value = |lines: &[SettingsLine], setting: S| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Stepper {
                    value,
                    up: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                }
                | SettingsLine::Choice {
                    value,
                    action: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if *s == setting => Some(value.clone()),
                _ => None,
            })
        };
        let defaults = SurfacePrefs::default();
        let lines = surfaces(&defaults);
        assert_eq!(value(&lines, S::OsdDwell).as_deref(), Some("1.6 s"));
        assert_eq!(value(&lines, S::SessionHold).as_deref(), Some("1.0 s"));
        assert_eq!(value(&lines, S::DashboardWidth).as_deref(), Some("520 px"));
        assert_eq!(value(&lines, S::ClockScale).as_deref(), Some("100 %"));
        assert_eq!(value(&lines, S::DesktopClock).as_deref(), Some("On"));
        assert_eq!(
            crate::dashboard_panel::dashboard_width_for(&defaults),
            520.0
        );
        assert_eq!(
            crate::dashboard_panel::shown_tabs_for(&defaults).len(),
            crate::dashboard_panel::DashTab::ALL.len()
        );

        // Change the values: the page, the render functions and the reload
        // agree; the dashboard's visible tabs honor the hidden set with one
        // tab kept.
        let mut p = SurfacePrefs {
            osd_dwell_ms: 2500,
            session_hold_ms: 1500,
            dashboard_width: 640,
            clock_scale_pct: 130,
            clock_date: false,
            clock_seconds: true,
            desktop_clock: false,
            desktop_visualiser: false,
            visualiser_scale_pct: 80,
            workspaces_tile_px: 160,
            workspaces_windows: 10,
            ..SurfacePrefs::default()
        };
        p.dashboard_hidden_tabs.insert("resources".into());
        assert!(p.is_valid());
        let lines = surfaces(&p);
        assert_eq!(value(&lines, S::OsdDwell).as_deref(), Some("2.5 s"));
        assert_eq!(value(&lines, S::SessionHold).as_deref(), Some("1.5 s"));
        assert_eq!(value(&lines, S::DashboardWidth).as_deref(), Some("640 px"));
        assert_eq!(value(&lines, S::ClockScale).as_deref(), Some("130 %"));
        assert_eq!(value(&lines, S::ClockSeconds).as_deref(), Some("On"));
        assert_eq!(value(&lines, S::DesktopClock).as_deref(), Some("Off"));
        assert_eq!(value(&lines, S::DesktopVisualiser).as_deref(), Some("Off"));
        assert_eq!(value(&lines, S::VisualiserScale).as_deref(), Some("80 %"));
        assert_eq!(value(&lines, S::WorkspacesTile).as_deref(), Some("160 px"));
        assert_eq!(value(&lines, S::WorkspacesWindows).as_deref(), Some("10"));
        assert_eq!(crate::dashboard_panel::dashboard_width_for(&p), 640.0);
        let tabs = crate::dashboard_panel::shown_tabs_for(&p);
        assert_eq!(tabs.len(), crate::dashboard_panel::DashTab::ALL.len() - 1);
        assert!(!tabs.contains(&crate::dashboard_panel::DashTab::Resources));

        let reloaded = parse_surfaces(&serde_json::to_string(&p).unwrap());
        assert_eq!(reloaded, p);
        assert_eq!(
            crate::dashboard_panel::dashboard_width_for(&reloaded),
            640.0
        );
        assert_eq!(crate::dashboard_panel::shown_tabs_for(&reloaded), tabs);
        let back = parse_surfaces(&serde_json::to_string(&SurfacePrefs::default()).unwrap());
        assert_eq!(back, defaults);
        assert_eq!(crate::dashboard_panel::dashboard_width_for(&back), 520.0);
        assert_eq!(
            crate::dashboard_panel::shown_tabs_for(&back).len(),
            crate::dashboard_panel::DashTab::ALL.len()
        );
    }
    #[cfg(feature = "component-lab")]
    #[test]
    fn the_appearance_material_reaches_the_page_and_survives_a_reload() {
        use super::SurfaceSetting as S;
        use crate::surface_prefs::{MaterialPrefs, SurfacePrefs, Tint, parse_surfaces};
        fn appearance(prefs: &SurfacePrefs) -> Vec<SettingsLine> {
            let (p, n, b, a) = empty();
            let live = LiveFacts {
                surfaces: prefs.clone(),
                ..LiveFacts::default()
            };
            let facts = SettingsFacts {
                live: &live,
                ..facts(&p, &n, &b, &a)
            };
            page_lines(PageId::Appearance, &facts)
        }
        let slider = |lines: &[SettingsLine], setting: S| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Slider {
                    value,
                    up: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if *s == setting => Some(value.clone()),
                _ => None,
            })
        };
        let active_tint = |lines: &[SettingsLine]| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Segment { label, options, .. } if label == "Tint" => {
                    options.iter().find(|o| o.active).map(|o| o.label.clone())
                }
                _ => None,
            })
        };
        let defaults = SurfacePrefs::default();
        let lines = appearance(&defaults);
        assert_eq!(active_tint(&lines).as_deref(), Some("Graphite"));
        assert_eq!(slider(&lines, S::ShellOpacity).as_deref(), Some("0.84"));
        assert_eq!(
            slider(&lines, S::MaterialBlurRadius).as_deref(),
            Some("22 px")
        );
        assert_eq!(slider(&lines, S::EdgeLight).as_deref(), Some("0.36"));
        assert_eq!(slider(&lines, S::MaterialLight).as_deref(), Some("0"));
        assert_eq!(slider(&lines, S::LightAngle).as_deref(), Some("315°"));
        assert_eq!(slider(&lines, S::MaterialGrain).as_deref(), Some("0"));
        assert_eq!(slider(&lines, S::MaterialGlass).as_deref(), Some("0 px"));

        let mut p = SurfacePrefs::default();
        p.material.shell_opacity_pct = 70;
        p.material.tint = Tint::Slate;
        p.material.blur_radius_px = 30;
        p.material.edge_light_bp = 50;
        p.material.light_pct = 25;
        p.material.light_angle_deg = 45;
        p.material.grain_bp = 6;
        p.material.glass_px = 12;
        assert!(p.is_valid());
        let lines = appearance(&p);
        assert_eq!(active_tint(&lines).as_deref(), Some("Product slate"));
        assert_eq!(slider(&lines, S::ShellOpacity).as_deref(), Some("0.70"));
        assert_eq!(
            slider(&lines, S::MaterialBlurRadius).as_deref(),
            Some("30 px")
        );
        assert_eq!(slider(&lines, S::EdgeLight).as_deref(), Some("0.50"));
        assert_eq!(slider(&lines, S::MaterialLight).as_deref(), Some("0.25"));
        assert_eq!(slider(&lines, S::LightAngle).as_deref(), Some("45°"));
        assert_eq!(slider(&lines, S::MaterialGrain).as_deref(), Some("0.06"));
        assert_eq!(slider(&lines, S::MaterialGlass).as_deref(), Some("12 px"));

        let reloaded = parse_surfaces(&serde_json::to_string(&p).unwrap());
        assert_eq!(reloaded, p);
        let lines = appearance(&reloaded);
        assert_eq!(active_tint(&lines).as_deref(), Some("Product slate"));
        assert_eq!(slider(&lines, S::ShellOpacity).as_deref(), Some("0.70"));
        assert_eq!(
            slider(&lines, S::MaterialBlurRadius).as_deref(),
            Some("30 px")
        );
        let back = parse_surfaces(&serde_json::to_string(&SurfacePrefs::default()).unwrap());
        assert_eq!(back, defaults);
        assert_eq!(back.material, MaterialPrefs::DEFAULT);
        assert_eq!(
            slider(&appearance(&back), S::ShellOpacity).as_deref(),
            Some("0.84")
        );
        let bad = MaterialPrefs {
            blur_radius_px: 60,
            ..MaterialPrefs::default()
        };
        assert!(!bad.is_valid());
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_behaviour_page_values_and_the_aim_dependency_survive_a_reload() {
        use super::SurfaceSetting as S;
        use crate::surface_prefs::{SurfacePrefs, Timing, parse_surfaces};
        fn behaviour(prefs: &SurfacePrefs) -> Vec<SettingsLine> {
            let (p, n, b, a) = empty();
            let live = LiveFacts {
                surfaces: prefs.clone(),
                ..LiveFacts::default()
            };
            let facts = SettingsFacts {
                live: &live,
                ..facts(&p, &n, &b, &a)
            };
            page_lines(PageId::Behaviour, &facts)
        }
        let value = |lines: &[SettingsLine], setting: S| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Stepper {
                    value,
                    up: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                }
                | SettingsLine::Choice {
                    value,
                    action: SettingsAction::Live(LiveControl::Surface(s, 1)),
                    ..
                } if *s == setting => Some(value.clone()),
                _ => None,
            })
        };
        let defaults = SurfacePrefs::default();
        let lines = behaviour(&defaults);
        assert_eq!(value(&lines, S::WarmHandoff).as_deref(), Some("On"));
        assert_eq!(value(&lines, S::Aim).as_deref(), Some("On"));
        assert_eq!(value(&lines, S::AimSlack).as_deref(), Some("12 px"));
        assert_eq!(value(&lines, S::AimSpeed).as_deref(), Some("150 px/s"));
        assert_eq!(value(&lines, S::AimWindow).as_deref(), Some("100 ms"));
        assert_eq!(value(&lines, S::LiftPress).as_deref(), Some("350 ms"));
        assert_eq!(value(&lines, S::HideReach).as_deref(), Some("48 px"));
        assert_eq!(value(&lines, S::SheetDwell).as_deref(), Some("450 ms"));
        assert_eq!(value(&lines, S::DeckRevealStrip).as_deref(), Some("10 px"));
        assert_eq!(
            defaults.behaviour.lift_press(),
            std::time::Duration::from_millis(350)
        );
        assert_eq!(defaults.behaviour.timing(0), Some(Timing::new(0, 280)));

        let mut p = SurfacePrefs::default();
        p.behaviour.workspaces = Timing::new(120, 300);
        p.behaviour.warm_handoff = false;
        p.behaviour.aim = false;
        p.behaviour.aim_slack_px = 16;
        p.behaviour.aim_min_speed = 200;
        p.behaviour.aim_window_ms = 150;
        p.behaviour.launch_feedback_s = 0;
        p.behaviour.lift_press_ms = 500;
        p.behaviour.hide_reach_px = 70;
        p.behaviour.sheet_dwell_ms = 600;
        p.behaviour.deck_reveal_strip_px = 16;
        p.behaviour.deck_reveal_delay_ms = 250;
        p.behaviour.deck_hide_delay_ms = 800;
        assert!(p.is_valid());
        let lines = behaviour(&p);
        assert_eq!(value(&lines, S::WarmHandoff).as_deref(), Some("Off"));
        assert_eq!(value(&lines, S::Aim).as_deref(), Some("Off"));
        assert_eq!(value(&lines, S::LaunchFeedback).as_deref(), Some("Off"));
        assert_eq!(value(&lines, S::Dwell(0)).as_deref(), Some("120 ms"));
        assert_eq!(value(&lines, S::Grace(0)).as_deref(), Some("300 ms"));
        assert_eq!(value(&lines, S::LiftPress).as_deref(), Some("500 ms"));
        assert_eq!(value(&lines, S::HideReach).as_deref(), Some("70 px"));
        assert_eq!(value(&lines, S::SheetDwell).as_deref(), Some("600 ms"));
        assert_eq!(value(&lines, S::DeckRevealStrip).as_deref(), Some("16 px"));
        assert_eq!(value(&lines, S::DeckRevealDelay).as_deref(), Some("250 ms"));
        assert_eq!(value(&lines, S::DeckHideDelay).as_deref(), Some("800 ms"));
        // S-005: the aim controls disappear while the aim is off, and come
        // back with their stored values when it is on.
        for setting in [S::AimSlack, S::AimSpeed, S::AimWindow] {
            assert!(value(&lines, setting).is_none(), "{setting:?} hidden");
        }
        let mut aimed = p.clone();
        aimed.behaviour.aim = true;
        let lines = behaviour(&aimed);
        assert_eq!(value(&lines, S::AimSlack).as_deref(), Some("16 px"));
        assert_eq!(value(&lines, S::AimSpeed).as_deref(), Some("200 px/s"));
        assert_eq!(value(&lines, S::AimWindow).as_deref(), Some("150 ms"));
        assert_eq!(
            p.behaviour.lift_press(),
            std::time::Duration::from_millis(500)
        );
        assert_eq!(p.behaviour.timing(0), Some(Timing::new(120, 300)));

        let reloaded = parse_surfaces(&serde_json::to_string(&p).unwrap());
        assert_eq!(reloaded, p);
        let lines = behaviour(&reloaded);
        assert_eq!(value(&lines, S::LiftPress).as_deref(), Some("500 ms"));
        assert_eq!(value(&lines, S::DeckRevealStrip).as_deref(), Some("16 px"));
        assert_eq!(reloaded.behaviour.timing(0), Some(Timing::new(120, 300)));
        let back = parse_surfaces(&serde_json::to_string(&SurfacePrefs::default()).unwrap());
        assert_eq!(back, defaults);
        assert_eq!(
            value(&behaviour(&back), S::LiftPress).as_deref(),
            Some("350 ms")
        );
    }

    #[cfg(feature = "component-lab")]
    #[test]
    fn the_deck_page_exposes_the_deck_look_controls() {
        let (p, n, b, a) = empty();
        let base = facts(&p, &n, &b, &a);
        let lines = page_lines(PageId::Deck, &base);
        let segment = |label: &str| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Segment {
                    label: l, options, ..
                } if l == label => Some(options.clone()),
                _ => None,
            })
        };
        let slider = |label: &str| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Slider {
                    label: l,
                    value,
                    fraction,
                    down,
                    up,
                    compact,
                    ..
                } if l == label => Some((value.clone(), *fraction, *down, *up, *compact)),
                _ => None,
            })
        };
        let toggle = |label: &str| {
            lines.iter().find_map(|line| match line {
                SettingsLine::Toggle {
                    label: l,
                    on,
                    action,
                    ..
                } if l == label => Some((*on, *action)),
                _ => None,
            })
        };
        let forms = segment("Card form").expect("Card form segment");
        assert_eq!(
            forms.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(),
            ["Tile", "Card", "Tarot"]
        );
        assert_eq!(
            forms.iter().map(|o| o.active).collect::<Vec<_>>(),
            [false, true, false]
        );
        assert_eq!(
            forms[0].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(SurfaceSetting::DeckCardForm, 0))
        );
        assert_eq!(
            forms[1].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(SurfaceSetting::DeckCardForm, 1))
        );
        assert_eq!(
            forms[2].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(SurfaceSetting::DeckCardForm, 2))
        );
        let faces = segment("Card face").expect("Card face segment");
        assert_eq!(
            faces.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(),
            ["Ivory", "Dark"]
        );
        assert_eq!(
            faces[1].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(SurfaceSetting::DeckCardFace, 1))
        );
        let modules = segment("Module form").expect("Module form segment");
        assert_eq!(
            modules.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(),
            ["Tokens", "Cards", "Button + menu", "By room"]
        );
        assert_eq!(
            modules[1].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(
                SurfaceSetting::DeckModuleForm,
                1
            ))
        );
        assert_eq!(
            modules[2].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(
                SurfaceSetting::DeckModuleForm,
                2
            ))
        );
        assert_eq!(
            modules[3].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(
                SurfaceSetting::DeckModuleForm,
                3
            ))
        );
        let groups = segment("Between the groups").expect("groups segment");
        assert_eq!(
            groups.iter().map(|o| o.label.as_str()).collect::<Vec<_>>(),
            ["A space", "A groove"]
        );
        assert_eq!(
            groups[1].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(SurfaceSetting::DeckGroups, 1))
        );
        assert_eq!(
            toggle("Tokens stacked at rest"),
            Some((
                true,
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckTokStack, 1))
            ))
        );
        assert!(slider("Menu threshold").is_none());
        let composition = segment("Composition of the hand").expect("Composition segment");
        assert_eq!(
            composition
                .iter()
                .map(|o| o.label.as_str())
                .collect::<Vec<_>>(),
            ["Row", "Fan"]
        );
        assert_eq!(
            composition[1].action,
            SettingsAction::Live(LiveControl::SurfaceChoice(
                SurfaceSetting::DeckComposition,
                1
            ))
        );
        let size = slider("Card size").expect("Card size slider");
        assert_eq!(size.0, "48 px");
        assert!((size.1 - 1.0 / 3.0).abs() < 1e-5);
        assert_eq!(
            size.2,
            SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCardSize, -1))
        );
        assert_eq!(
            size.3,
            SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCardSize, 1))
        );
        let height = slider("Name height").expect("Name height slider");
        assert_eq!(height.0, "26 px");
        assert!(height.4, "a plain slider stays on one line");
        let tokens = slider("Token size").expect("Token size slider");
        assert_eq!(tokens.0, "0.66×");
        assert!((tokens.1 - 26.0 / 60.0).abs() < 1e-5);
        assert_eq!(
            toggle("Name on hover"),
            Some((
                true,
                SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCardTab, 1))
            ))
        );
        assert!(
            slider("Fan arc").is_none(),
            "the fan rows stay hidden in a row"
        );

        // A tile has no face; no name tab hides its height; cards hide the token
        // size; the fan brings its three sliders and hides the rest.
        let mut live = LIVE.clone();
        live.surfaces.deck_look.card_form = crate::surface_prefs::CardForm::Tile;
        live.surfaces.deck_look.card_tab = false;
        live.surfaces.deck_look.module_form = crate::surface_prefs::ModuleForm::Cards;
        live.surfaces.deck_look.composition = crate::surface_prefs::DeckComposition::Fan;
        live.surfaces.deck_look.fan_arc_bp = 80;
        live.surfaces.deck_look.fan_rotation_deg = 14;
        live.surfaces.deck_look.fan_lift_px = 20;
        let custom = SettingsFacts {
            preferences: base.preferences,
            network: base.network,
            bluetooth: base.bluetooth,
            power: base.power,
            audio: base.audio,
            profile_writes: base.profile_writes,
            profile_status: base.profile_status,
            profile_ready: base.profile_ready,
            live: &live,
            deck_modules: base.deck_modules,
        };
        let lines = page_lines(PageId::Deck, &custom);
        let has = |label: &str| lines.iter().any(|line| line.label() == label);
        assert!(!has("Card face"));
        assert!(!has("Name height"));
        assert!(!has("Token size"));
        assert!(!has("Tokens stacked at rest"));
        let values: Vec<(&str, String)> = lines
            .iter()
            .filter_map(|line| match line {
                SettingsLine::Slider { label, value, .. } => Some((label.as_str(), value.clone())),
                _ => None,
            })
            .collect();
        assert!(values.contains(&("Fan arc", "0.80".to_owned())));
        assert!(values.contains(&("Maximum rotation", "14°".to_owned())));
        assert!(values.contains(&("Centre lift", "20 px".to_owned())));

        // By room shows its threshold; strokes without stacking stay off.
        drop(custom);
        live.surfaces.deck_look.module_form = crate::surface_prefs::ModuleForm::Context;
        live.surfaces.deck_look.tok_stack = false;
        live.surfaces.deck_look.deck_groups = crate::surface_prefs::DeckGroups::Groove;
        let custom = SettingsFacts {
            preferences: base.preferences,
            network: base.network,
            bluetooth: base.bluetooth,
            power: base.power,
            audio: base.audio,
            profile_writes: base.profile_writes,
            profile_status: base.profile_status,
            profile_ready: base.profile_ready,
            live: &live,
            deck_modules: base.deck_modules,
        };
        let lines = page_lines(PageId::Deck, &custom);
        let threshold = lines
            .iter()
            .find_map(|line| match line {
                SettingsLine::Slider {
                    label,
                    value,
                    fraction,
                    down,
                    up,
                    ..
                } if label == "Menu threshold" => Some((value.clone(), *fraction, *down, *up)),
                _ => None,
            })
            .expect("Menu threshold slider");
        assert_eq!(threshold.0, "0.55");
        assert!((threshold.1 - 25.0 / 60.0).abs() < 1e-5);
        assert_eq!(
            threshold.2,
            SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCtxShare, -1))
        );
        assert_eq!(
            threshold.3,
            SettingsAction::Live(LiveControl::Surface(SurfaceSetting::DeckCtxShare, 1))
        );
        assert!(lines.iter().any(|line| matches!(
            line,
            SettingsLine::Toggle {
                label,
                on: false,
                action: SettingsAction::Live(LiveControl::Surface(
                    SurfaceSetting::DeckTokStack,
                    1
                )),
                ..
            } if label == "Tokens stacked at rest"
        )));
        let groove = lines.iter().find_map(|line| match line {
            SettingsLine::Segment { label, options, .. } if label == "Between the groups" => {
                options.iter().find(|o| o.active).map(|o| o.label.clone())
            }
            _ => None,
        });
        assert_eq!(groove.as_deref(), Some("A groove"));
    }

    #[test]
    fn the_controls_page_exposes_the_shortcut_table_and_its_ninety_three_controls() {
        let (p, n, b, a) = empty();
        let f = facts(&p, &n, &b, &a);
        assert_eq!(PAGES.len(), 23);
        assert!(PAGES.contains(&(PageId::Controls, Category::Shell)));
        assert_eq!(PageId::Controls.slug(), "controls");
        assert_eq!(PageId::Controls.title(), "Controls");
        let lines = page_lines(PageId::Controls, &f);
        let count = |name: &str| lines.iter().filter(|l| l.name() == name).count();
        assert_eq!(count("shortcut"), 79);
        assert_eq!(count("toggle"), 2);
        assert_eq!(count("choice"), 3);
        assert_eq!(count("text_field"), 9);
        assert_eq!(
            lines
                .iter()
                .filter(|l| matches!(
                    l,
                    SettingsLine::TextField {
                        action: Some(SettingsAction::Live(LiveControl::ShortcutText(_))),
                        ..
                    }
                ))
                .count(),
            9,
            "every TextField activates a keyboard prompt"
        );
        let total: usize = count("shortcut")
            + count("toggle")
            + count("choice")
            + count("stepper")
            + count("segment")
            + count("slider")
            + count("text_field");
        assert_eq!(total, 93);
        let mut surfaces = crate::surface_prefs::SurfacePrefs::default();
        assert!(surfaces.unbind_shortcut(0));
        assert!(surfaces.toggle_shortcut_joker("macro.morning"));
        let live = LiveFacts {
            surfaces,
            ..LIVE.clone()
        };
        let base = facts(&p, &n, &b, &a);
        let f = SettingsFacts {
            live: &live,
            ..base
        };
        let lines = page_lines(PageId::Controls, &f);
        assert_eq!(lines.iter().filter(|l| l.name() == "shortcut").count(), 78);
        assert!(lines.iter().any(|l| matches!(l, SettingsLine::Toggle { label, on: true, .. } if label == "Joker in the Deck")));
        // While a field is being typed the page shows the typed text with a
        // cursor, and the prompt slot matches its TextField action.
        let live = LiveFacts {
            shortcut_text_prompt: Some((ShortcutTextField::MacroName(0), "Rituel".to_owned())),
            ..LIVE.clone()
        };
        let f = SettingsFacts {
            live: &live,
            ..facts(&p, &n, &b, &a)
        };
        let lines = page_lines(PageId::Controls, &f);
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::TextField { value, action: Some(SettingsAction::Live(LiveControl::ShortcutText(ShortcutTextField::MacroName(0)))), .. }
                if value == "Rituel▏"
        )));
        // With the host's hyprland.conf + the dedicated gnosix.conf seeded,
        // the page reads the signed block and the drift (owned 79, conflict 1,
        // external 2) and lists the receipt.
        let hypr = "# ~/.config/hypr/hyprland.conf\nbind = SUPER, Return, exec, foot\nbind = SUPER, P, exec, wlogout\nbind = SUPER ALT, R, exec, hyprctl reload\nsource = ~/.config/hypr/gnosix.conf\n";
        let gnosix = crate::shortcuts::signed_block(&crate::shortcuts::default_registry(), &[]);
        let live = LiveFacts {
            shortcuts_hypr_conf: hypr.to_owned(),
            shortcuts_gnosix_conf: gnosix,
            ..LIVE.clone()
        };
        let f = SettingsFacts {
            live: &live,
            ..facts(&p, &n, &b, &a)
        };
        let lines = page_lines(PageId::Controls, &f);
        assert!(lines.iter().any(|l| matches!(
            l,
            SettingsLine::BlockStatus {
                intact: true,
                rev: 1,
                ..
            }
        )));
        let counts = lines
            .iter()
            .find_map(|l| match l {
                SettingsLine::Counts { counts } => Some(counts.clone()),
                _ => None,
            })
            .unwrap();
        assert!(counts.iter().any(|(label, n)| label == "owned" && *n == 79));
        assert!(
            counts
                .iter()
                .any(|(label, n)| label == "conflict" && *n == 1)
        );
        assert!(
            counts
                .iter()
                .any(|(label, n)| label == "external" && *n == 2)
        );
        assert_eq!(lines.iter().filter(|l| l.name() == "drift").count(), 3);
        assert!(lines.iter().any(|l| matches!(l, SettingsLine::Receipt { text, .. } if text.contains("rev. 1") && text.contains("79") && text.contains("1 conflict"))));
        // The extra display lines are not counted contols: still 93 controls.
        let total: usize = lines
            .iter()
            .filter(|l| {
                matches!(
                    l,
                    SettingsLine::Choice { .. }
                        | SettingsLine::Toggle { .. }
                        | SettingsLine::Stepper { .. }
                        | SettingsLine::Segment { .. }
                        | SettingsLine::Slider { .. }
                        | SettingsLine::Shortcut { .. }
                        | SettingsLine::TextField { .. }
                )
            })
            .count();
        assert_eq!(total, 93);
    }
}
