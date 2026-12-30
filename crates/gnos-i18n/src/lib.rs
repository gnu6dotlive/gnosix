//! I18N-01: the shell's texts in the operator's language.
//!
//! The English text is the key (`t("Do not disturb")`), so a text with no
//! translation shows in English rather than as a key. The catalogues
//! (`locales/<language>.json`, English text → translation) are built into
//! the binary; `tools/i18n.py` lists the texts the code uses and reports
//! those a catalogue lacks.
//!
//! Nothing is translated until a binary calls [`init`] or [`set_language`]:
//! tests and libraries see the English source.
//!
//! A text with values uses named slots: `tf("Wait {secs} s", &[("secs",
//! &n.to_string())])`; a translation keeps the slots it needs.

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// The languages Gnosix ships, as (code, name in that language).
pub const LANGUAGES: &[(&str, &str)] = &[("en", "English"), ("fr", "Français")];

/// The regions Gnosix ships, as (code, English name). A surface shows the
/// translated name; the catalogue carries it.
pub const REGIONS: &[(&str, &str)] = &[
    ("CA", "Canada"),
    ("FR", "France"),
    ("US", "United States"),
    ("GB", "United Kingdom"),
];

const CATALOGUES: &[(&str, &str)] = &[("fr", include_str!("../locales/fr.json"))];

type Catalogue = HashMap<String, String>;

fn catalogues() -> &'static HashMap<&'static str, Catalogue> {
    static ALL: OnceLock<HashMap<&'static str, Catalogue>> = OnceLock::new();
    ALL.get_or_init(|| {
        CATALOGUES
            .iter()
            .map(|(code, text)| {
                let catalogue: Catalogue = serde_json::from_str(text).unwrap_or_default();
                (*code, catalogue)
            })
            .collect()
    })
}

/// The active language's catalogue; `None` is English.
static ACTIVE: RwLock<Option<&'static str>> = RwLock::new(None);

/// What the operator chose: a language code and a region code, or `None`
/// for the system's.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LanguageChoice {
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

/// The active region's catalogue slot; `None` is the system's.
static ACTIVE_REGION: RwLock<Option<&'static str>> = RwLock::new(None);

/// The region a locale string names (`fr_CA.UTF-8` → `CA`).
pub fn region_of_locale(locale: &str) -> Option<&'static str> {
    let mut parts = locale.split(['_', '-']);
    let _language = parts.next()?;
    let territory = parts.next()?.split(['.', '@']).next()?.to_ascii_uppercase();
    REGIONS
        .iter()
        .map(|(code, _)| *code)
        .find(|code| *code == territory)
}

/// The system's region: `LC_TIME`, then `LC_ALL`, then `LANG`, then
/// `LC_MESSAGES`; Canada when none names a shipped region.
pub fn system_region() -> &'static str {
    ["LC_TIME", "LC_ALL", "LANG", "LC_MESSAGES"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .and_then(|v| region_of_locale(&v))
        .unwrap_or("CA")
}

fn set_region_choice(code: Option<&str>) {
    let active: Option<&'static str> = code.and_then(|wanted| {
        REGIONS
            .iter()
            .position(|(code, _)| *code == wanted)
            .map(|i| REGIONS[i].0)
    });
    if let Ok(mut slot) = ACTIVE_REGION.write() {
        *slot = active;
    }
}

/// The active region code: the chosen one, else the system's.
pub fn region() -> &'static str {
    ACTIVE_REGION
        .read()
        .ok()
        .and_then(|a| *a)
        .unwrap_or_else(system_region)
}

/// The English name of a region code, for a surface that translates it.
pub fn region_name(code: &str) -> &str {
    match REGIONS.iter().find(|(c, _)| *c == code) {
        Some(&(_, name)) => name,
        None => code,
    }
}

/// Whether the region reads the clock on 24 hours (Canada, France) or on 12
/// (United States, United Kingdom).
pub fn clock_is_24h_in(code: &str) -> bool {
    matches!(code, "CA" | "FR" | "GB")
}

pub fn clock_is_24h() -> bool {
    clock_is_24h_in(region())
}

/// The date line of a region: « weekday day month » (Canada, France, United
/// Kingdom) or « weekday, month day » (United States).
pub fn format_weekday_date_in(code: &str, weekday: &str, day: u32, month: &str) -> String {
    if code == "US" {
        format!("{weekday}, {month} {day}")
    } else {
        format!("{weekday} {day} {month}")
    }
}

pub fn format_weekday_date(weekday: &str, day: u32, month: &str) -> String {
    format_weekday_date_in(region(), weekday, day, month)
}

/// The shipped language for a locale string (`fr_CA.UTF-8` → `fr`).
pub fn language_of_locale(locale: &str) -> Option<&'static str> {
    let code = locale
        .split(['_', '.', '@', '-'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    LANGUAGES.iter().map(|(c, _)| *c).find(|c| *c == code)
}

/// The system's language: `LC_ALL`, then `LC_MESSAGES`, then `LANG`;
/// English when none names a shipped language.
pub fn system_language() -> &'static str {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .and_then(|v| language_of_locale(&v))
        .unwrap_or("en")
}

/// Make `code` the active language (an unshipped code is English).
pub fn set_language(code: &str) {
    let active: Option<&'static str> = LANGUAGES
        .iter()
        .position(|(c, _)| *c == code && *c != "en")
        .map(|i| LANGUAGES[i].0);
    if let Ok(mut slot) = ACTIVE.write() {
        *slot = active;
    }
}

