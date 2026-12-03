//! The keyboard layouts a Settings surface can offer, read from `xkb` rules.
//!
//! Pure: the caller reads the rules list (normally [`XKB_RULES_LIST`]) and
//! passes its text. Nothing here checks that a choice compiles; that is the
//! profile authority's check when the choice is written. A list that cannot
//! be read is reported as such by the caller; this module never invents a
//! fallback list.

use in_gnu_os_desktop_profiles::{KeyboardPreference, KeyboardPreferenceError};

/// The `xkb` rules list a Wayland session's layouts come from.
pub const XKB_RULES_LIST: &str = "/usr/share/X11/xkb/rules/evdev.lst";

/// One layout, or one variant of a layout, as `xkb` describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardLayoutChoice {
    pub layout: String,
    /// `None` is the layout's own default variant.
    pub variant: Option<String>,
    /// `xkb`'s English description, e.g. `French (Canada, legacy)`.
    pub description: String,
}

impl KeyboardLayoutChoice {
    /// The durable preference this choice stands for, keeping the XKB
    /// options the profile already holds.
    pub fn preference(
        &self,
        options: &[String],
    ) -> Result<KeyboardPreference, KeyboardPreferenceError> {
        KeyboardPreference::parse(
            self.layout.as_str(),
            self.variant.as_deref(),
            options.iter().cloned(),
        )
    }

    /// Whether this choice is exactly the layout and variant of `preference`.
    pub fn is(&self, preference: &KeyboardPreference) -> bool {
        self.layout == preference.layout.as_str()
            && self.variant.as_deref() == preference.variant.as_ref().map(|v| v.as_str())
    }
}

/// Parse an `xkb` rules list (`evdev.lst`): every layout of its `! layout`
/// section, each followed by its variants from `! variant`. An entry whose
/// name a [`KeyboardPreference`] could not hold is left out, never repaired.
pub fn parse_xkb_rules_list(text: &str) -> Vec<KeyboardLayoutChoice> {
    let mut section = "";
    let mut layouts: Vec<KeyboardLayoutChoice> = Vec::new();
    let mut variants: Vec<KeyboardLayoutChoice> = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("! ") {
            section = name.trim();
            continue;
        }
        let Some((name, description)) = split_entry(line) else {
            continue;
        };
        match section {
            "layout" => layouts.push(KeyboardLayoutChoice {
                layout: name.into(),
                variant: None,
                description: description.into(),
            }),
            "variant" => {
                let Some((layout, description)) = description.split_once(':') else {
                    continue;
                };
                variants.push(KeyboardLayoutChoice {
                    layout: layout.trim().into(),
                    variant: Some(name.into()),
                    description: description.trim().into(),
                });
            }
            _ => {}
        }
    }
    let mut choices = Vec::with_capacity(layouts.len() + variants.len());
    for layout in layouts {
        let own: Vec<_> = variants
            .iter()
            .filter(|variant| variant.layout == layout.layout)
            .cloned()
            .collect();
        choices.push(layout);
        choices.extend(own);
    }
    choices.retain(|choice| choice.preference(&[]).is_ok());
    choices
}

/// `  name   description` → (`name`, `description`).
fn split_entry(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let split = line.find(char::is_whitespace)?;
    let (name, description) = line.split_at(split);
    let description = description.trim();
    (!name.is_empty() && !description.is_empty()).then_some((name, description))
}

