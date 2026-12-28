use crate::game::record::GameRecord;
use crate::identity::ObjectIdentity;
use crate::system_hotkey::SystemHotkey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::AbilityDefinition;
use keybind_core_catalog::CatalogBlueprint;
use keybind_core_object::Object;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Catalog {
    content: keybind_core_catalog::Catalog,
    system_hotkeys: Arc<[SystemHotkey]>,
}

impl Layer for Catalog {
    type Layer = ApplicationLayer;
}

impl From<GameRecord> for Catalog {
    fn from(game_record: GameRecord) -> Self {
        let blueprint = CatalogBlueprint::from(game_record);
        Self::from(keybind_core_catalog::Catalog::from(blueprint))
    }
}

impl From<keybind_core_catalog::Catalog> for Catalog {
    fn from(content: keybind_core_catalog::Catalog) -> Self {
        let system_hotkeys = content.system_hotkeys().iter().cloned();
        let system_hotkeys = system_hotkeys.map(SystemHotkey::from).collect();
        Self {
            content,
            system_hotkeys,
        }
    }
}

impl Catalog {
    pub fn system_hotkeys(&self) -> &[SystemHotkey] {
        &self.system_hotkeys
    }

    pub(crate) fn content(&self) -> &keybind_core_catalog::Catalog {
        &self.content
    }

    pub(crate) fn maybe_object(&self, object_identity: ObjectIdentity) -> Option<&Object> {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.maybe_object(core_identity)
    }

    pub(crate) fn maybe_ability(
        &self,
        object_identity: ObjectIdentity,
    ) -> Option<&AbilityDefinition> {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.maybe_ability(core_identity)
    }

    pub(crate) fn maybe_morph_unit(
        &self,
        object_identity: ObjectIdentity,
    ) -> Option<ObjectIdentity> {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content
            .maybe_morph_unit(core_identity)
            .map(ObjectIdentity::from)
    }

    pub(crate) fn maybe_off_icon(&self, object_identity: ObjectIdentity) -> Option<&str> {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.maybe_off_icon(core_identity)
    }

    pub(crate) fn has_passive_icon(&self, object_identity: ObjectIdentity) -> bool {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.has_passive_icon(core_identity)
    }

    pub(crate) fn has_alternate_state(&self, object_identity: ObjectIdentity) -> bool {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.has_alternate_state(core_identity)
    }

    pub(crate) fn has_alternate_start(&self, object_identity: ObjectIdentity) -> bool {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.has_alternate_start(core_identity)
    }

    pub(crate) fn has_alternate_unit(&self, object_identity: ObjectIdentity) -> bool {
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        self.content.has_alternate_unit(core_identity)
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::game::record::tests::fixture::game_record_factory;

    pub mod fixture {
        use crate::catalog::Catalog;

        pub fn catalog_factory() -> Catalog {
            Catalog::from(keybind_core_catalog::tests::fixture::catalog_factory())
        }
    }

    #[test]
    fn a_catalog_has_the_system_hotkeys_of_its_game() {
        let game_record = game_record_factory();

        let catalog = Catalog::from(game_record);

        let system_hotkeys = catalog.system_hotkeys().iter();
        let comments: Vec<&str> = system_hotkeys
            .map(|system_hotkey| system_hotkey.comment())
            .collect();
        assert_eq!(comments, ["Item 1"]);
        assert!(!catalog.content().objects().is_empty());
    }
}
