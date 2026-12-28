mod context;
pub mod detail;
pub mod icon;
pub(crate) mod identity;

use crate::catalog::Catalog;
use crate::command_card::SlotName;
use crate::custom_keys::CustomKeys;
pub use context::CardContext;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use icon::IconPath;
pub use identity::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SlotDisplay {
    name: String,
    icon: Option<IconPath>,
}

impl Layer for SlotDisplay {
    type Layer = ApplicationLayer;
}

impl ReadModel for SlotDisplay {}

impl From<(&Catalog, &CustomKeys, SlotIdentity)> for SlotDisplay {
    fn from((catalog, custom_keys, slot_identity): (&Catalog, &CustomKeys, SlotIdentity)) -> Self {
        let slot_name = SlotName::from((catalog, custom_keys, slot_identity));
        let object_identity = slot_identity.object_identity();
        let object = catalog.maybe_object(object_identity);
        let object_icon = object.and_then(|object| object.icons().first());
        let catalog_icon = object_icon.cloned().map(compose_catalog_icon);
        let icon = match slot_identity {
            SlotIdentity::Ability { ability_identity } => {
                let ability_binding = custom_keys.maybe_ability_binding(ability_identity);
                let file_icon = ability_binding.and_then(|binding| binding.maybe_icon());
                catalog_icon.or(file_icon.map(compose_file_icon))
            }
            SlotIdentity::OffState { ability_identity } => {
                let ability_binding = custom_keys.maybe_ability_binding(ability_identity);
                let file_icon = ability_binding.and_then(|binding| binding.maybe_off_icon());
                let off_icon = catalog.maybe_off_icon(object_identity).map(String::from);
                let off_icon = off_icon.map(compose_catalog_icon);
                file_icon
                    .map(compose_file_icon)
                    .or(off_icon)
                    .or(catalog_icon)
            }
            SlotIdentity::Command { .. } => catalog_icon,
        };
        Self {
            name: slot_name.to_string(),
            icon,
        }
    }
}

impl SlotDisplay {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn maybe_icon(&self) -> Option<&IconPath> {
        self.icon.as_ref()
    }

    pub(crate) fn set_name(self, name: String) -> Self {
        Self { name, ..self }
    }

    pub(crate) fn select_tier(
        self,
        catalog: &Catalog,
        slot_identity: SlotIdentity,
        tier_index: usize,
    ) -> Self {
        let Some(object) = catalog.maybe_object(slot_identity.object_identity()) else {
            return self;
        };
        let tier_name = match slot_identity {
            SlotIdentity::Ability { .. } | SlotIdentity::Command { .. } => {
                object.names().get(tier_index)
            }
            SlotIdentity::OffState { .. } => None,
        };
        let tier_icon = object.icons().get(tier_index).filter(|_| tier_index > 0);
        let tier_icon = tier_icon.map(|icon| compose_catalog_icon(String::from(icon.trim())));
        Self {
            name: tier_name.cloned().unwrap_or(self.name),
            icon: tier_icon.or(self.icon),
        }
    }
}

fn compose_catalog_icon(path: String) -> IconPath {
    IconPath::CatalogIcon { path }
}

fn compose_file_icon(path: &str) -> IconPath {
    IconPath::FileIcon {
        path: String::from(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::hotkey::AbilityIdentity;
    use crate::identity::ObjectIdentity;
    use crate::slot::identity::tests::fixture::{
        ability_factory, command_factory, off_state_factory,
    };

    mod fixture {
        use super::*;

        pub(super) fn custom_keys_factory(ability: &'static str) -> CustomKeys {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(ability));
            let custom_keys = keybind_core_custom_keys::CustomKeys::default();
            CustomKeys::from(custom_keys.change_ability(
                ability_identity.into(),
                |ability_binding| {
                    ability_binding
                        .set_icon(Some(String::from("on.blp")))
                        .set_off_icon(Some(String::from("off.blp")))
                },
            ))
        }
    }

    #[test]
    fn a_slot_has_the_name_and_the_icon_of_its_object() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::default();
        let slot_identities = [
            ability_factory("Adef"),
            off_state_factory("Adef"),
            off_state_factory("AHhb"),
            command_factory("CmdStop"),
        ];

        let displays = slot_identities
            .map(|slot_identity| SlotDisplay::from((&catalog, &custom_keys, slot_identity)));

        let names = displays.each_ref().map(SlotDisplay::name);
        let command_icon = catalog
            .maybe_object(slot_identities[3].object_identity())
            .and_then(|object| object.icons().first().cloned());
        let ability_icon = catalog
            .maybe_object(slot_identities[2].object_identity())
            .and_then(|object| object.icons().first().cloned());
        let icons = [
            Some(String::from("commandbuttons/btndefend.blp")),
            Some(String::from("commandbuttons/btndefendstop.blp")),
            ability_icon,
            command_icon,
        ]
        .map(|icon| icon.map(compose_catalog_icon));
        assert_eq!(names, ["Defend", "Stop Defend", "Holy Light", "Stop"]);
        assert_eq!(
            displays.each_ref().map(SlotDisplay::maybe_icon),
            icons.each_ref().map(Option::as_ref)
        );
    }

    #[test]
    fn the_file_states_the_icon_of_an_unknown_ability_and_of_every_off_state() {
        let catalog = catalog_factory();
        let slot_identities = [
            ability_factory("zzzz"),
            ability_factory("Adef"),
            off_state_factory("Adef"),
        ];

        let icons = slot_identities.map(|slot_identity| {
            let custom_keys = fixture::custom_keys_factory(slot_identity.text());
            let display = SlotDisplay::from((&catalog, &custom_keys, slot_identity));
            display.maybe_icon().cloned()
        });

        let path = String::from("commandbuttons/btndefend.blp");
        assert_eq!(
            icons,
            [
                Some(compose_file_icon("on.blp")),
                Some(compose_catalog_icon(path)),
                Some(compose_file_icon("off.blp")),
            ]
        );
    }

    #[test]
    fn a_tier_replaces_the_name_and_the_icon_where_the_object_has_it() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::default();
        let slot_identity = ability_factory("Rhar");
        let display = SlotDisplay::from((&catalog, &custom_keys, slot_identity));

        let displays = [0, 1, 9].map(|tier_index| {
            display
                .clone()
                .select_tier(&catalog, slot_identity, tier_index)
        });

        let tier_icon = String::from("commandbuttons/btnhumanarmoruptwo.blp");
        let names = displays.each_ref().map(SlotDisplay::name);
        assert_eq!(names, ["Iron Plating", "Steel Plating", "Iron Plating"]);
        assert_eq!(
            displays[1].maybe_icon(),
            Some(&compose_catalog_icon(tier_icon))
        );
        assert_eq!(displays[0].maybe_icon(), display.maybe_icon());
        assert_eq!(displays[2].maybe_icon(), display.maybe_icon());
    }

    #[test]
    fn an_off_state_and_an_unknown_object_have_no_name_of_a_tier() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::default();
        let slot_identities = [off_state_factory("Adef"), ability_factory("zzzz")];

        let displays = slot_identities.map(|slot_identity| {
            let display = SlotDisplay::from((&catalog, &custom_keys, slot_identity));
            display.select_tier(&catalog, slot_identity, 0)
        });

        let names = displays.each_ref().map(SlotDisplay::name);
        assert_eq!(names, ["Stop Defend", "(unknown)"]);
    }
}
