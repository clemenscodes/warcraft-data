use crate::catalog::Catalog;
use crate::custom_keys::CustomKeys;
use crate::hotkey::HotkeyToken;
use crate::identity::ObjectIdentity;
use crate::layout::GridLayout;
use crate::modification::hotkey::conflict::HotkeyConflict;
use crate::slot::{CardContext, SlotIdentity};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct CardHotkeys {
    content: keybind_core_modification::hotkey::CardHotkeys,
}

impl Layer for CardHotkeys {
    type Layer = ApplicationLayer;
}

impl From<(GridLayout, CardContext)> for CardHotkeys {
    fn from((grid_layout, card_context): (GridLayout, CardContext)) -> Self {
        let core_layout = keybind_core_layout::GridLayout::from(grid_layout);
        let core_context = keybind_core_slot::CardContext::from(card_context);
        Self {
            content: keybind_core_modification::hotkey::CardHotkeys::from((
                core_layout,
                core_context,
            )),
        }
    }
}

impl CardHotkeys {
    pub fn maybe_conflict(
        &self,
        catalog: &Catalog,
        custom_keys: &CustomKeys,
        slot_identities: &[SlotIdentity],
        object_identity: ObjectIdentity,
        hotkey_token: HotkeyToken,
    ) -> Option<HotkeyConflict> {
        let core_slots = slot_identities.iter().copied();
        let core_slots: Vec<_> = core_slots
            .map(keybind_core_slot::SlotIdentity::from)
            .collect();
        let core_identity = keybind_core_identity::ObjectIdentity::from(object_identity);
        let core_token = keybind_core_hotkey::HotkeyToken::from(hotkey_token);
        let hotkey_conflict = self.content.maybe_conflict(
            catalog.content(),
            custom_keys.content(),
            &core_slots,
            core_identity,
            core_token,
        );
        hotkey_conflict.as_ref().map(HotkeyConflict::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::slot::identity::tests::fixture::ability_factory;

    #[test]
    fn a_conflict_contains_the_name_of_the_slot_with_the_token() {
        let catalog = catalog_factory();
        let text = "[AHds]\nHotkey=D\nButtonpos=1,2\n[AHhb]\nHotkey=T\nButtonpos=0,2\n";
        let custom_keys = CustomKeys::from((&catalog, text));
        let card_hotkeys = CardHotkeys::from((GridLayout::default(), CardContext::CommandCard));
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);

        let conflicts = slot_identities.map(|slot_identity| {
            card_hotkeys.maybe_conflict(
                &catalog,
                &custom_keys,
                &slot_identities,
                slot_identity.object_identity(),
                "T".parse().unwrap(),
            )
        });

        let texts = conflicts
            .map(|conflict| conflict.map(|conflict| conflict.slot_name().to_string()));
        assert_eq!(texts, [Some(String::from("Holy Light")), None]);
    }
}
