use crate::catalog::Catalog;
use crate::custom_keys::CustomKeys;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SlotName {
    content: keybind_core_command_card::SlotName,
}

impl Layer for SlotName {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_command_card::SlotName> for SlotName {
    fn from(content: keybind_core_command_card::SlotName) -> Self {
        Self { content }
    }
}

impl From<(&Catalog, SlotIdentity)> for SlotName {
    fn from((catalog, slot_identity): (&Catalog, SlotIdentity)) -> Self {
        let core_slot = keybind_core_slot::SlotIdentity::from(slot_identity);
        Self {
            content: keybind_core_command_card::SlotName::from((catalog.content(), core_slot)),
        }
    }
}

impl From<(&Catalog, &CustomKeys, SlotIdentity)> for SlotName {
    fn from((catalog, custom_keys, slot_identity): (&Catalog, &CustomKeys, SlotIdentity)) -> Self {
        let core_slot = keybind_core_slot::SlotIdentity::from(slot_identity);
        Self {
            content: keybind_core_command_card::SlotName::from((
                catalog.content(),
                custom_keys.content(),
                core_slot,
            )),
        }
    }
}

impl SlotName {
    pub fn text(&self) -> &str {
        self.content.text()
    }
}

impl fmt::Display for SlotName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::slot::identity::tests::fixture::command_factory;

    #[test]
    fn the_tip_of_a_file_comes_before_the_name_of_the_game() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::from((&catalog, "[CmdStop]\nTip=Halt\n"));
        let slot_identity = command_factory("CmdStop");

        let slot_names = [
            SlotName::from((&catalog, slot_identity)),
            SlotName::from((&catalog, &custom_keys, slot_identity)),
        ];

        let texts = slot_names.each_ref().map(SlotName::text);
        assert_eq!(texts, ["Stop", "Halt"]);
        assert_eq!(slot_names[1].to_string(), "Halt");
    }
}
