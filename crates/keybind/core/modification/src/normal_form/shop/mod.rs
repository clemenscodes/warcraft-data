use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use domain_driven_design_application::domain::DomainService;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole};
use keybind_core_layout::GridLayout;
use keybind_core_unit::UnitDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct ShopPositions;

impl Layer for ShopPositions {
    type Layer = DomainLayer;
}

impl DomainService for ShopPositions {}

impl ShopPositions {
    pub(crate) fn complete_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        let objects = catalog.objects().iter();
        objects
            .filter_map(|object| object.definition().maybe_unit())
            .fold(custom_keys, complete_shop)
    }
}

fn complete_shop(custom_keys: CustomKeys, shop: &UnitDefinition) -> CustomKeys {
    let merchandise = shop.sold_items().iter().chain(shop.sold_units());
    let merchandise = Vec::from_iter(merchandise.copied().map(AbilityIdentity::from));
    let positions = merchandise
        .iter()
        .filter_map(|ability_identity| maybe_on_position(&custom_keys, *ability_identity));
    let mut occupied_positions = BTreeSet::from_iter(positions);
    merchandise
        .into_iter()
        .fold(custom_keys, |custom_keys, ability_identity| {
            if maybe_on_position(&custom_keys, ability_identity).is_some() {
                return custom_keys;
            }
            let mut coordinates = GridLayout::coordinates();
            let coordinate = coordinates
                .find(|coordinate| !occupied_positions.contains(coordinate));
            occupied_positions.extend(coordinate);
            coordinate
                .into_iter()
                .fold(custom_keys, |custom_keys, coordinate| {
                    custom_keys.change_ability(ability_identity, |ability_binding| {
                        ability_binding.change_button(ButtonRole::OnButton, |button| {
                            button.set_position(Some(coordinate))
                        })
                    })
                })
        })
}

fn maybe_on_position(
    custom_keys: &CustomKeys,
    ability_identity: AbilityIdentity,
) -> Option<Coordinate> {
    custom_keys
        .maybe_ability_binding(ability_identity)
        .and_then(|ability_binding| {
            let on_button = ability_binding.select_button(ButtonRole::OnButton);
            on_button.maybe_position()
        })
}
