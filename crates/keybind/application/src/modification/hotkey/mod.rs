mod card;
mod conflict;
mod policy;

use crate::catalog::Catalog;
use crate::custom_keys::CustomKeys;
use crate::hotkey::{HotkeyTarget, HotkeyToken};
pub use card::CardHotkeys;
pub use conflict::HotkeyConflict;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use policy::HotkeyPolicy;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct HotkeyAssignment {
    content: keybind_core_modification::hotkey::HotkeyAssignment,
}

impl Layer for HotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl From<(HotkeyTarget, Option<HotkeyToken>)> for HotkeyAssignment {
    fn from((hotkey_target, hotkey_token): (HotkeyTarget, Option<HotkeyToken>)) -> Self {
        let core_target = keybind_core_hotkey::HotkeyTarget::from(hotkey_target);
        let core_token = hotkey_token.map(keybind_core_hotkey::HotkeyToken::from);
        Self {
            content: keybind_core_modification::hotkey::HotkeyAssignment::from((
                core_target,
                core_token,
            )),
        }
    }
}

impl HotkeyAssignment {
    pub fn change_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        CustomKeys::from(self.content.change_keys(catalog.content(), core_keys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::hotkey::{AbilityIdentity, ButtonRole};
    use crate::identity::ObjectIdentity;

    #[test]
    fn an_assignment_with_a_token_sets_the_hotkey_and_one_without_removes_it() {
        let catalog = catalog_factory();
        let ability_identity = AbilityIdentity::from(ObjectIdentity::new("AHhb"));
        let hotkey_target = HotkeyTarget::from((ability_identity, ButtonRole::OnButton));
        let text = "[AHhb]\nHotkey=T\nButtonpos=0,2\n";

        let texts = ["Z".parse().ok(), None].map(|hotkey_token| {
            let custom_keys = CustomKeys::from((&catalog, text));
            let hotkey_assignment = HotkeyAssignment::from((hotkey_target, hotkey_token));
            hotkey_assignment
                .change_keys(&catalog, custom_keys)
                .to_string()
        });

        let expectation = [
            "[AHhb]\nHotkey=Z\nButtonpos=0,2\n\n",
            "[AHhb]\nButtonpos=0,2\n\n",
        ];
        assert_eq!(texts, expectation);
    }
}
