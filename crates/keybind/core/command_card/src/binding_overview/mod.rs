mod group;
mod slot_binding;

use crate::catalog_grids::CatalogGrids;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use group::BindingGroup;
use keybind_core_binding::Binding;
use keybind_core_binding::ability::AbilityBinding;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_identity::ObjectIdentity;
pub use slot_binding::SlotBinding;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct BindingOverview {
    groups: Vec<BindingGroup>,
}

impl Layer for BindingOverview {
    type Layer = DomainLayer;
}

impl ReadModel for BindingOverview {}

impl From<(&Catalog, &CatalogGrids, &CustomKeys)> for BindingOverview {
    fn from((catalog, catalog_grids, custom_keys): (&Catalog, &CatalogGrids, &CustomKeys)) -> Self {
        let mut groups: Vec<BindingGroup> = catalog_grids
            .units()
            .iter()
            .filter_map(|unit_grids| {
                let object = catalog.maybe_object(unit_grids.unit_identity());
                let unit_name = object
                    .and_then(|object| object.names().first())
                    .filter(|name| !name.is_empty())?;
                let group = BindingGroup::from((unit_grids, unit_name.as_str(), custom_keys));
                (!group.slot_bindings().is_empty()).then_some(group)
            })
            .collect();
        groups.sort_by(|group, counterpart| {
            let names = group.unit_name().cmp(counterpart.unit_name());
            let texts = group
                .unit_identity()
                .text()
                .cmp(counterpart.unit_identity().text());
            names.then(texts)
        });
        Self { groups }
    }
}

impl From<&BindingOverview> for CustomKeys {
    fn from(binding_overview: &BindingOverview) -> Self {
        binding_overview
            .groups
            .iter()
            .flat_map(BindingGroup::slot_bindings)
            .map(|slot_binding| {
                let object_identity = slot_binding.slot_identity().object_identity();
                let ability_binding = AbilityBinding::from(slot_binding);
                (object_identity, Binding::from(ability_binding))
            })
            .collect()
    }
}

impl BindingOverview {
    pub fn groups(&self) -> &[BindingGroup] {
        &self.groups
    }

    pub fn select_unit(&self, unit_identity: ObjectIdentity) -> Self {
        let groups = self
            .groups
            .iter()
            .filter(|group| group.unit_identity() == unit_identity)
            .cloned()
            .collect();
        Self { groups }
    }
}

impl fmt::Display for BindingOverview {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.groups
            .iter()
            .try_for_each(|group| write!(formatter, "{group}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use keybind_core_binding::ability::ButtonBinding;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_hotkey::{AbilityIdentity, ButtonRole};

    mod fixture {
        use super::{
            AbilityBinding, AbilityIdentity, BindingOverview, ButtonBinding, ButtonRole,
            CatalogGrids, CustomKeys, ObjectIdentity, catalog_factory,
        };

        pub(super) fn custom_keys_factory(text: &'static str) -> CustomKeys {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            let button = ButtonBinding::default()
                .set_hotkey(Some("Q".parse().unwrap()))
                .set_position(Some("0,1".parse().unwrap()));
            let research_button = ButtonBinding::default().set_hotkey(Some("E".parse().unwrap()));
            let ability_binding = AbilityBinding::default()
                .set_button(ButtonRole::OnButton, button)
                .set_button(ButtonRole::ResearchButton, research_button);
            CustomKeys::default().change_ability(ability_identity, |_| ability_binding)
        }

        pub(super) fn binding_overview_factory(custom_keys: &CustomKeys) -> BindingOverview {
            let catalog = catalog_factory();
            let catalog_grids = CatalogGrids::from(&catalog);
            BindingOverview::from((&catalog, &catalog_grids, custom_keys))
        }
    }

    #[test]
    fn the_bindings_of_an_ability_on_a_card_are_the_same_after_an_overview() {
        let custom_keys = ["AHhb", "AHds"].map(fixture::custom_keys_factory);

        let binding_overviews = custom_keys
            .each_ref()
            .map(fixture::binding_overview_factory);

        assert_eq!(
            binding_overviews.each_ref().map(CustomKeys::from),
            custom_keys
        );
    }

    #[test]
    fn an_ability_without_a_card_is_not_in_an_overview() {
        let custom_keys = fixture::custom_keys_factory("Aall");

        let binding_overview = fixture::binding_overview_factory(&custom_keys);

        assert_eq!(binding_overview, BindingOverview::default());
        assert_eq!(CustomKeys::from(&binding_overview), CustomKeys::default());
    }

    #[test]
    fn a_unit_selects_its_group_in_every_case() {
        let custom_keys = fixture::custom_keys_factory("AHhb");
        let binding_overview = fixture::binding_overview_factory(&custom_keys);
        let identities = ["Hpal", "HPAL", "AHhb"].map(ObjectIdentity::new);

        let binding_overviews = identities.map(|identity| binding_overview.select_unit(identity));

        let group_counts = binding_overviews
            .each_ref()
            .map(|binding_overview| binding_overview.groups().len());
        assert_eq!(group_counts, [1, 1, 0]);
        assert_eq!(binding_overviews[0], binding_overviews[1]);
    }

    #[test]
    fn an_overview_shows_the_unit_above_its_bindings() {
        let custom_keys = fixture::custom_keys_factory("AHhb");
        let binding_overview = fixture::binding_overview_factory(&custom_keys);

        let text = binding_overview
            .select_unit(ObjectIdentity::new("Hpal"))
            .to_string();

        let expectation = "Paladin (Hpal):\n  AHhb          hotkey=Q     pos=0,1     research=E\n";
        assert_eq!(text, expectation);
    }

    #[test]
    fn the_groups_have_the_order_of_the_names_of_their_units() {
        let custom_keys = ["AHhb", "Amil", "Abur"]
            .map(fixture::custom_keys_factory)
            .into_iter()
            .fold(CustomKeys::default(), CustomKeys::overlay_base);

        let binding_overview = fixture::binding_overview_factory(&custom_keys);

        let unit_names: Vec<&str> = binding_overview
            .groups()
            .iter()
            .map(BindingGroup::unit_name)
            .collect();
        assert!(unit_names.len() > 1);
        assert!(unit_names.windows(2).all(|names| names[0] <= names[1]));
    }
}
