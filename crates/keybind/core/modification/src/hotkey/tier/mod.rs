use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_hotkey::{AbilityIdentity, Hotkey, HotkeyToken};
use keybind_core_key::letter::Letter;
use keybind_core_upgrade::UpgradeDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UpgradeTiers {
    count: usize,
}

impl Layer for UpgradeTiers {
    type Layer = DomainLayer;
}

impl ValueObject for UpgradeTiers {}

impl UpgradeTiers {
    pub fn count(&self) -> usize {
        self.count
    }

    pub fn compose_grid_hotkey(&self, letter: Letter) -> Hotkey {
        Hotkey::from((HotkeyToken::from(letter), self.count))
    }

    pub(crate) fn restore_tiers(&self, hotkey: Hotkey) -> Hotkey {
        match hotkey.maybe_first_token() {
            Some(token) if self.count > 1 && hotkey.count_levels() != self.count => {
                Hotkey::from((token, self.count))
            }
            Some(_) | None => hotkey,
        }
    }
}

impl From<(&Catalog, AbilityIdentity)> for UpgradeTiers {
    fn from((catalog, ability_identity): (&Catalog, AbilityIdentity)) -> Self {
        let count = catalog
            .maybe_object(ability_identity.object_identity())
            .and_then(|object| object.definition().maybe_upgrade())
            .map_or(0, UpgradeDefinition::maximum_level);
        Self { count }
    }
}