/// The choices matching every whitespace-separated term of `query`, case
/// ignored, in the layout code, the variant code or the description. An
/// empty query matches everything.
pub fn filter_keyboard_choices<'a>(
    choices: &'a [KeyboardLayoutChoice],
    query: &str,
) -> Vec<&'a KeyboardLayoutChoice> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    choices
        .iter()
        .filter(|choice| {
            let haystack = format!(
                "{} {} {}",
                choice.layout,
                choice.variant.as_deref().unwrap_or(""),
                choice.description
            )
            .to_lowercase();
            terms.iter().all(|term| haystack.contains(term.as_str()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = "\
! model
  pc105           Generic 105-key PC

! layout
  us              English (US)
  ca              French (Canada)
  fr              French
  Bad             Not a valid xkb name

! variant
  chr             us: Cherokee
  fr-legacy       ca: French (Canada, legacy)
  eng             ca: English (Canada)
  oss             fr: French (alt.)
  orphan          zz: Belongs to no listed layout

! option
  grp             Switching to another layout
";

    fn names(choices: &[&KeyboardLayoutChoice]) -> Vec<String> {
        choices
            .iter()
            .map(|c| match &c.variant {
                Some(v) => format!("{}({v})", c.layout),
                None => c.layout.clone(),
            })
            .collect()
    }

    #[test]
    fn layouts_come_in_order_each_followed_by_its_variants() {
        let choices = parse_xkb_rules_list(RULES);
        let all: Vec<_> = choices.iter().collect();
        assert_eq!(
            names(&all),
            [
                "us",
                "us(chr)",
                "ca",
                "ca(fr-legacy)",
                "ca(eng)",
                "fr",
                "fr(oss)"
            ]
        );
        assert_eq!(choices[3].description, "French (Canada, legacy)");
    }

    #[test]
    fn models_options_invalid_names_and_orphans_are_never_offered() {
        let choices = parse_xkb_rules_list(RULES);
        assert!(
            choices
                .iter()
                .all(|c| c.layout != "pc105" && c.layout != "grp")
        );
        assert!(
            choices
                .iter()
                .all(|c| c.layout != "Bad" && c.layout != "zz")
        );
        assert!(parse_xkb_rules_list("").is_empty());
        assert!(parse_xkb_rules_list("not a rules list").is_empty());
    }

    #[test]
    fn search_matches_every_term_in_codes_or_description() {
        let choices = parse_xkb_rules_list(RULES);
        assert_eq!(
            names(&filter_keyboard_choices(&choices, "canada")),
            ["ca", "ca(fr-legacy)", "ca(eng)"]
        );
        assert_eq!(
            names(&filter_keyboard_choices(&choices, "FRENCH legacy")),
            ["ca(fr-legacy)"]
        );
        assert_eq!(
            names(&filter_keyboard_choices(&choices, "chr")),
            ["us(chr)"]
        );
        assert_eq!(filter_keyboard_choices(&choices, "  ").len(), choices.len());
        assert!(filter_keyboard_choices(&choices, "klingon").is_empty());
    }

    #[test]
    fn a_choice_keeps_the_profile_options_and_matches_only_its_exact_variant() {
        let choices = parse_xkb_rules_list(RULES);
        let legacy = &choices[3];
        let options = vec!["caps:escape".to_string()];
        let preference = legacy.preference(&options).unwrap();
        assert_eq!(preference.layout.as_str(), "ca");
        assert_eq!(preference.variant.as_ref().unwrap().as_str(), "fr-legacy");
        assert_eq!(preference.options, options);
        assert!(legacy.is(&preference));
        // ca(fr) is the layout's default section; xkb compiles it, but it is
        // not the catalogue's plain `ca` entry, which carries no variant.
        let ca_fr = KeyboardPreference::parse("ca", Some("fr"), Vec::<String>::new()).unwrap();
        assert!(!choices.iter().any(|c| c.is(&ca_fr)));
    }

    #[test]
    fn the_host_rules_list_parses_when_present() {
        // Not a gate on the host: it only checks the real file's shape where
        // one is installed.
        let Ok(text) = std::fs::read_to_string(XKB_RULES_LIST) else {
            return;
        };
        let choices = parse_xkb_rules_list(&text);
        assert!(
            choices
                .iter()
                .any(|c| c.layout == "us" && c.variant.is_none())
        );
        assert!(choices.iter().any(|c| c.variant.is_some()));
    }
}
