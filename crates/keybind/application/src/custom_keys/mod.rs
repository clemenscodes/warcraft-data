pub mod binding;

use crate::catalog::Catalog;
use crate::coordinate::Coordinate;
use crate::custom_keys::binding::{AbilityBinding, AbilityEntry, CommandBinding};
use crate::hotkey::{AbilityIdentity, HotkeyToken};
use crate::identity::ObjectIdentity;
use crate::key::KeyCode;
use crate::layout::GridLayout;
use crate::slot::{CardContext, SlotIdentity};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CustomKeys {
    content: keybind_core_custom_keys::CustomKeys,
}

impl Layer for CustomKeys {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_custom_keys::CustomKeys> for CustomKeys {
    fn from(content: keybind_core_custom_keys::CustomKeys) -> Self {
        Self { content }
    }
}

impl From<CustomKeys> for keybind_core_custom_keys::CustomKeys {
    fn from(custom_keys: CustomKeys) -> Self {
        custom_keys.content
    }
}

impl From<(&Catalog, &str)> for CustomKeys {
    fn from((catalog, text): (&Catalog, &str)) -> Self {
        let content = keybind_core_custom_keys::CustomKeys::from((catalog.content(), text));
        Self { content }
    }
}

impl CustomKeys {
    pub fn maybe_ability_binding(
        &self,
        ability_identity: AbilityIdentity,
    ) -> Option<AbilityBinding<'_>> {
        let core_identity = keybind_core_hotkey::AbilityIdentity::from(ability_identity);
        let ability_binding = self.content.maybe_ability_binding(core_identity);
        ability_binding.map(AbilityBinding::from)
    }

    pub fn maybe_command_binding(
        &self,
        command_identity: ObjectIdentity,
    ) -> Option<CommandBinding<'_>> {
        let core_identity = keybind_core_identity::ObjectIdentity::from(command_identity);
        let command_binding = self.content.maybe_command_binding(core_identity);
        command_binding.map(CommandBinding::from)
    }

    pub fn ability_entries(&self) -> impl Iterator<Item = AbilityEntry<'_>> {
        self.content.ability_entries().map(AbilityEntry::from)
    }

    pub fn maybe_position(
        &self,
        slot_identity: SlotIdentity,
        card_context: CardContext,
    ) -> Option<Coordinate> {
        let core_slot = keybind_core_slot::SlotIdentity::from(slot_identity);
        let core_context = keybind_core_slot::CardContext::from(card_context);
        let position = self.content.maybe_position(core_slot, core_context);
        position.map(Coordinate::from)
    }

    pub fn maybe_token(
        &self,
        slot_identity: SlotIdentity,
        card_context: CardContext,
        grid_layout: &GridLayout,
    ) -> Option<HotkeyToken> {
        let core_slot = keybind_core_slot::SlotIdentity::from(slot_identity);
        let core_context = keybind_core_slot::CardContext::from(card_context);
        let core_layout = keybind_core_layout::GridLayout::from(*grid_layout);
        let token = self
            .content
            .maybe_token(core_slot, core_context, &core_layout);
        token.map(HotkeyToken::from)
    }

    pub fn maybe_slot(
        &self,
        slot_identities: &[SlotIdentity],
        card_context: CardContext,
        coordinate: Coordinate,
    ) -> Option<SlotIdentity> {
        let slot_identities = slot_identities.iter().copied();
        let core_slots = slot_identities.map(keybind_core_slot::SlotIdentity::from);
        let core_context = keybind_core_slot::CardContext::from(card_context);
        let core_coordinate = keybind_core_grid::Coordinate::from(coordinate);
        let slot_identity = self
            .content
            .maybe_slot(core_slots, core_context, core_coordinate);
        slot_identity.map(SlotIdentity::from)
    }

    pub fn set_system_hotkey(self, section: ObjectIdentity, key_code: KeyCode) -> Self {
        let core_section = keybind_core_identity::ObjectIdentity::from(section);
        let core_code = keybind_core_key::KeyCode::from(key_code);
        Self {
            content: self.content.set_system_hotkey(core_section, core_code),
        }
    }

    pub fn swap_system_hotkeys(self, source: ObjectIdentity, target: ObjectIdentity) -> Self {
        let core_source = keybind_core_identity::ObjectIdentity::from(source);
        let core_target = keybind_core_identity::ObjectIdentity::from(target);
        Self {
            content: self.content.swap_system_hotkeys(core_source, core_target),
        }
    }

    pub fn overlay_base(self, base: Self) -> Self {
        Self {
            content: self.content.overlay_base(base.content),
        }
    }

    pub(crate) fn content(&self) -> &keybind_core_custom_keys::CustomKeys {
        &self.content
    }
}

impl fmt::Display for CustomKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::hotkey::ButtonRole;
    use crate::slot::identity::tests::fixture::ability_factory;

    #[test]
    fn a_cell_has_the_slot_with_its_position() {
        let text = "[AHhb]\nButtonpos=1,1\n[AHds]\nButtonpos=2,1\n";
        let custom_keys = CustomKeys::from((&catalog_factory(), text));
        let slot_identities = ["AHhb", "AHds"].map(ability_factory);
        let coordinates = ["2,1", "3,1"].map(|text| text.parse().unwrap());

        let slots = coordinates.map(|coordinate| {
            custom_keys.maybe_slot(&slot_identities, CardContext::CommandCard, coordinate)
        });

        let ability_entries = custom_keys.ability_entries();
        let texts: Vec<_> = ability_entries
            .map(|ability_entry| ability_entry.ability_identity().text())
            .collect();
        assert_eq!(slots, [Some(slot_identities[1]), None]);
        assert_eq!(texts, ["AHds", "AHhb"]);
    }

    #[test]
    fn an_entry_of_an_ability_has_the_buttons_of_its_section() {
        let text = "[AHhb]\nHotkey=T\nButtonpos=1,1\n";
        let custom_keys = CustomKeys::from((&catalog_factory(), text));

        let ability_entry = custom_keys.ability_entries().next().unwrap();

        let ability_binding = ability_entry.ability_binding();
        let button = ability_binding.select_button(ButtonRole::OnButton);
        assert_eq!(button.maybe_hotkey().unwrap().to_string(), "T");
        assert_eq!(button.maybe_position(), "1,1".parse().ok());
    }

    #[test]
    fn a_base_fills_what_the_keys_leave_open() {
        let catalog = catalog_factory();
        let base = CustomKeys::from((&catalog, "[AHhb]\nHotkey=T\nButtonpos=1,1\n"));
        let custom_keys = CustomKeys::from((&catalog, "[AHhb]\nHotkey=Z\n"));

        let custom_keys = custom_keys.overlay_base(base);

        let expectation = "[AHhb]\nHotkey=Z\nButtonpos=1,1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }

    #[test]
    fn a_system_hotkey_changes_and_swaps_its_key() {
        let text = "[itm1]\nHotkey=9\n[itm2]\nHotkey=49\n";
        let custom_keys = CustomKeys::from((&catalog_factory(), text));
        let [source, target] = ["itm1", "itm2"].map(ObjectIdentity::new);
        let key_code = KeyCode::try_from(65).unwrap();

        let custom_keys = custom_keys
            .set_system_hotkey(source, key_code)
            .swap_system_hotkeys(source, target);

        let expectation = "[itm1]\nHotkey=49\nGameCommand=1\n\n[itm2]\nHotkey=65\nGameCommand=1\n\n";
        assert_eq!(custom_keys.to_string(), expectation);
    }
}
