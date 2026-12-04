//! DECK-MOD-01: the Deck's modules.
//!
//! Besides its appcards the Deck holds modules: cards of the same
//! environment (MODULE-CARD-01, C02) with a behaviour of their own instead of
//! an application behind them. Operator decisions (2026-11-12):
//!
//! - The AppStack control, the Settings control and the dictation microphone
//!   are modules, not special slots: the same card, the same wave, moved like
//!   an appcard.
//! - A module can be unpinned from the Deck and pinned back from
//!   Settings › Deck, except the AppStack and Settings, which can be moved
//!   but never removed: there is always a way in.
//!
//! Pure: the order of the pinned modules, and the edits that keep it valid.

/// A native module of the Deck. Its manifest id is its stored identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeckModuleId {
    /// The published dictation state (INDICATOR1, Handy).
    Dictation,
    /// Opens Settings.
    Settings,
    /// Opens the AppStack; its slot becomes the search field.
    AppStack,
}

impl DeckModuleId {
    pub const ALL: [Self; 3] = [Self::Dictation, Self::Settings, Self::AppStack];

    /// The module manifest's id (`gnosix.module.v1`).
    pub const fn manifest_id(self) -> &'static str {
        match self {
            Self::Dictation => "gnosix.dictation",
            Self::Settings => "gnosix.settings",
            Self::AppStack => "gnosix.appstack",
        }
    }

    pub fn from_manifest_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.manifest_id() == id)
    }

    /// The card's glyph (a Tabler icon), at rest.
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Dictation => "microphone",
            Self::Settings => "settings",
            Self::AppStack => "search",
        }
    }

    /// The name a label or a sheet shows (English source; translated by the
    /// caller).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dictation => "Dictation",
            Self::Settings => "Settings",
            Self::AppStack => "AppStack",
        }
    }

    /// Whether the module can leave the Deck. The AppStack and Settings
    /// cannot: they are moved, never removed.
    pub const fn removable(self) -> bool {
        matches!(self, Self::Dictation)
    }
}

/// The modules pinned to the Deck, in row order (after the appcards).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckModules {
    order: Vec<DeckModuleId>,
}

impl Default for DeckModules {
    /// The microphone, Settings, then the AppStack at the row's end.
    fn default() -> Self {
        Self {
            order: DeckModuleId::ALL.to_vec(),
        }
    }
}

/// Why an edit was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleEditRefusal {
    /// The module cannot leave the Deck.
    NotRemovable,
    /// The module is not pinned.
    NotPinned,
    /// The module is already pinned.
    AlreadyPinned,
}

impl DeckModules {
    /// From stored manifest ids. Unknown ids are dropped, a module listed
    /// twice counts once, and a module that cannot be removed is put back at
    /// the end when the list lacks it: a stored order never locks the user
    /// out of the AppStack or Settings.
    pub fn from_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Self {
        let mut order = Vec::new();
        for id in ids {
            if let Some(module) = DeckModuleId::from_manifest_id(id)
                && !order.contains(&module)
            {
                order.push(module);
            }
        }
        for module in DeckModuleId::ALL {
            if !module.removable() && !order.contains(&module) {
                order.push(module);
            }
        }
        Self { order }
    }

