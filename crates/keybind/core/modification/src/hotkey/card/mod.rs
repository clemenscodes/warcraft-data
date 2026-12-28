use crate::hotkey::HotkeyConflict;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::SlotName;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_identity::ObjectIdentity;
use keybind_core_layout::GridLayout;
use keybind_core_slot::{CardContext, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CardHotkeys {
    layout: GridLayout,
    card_context: CardContext,
}

impl Layer for CardHotkeys {
    type Layer = DomainLayer;
}

impl ValueObject for CardHotkeys {}

impl CardHotkeys {
    pub fn maybe_conflict(
        &self,
        catalog: &Catalog,
        custom_keys: &CustomKeys,
        slot_identities: &[SlotIdentity],
        object_identity: ObjectIdentity,
        token: HotkeyToken,
    ) -> Option<HotkeyConflict> {
        slot_identities
            .iter()
            .filter(|slot_identity| slot_identity.object_identity() != object_identity)
            .find(|slot_identity| {
                custom_keys.maybe_token(**slot_identity, self.card_context, &self.layout)
                    == Some(token)
            })
            .map(|slot_identity| {
                let slot_name = SlotName::from((catalog, custom_keys, *slot_identity));
                HotkeyConflict::from(slot_name)
            })
    }
}

impl From<(GridLayout, CardContext)> for CardHotkeys {
    fn from((layout, card_context): (GridLayout, CardContext)) -> Self {
        Self {
            layout,
            card_context,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::custom_keys_factory;
    use alloc::string::String;
    use alloc::string::ToString;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::tests::fixture::ability_factory;

    const TEXT: &str = "\
[AHds]
Hotkey=D
Unhotkey=F
Buttonpos=1,2
Unbuttonpos=1,2
Researchhotkey=G
Researchbuttonpos=1,0

[AHhb]
Hotkey=T
Buttonpos=0,2

[CmdStop]
Buttonpos=1,0
";

    #[test]
    fn a_conflict_contains_the_name_of_the_slot_with_the_token() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory(TEXT);
        let card_hotkeys = CardHotkeys::from((GridLayout::default(), CardContext::CommandCard));
        let slot_identities = ["AHds", "AHhb"].map(ability_factory);
        let object_identities = ["AHds", "AHhb"].map(ObjectIdentity::new);

        let conflicts = object_identities.map(|object_identity| {
            card_hotkeys.maybe_conflict(
                &catalog,
                &custom_keys,
                &slot_identities,
                object_identity,
                "T".parse().unwrap(),
            )
        });

        let texts = conflicts
            .map(|conflict| conflict.map(|conflict| conflict.slot_name().to_string()));
        assert_eq!(texts, [Some(String::from("Holy Light")), None]);
    }
}