/// The active language's code.
pub fn language() -> &'static str {
    ACTIVE.read().ok().and_then(|a| *a).unwrap_or("en")
}

/// `$XDG_CONFIG_HOME/gnosix/language.json`, else under `~/.config`.
pub fn choice_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))?;
    Some(base.join("gnosix").join("language.json"))
}

/// The stored choice (the system's when absent or unreadable).
pub fn load_choice() -> LanguageChoice {
    choice_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Store the choice atomically and make it active.
pub fn save_choice(choice: &LanguageChoice) -> std::io::Result<()> {
    if let Some(code) = &choice.language
        && !LANGUAGES.iter().any(|(c, _)| c == code)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "unknown language",
        ));
    }
    if let Some(region) = &choice.region
        && !REGIONS.iter().any(|(code, _)| code == region)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "unknown region",
        ));
    }
    let path = choice_path()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no config directory"))?;
    let dir = path.parent().expect("a file in a directory");
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".language.json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(choice)?)?;
    std::fs::rename(&tmp, &path)?;
    apply(choice);
    Ok(())
}

fn apply(choice: &LanguageChoice) {
    match choice.language.as_deref() {
        Some(code) => set_language(code),
        None => set_language(system_language()),
    }
    set_region_choice(choice.region.as_deref());
}

/// For a binary at start: the stored choice, else the system's language.
pub fn init() {
    apply(&load_choice());
}

/// `source` in the active language (`source` itself when untranslated).
pub fn t(source: &'static str) -> &'static str {
    let Some(code) = ACTIVE.read().ok().and_then(|a| *a) else {
        return source;
    };
    catalogues()
        .get(code)
        .and_then(|c| c.get(source))
        .map_or(source, String::as_str)
}

/// `source` translated, then each `{name}` slot filled.
pub fn tf(source: &'static str, values: &[(&str, &str)]) -> String {
    let mut text = t(source).to_owned();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

/// Every source text a catalogue holds, for the checks.
pub fn catalogue_keys(code: &str) -> Vec<String> {
    let mut keys: Vec<String> = catalogues()
        .get(code)
        .map(|c| c.keys().cloned().collect())
        .unwrap_or_default();
    keys.sort();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_name_their_shipped_region() {
        assert_eq!(region_of_locale("fr_CA.UTF-8"), Some("CA"));
        assert_eq!(region_of_locale("en_US.UTF-8"), Some("US"));
        assert_eq!(region_of_locale("en_GB"), Some("GB"));
        assert_eq!(region_of_locale("fr_FR.UTF-8"), Some("FR"));
        assert_eq!(region_of_locale("de_DE.UTF-8"), None);
        assert_eq!(region_of_locale("fr"), None);
    }

    #[test]
    fn a_region_sets_the_clock_cycle_and_the_date_line() {
        assert!(clock_is_24h_in("CA") && clock_is_24h_in("FR") && clock_is_24h_in("GB"));
        assert!(!clock_is_24h_in("US"));
        assert_eq!(
            format_weekday_date_in("US", "Monday", 7, "October"),
            "Monday, October 7"
        );
        for code in ["CA", "FR", "GB"] {
            assert_eq!(
                format_weekday_date_in(code, "Monday", 7, "October"),
                "Monday 7 October"
            );
        }
        // The active region is the system's when none was chosen; the pure
        // rule above is what the surfaces call through `region()`.
        assert!(REGIONS.iter().any(|(code, _)| *code == system_region()));
        assert!(
            REGIONS
                .iter()
                .any(|(code, name)| *code == "US" && *name == "United States")
        );
    }

    #[test]
    fn locales_name_their_shipped_language() {
        assert_eq!(language_of_locale("fr_CA.UTF-8"), Some("fr"));
        assert_eq!(language_of_locale("fr"), Some("fr"));
        assert_eq!(language_of_locale("en_US.UTF-8"), Some("en"));
        assert_eq!(language_of_locale("de_DE.UTF-8"), None);
        assert_eq!(language_of_locale(""), None);
    }

    #[test]
    fn texts_translate_once_a_language_is_set_and_fall_back_to_english() {
        // One test owns the global language, so it never races another.
        assert_eq!(t("Do not disturb"), "Do not disturb");
        set_language("fr");
        assert_eq!(language(), "fr");
        assert_eq!(t("Do not disturb"), "Ne pas déranger");
        assert_eq!(t("A text nobody translated"), "A text nobody translated");
        assert_eq!(
            tf("Password for {network}", &[("network", "Maison")]),
            "Mot de passe pour Maison"
        );
        set_language("xx");
        assert_eq!(language(), "en");
        assert_eq!(t("Do not disturb"), "Do not disturb");
    }

    #[test]
    fn every_translation_keeps_the_slots_of_its_source() {
        for (code, _) in CATALOGUES {
            for (source, text) in catalogues().get(code).unwrap() {
                let slots = |s: &str| {
                    let mut v: Vec<String> = s
                        .split('{')
                        .skip(1)
                        .filter_map(|p| p.split_once('}').map(|(n, _)| n.to_owned()))
                        .collect();
                    v.sort();
                    v
                };
                assert_eq!(slots(source), slots(text), "{code}: {source:?}");
            }
        }
    }
}