    pub fn ids(&self) -> Vec<&'static str> {
        self.order.iter().map(|m| m.manifest_id()).collect()
    }

    pub fn order(&self) -> &[DeckModuleId] {
        &self.order
    }

    pub fn is_pinned(&self, module: DeckModuleId) -> bool {
        self.order.contains(&module)
    }

    /// The modules that can be pinned back (Settings › Deck lists them).
    pub fn unpinned(&self) -> Vec<DeckModuleId> {
        DeckModuleId::ALL
            .into_iter()
            .filter(|m| !self.is_pinned(*m))
            .collect()
    }

    /// Move a pinned module to `index` among the modules (clamped).
    pub fn moved(&self, module: DeckModuleId, index: usize) -> Result<Self, ModuleEditRefusal> {
        let from = self
            .order
            .iter()
            .position(|m| *m == module)
            .ok_or(ModuleEditRefusal::NotPinned)?;
        let mut order = self.order.clone();
        let moved = order.remove(from);
        order.insert(index.min(order.len()), moved);
        Ok(Self { order })
    }

    pub fn unpin(&self, module: DeckModuleId) -> Result<Self, ModuleEditRefusal> {
        if !module.removable() {
            return Err(ModuleEditRefusal::NotRemovable);
        }
        if !self.is_pinned(module) {
            return Err(ModuleEditRefusal::NotPinned);
        }
        Ok(Self {
            order: self
                .order
                .iter()
                .copied()
                .filter(|m| *m != module)
                .collect(),
        })
    }

    /// Pin a module back, before the modules that cannot be removed (so a
    /// returning module does not end up after the AppStack by default).
    pub fn pin(&self, module: DeckModuleId) -> Result<Self, ModuleEditRefusal> {
        if self.is_pinned(module) {
            return Err(ModuleEditRefusal::AlreadyPinned);
        }
        let at = self
            .order
            .iter()
            .position(|m| !m.removable())
            .unwrap_or(self.order.len());
        let mut order = self.order.clone();
        order.insert(at, module);
        Ok(Self { order })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DeckModuleId::{AppStack, Dictation, Settings};

    #[test]
    fn the_default_row_ends_with_the_appstack() {
        assert_eq!(
            DeckModules::default().order(),
            &[Dictation, Settings, AppStack]
        );
    }

    #[test]
    fn ids_round_trip_and_every_module_has_its_own() {
        let modules = DeckModules::default();
        assert_eq!(DeckModules::from_ids(modules.ids()), modules);
        for module in DeckModuleId::ALL {
            assert_eq!(
                DeckModuleId::from_manifest_id(module.manifest_id()),
                Some(module)
            );
        }
    }

    #[test]
    fn a_stored_order_never_locks_the_user_out() {
        // Empty, unknown ids, duplicates: the AppStack and Settings are
        // always there; the microphone is only where the store says.
        let empty = DeckModules::from_ids([]);
        assert_eq!(empty.order(), &[Settings, AppStack]);
        let odd = DeckModules::from_ids([
            "gnosix.appstack",
            "someone.else",
            "gnosix.appstack",
            "gnosix.dictation",
        ]);
        assert_eq!(odd.order(), &[AppStack, Dictation, Settings]);
    }

    #[test]
    fn modules_move_among_themselves() {
        let modules = DeckModules::default();
        let moved = modules.moved(AppStack, 0).unwrap();
        assert_eq!(moved.order(), &[AppStack, Dictation, Settings]);
        let clamped = moved.moved(AppStack, 99).unwrap();
        assert_eq!(clamped.order(), &[Dictation, Settings, AppStack]);
    }

    #[test]
    fn only_a_removable_module_leaves_and_it_comes_back_before_the_fixed_ones() {
        let modules = DeckModules::default();
        assert_eq!(
            modules.unpin(AppStack),
            Err(ModuleEditRefusal::NotRemovable)
        );
        assert_eq!(
            modules.unpin(Settings),
            Err(ModuleEditRefusal::NotRemovable)
        );
        let without = modules.unpin(Dictation).unwrap();
        assert_eq!(without.order(), &[Settings, AppStack]);
        assert_eq!(without.unpinned(), vec![Dictation]);
        assert_eq!(without.unpin(Dictation), Err(ModuleEditRefusal::NotPinned));
        assert_eq!(
            without.moved(Dictation, 0),
            Err(ModuleEditRefusal::NotPinned)
        );
        let back = without.pin(Dictation).unwrap();
        assert_eq!(back.order(), &[Dictation, Settings, AppStack]);
        assert_eq!(back.pin(Dictation), Err(ModuleEditRefusal::AlreadyPinned));
    }
}
