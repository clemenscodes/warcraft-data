mod label;

use alloc::string::String;
use alloc::string::ToString;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_binding::command::CommandBinding;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole};
use keybind_core_slot::SlotIdentity;
use keybind_core_text::tip::Tip;
use keybind_core_text::tip::title::TipTitle;
use label::CommandLabel;

use keybind_core_identity::ObjectIdentity;

const NAME_SUBSTITUTE: &str = "(unknown)";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SlotName {
    text: String,
}

impl Layer for SlotName {
    type Layer = DomainLayer;
}

impl ValueObject for SlotName {}

impl SlotName {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<(&Catalog, SlotIdentity)> for SlotName {
    fn from((catalog, slot_identity): (&Catalog, SlotIdentity)) -> Self {
        Self::from((catalog, &CustomKeys::default(), slot_identity))
    }
}

impl From<(&Catalog, &CustomKeys, SlotIdentity)> for SlotName {
    fn from((catalog, custom_keys, slot_identity): (&Catalog, &CustomKeys, SlotIdentity)) -> Self {
        let object_identity = slot_identity.object_identity();
        let object_name = maybe_object_name(catalog, object_identity);
        let text = match slot_identity {
            SlotIdentity::Ability { ability_identity } => object_name
                .or_else(|| maybe_ability_title(custom_keys, ability_identity))
                .unwrap_or_else(|| String::from(NAME_SUBSTITUTE)),
            SlotIdentity::OffState { ability_identity } => {
                let object = catalog.maybe_object(object_identity);
                object
                    .and_then(|object| object.text().maybe_off_tip())
                    .map(String::from)
                    .or(object_name)
                    .or_else(|| maybe_ability_title(custom_keys, ability_identity))
                    .unwrap_or_else(|| String::from(NAME_SUBSTITUTE))
            }
            SlotIdentity::Command { command_identity } => custom_keys
                .maybe_command_binding(command_identity)
                .and_then(CommandBinding::maybe_tip)
                .map(shorten_tip)
                .or(object_name)
                .unwrap_or_else(|| CommandLabel::from(command_identity).to_string()),
        };
        Self { text }
    }
}

impl fmt::Display for SlotName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

fn maybe_object_name(catalog: &Catalog, object_identity: ObjectIdentity) -> Option<String> {
    catalog
        .maybe_object(object_identity)
        .and_then(|object| object.names().first().cloned())
}

fn maybe_ability_title(
    custom_keys: &CustomKeys,
    ability_identity: AbilityIdentity,
) -> Option<String> {
    custom_keys
        .maybe_ability_binding(ability_identity)
        .map(|ability_binding| ability_binding.select_button(ButtonRole::OnButton))
        .and_then(|on_button| on_button.maybe_tip())
        .map(shorten_tip)
}

fn shorten_tip(text: &str) -> String {
    TipTitle::from(&Tip::from(text)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory, off_state_factory};

    #[test]
    fn a_slot_has_the_name_of_its_object() {
        let catalog = catalog_factory();
        let slot_identities = [
            ability_factory("AHhb"),
            off_state_factory("Aenc"),
            command_factory("CmdStop"),
            command_factory("CmdUnknown"),
            ability_factory("zzzz"),
            off_state_factory("zzzz"),
        ];

        let slot_names = slot_identities
            .map(|slot_identity| SlotName::from((&catalog, slot_identity)));

        let texts = slot_names.each_ref().map(SlotName::text);
        assert_eq!(
            texts,
            [
                "Holy Light",
                "Unload All",
                "Stop",
                "Unknown",
                "(unknown)",
                "(unknown)"
            ]
        );
    }

    #[test]
    fn a_slot_has_the_title_of_the_tip_in_the_file() {
        let catalog = catalog_factory();
        let command_identity = ObjectIdentity::new("CmdStop");
        let ability_identity = AbilityIdentity::from(ObjectIdentity::new("zzzz"));
        let tip = Some(String::from("Stay (|cffffcc00S|r)"));
        let custom_keys = CustomKeys::default()
            .change_command(command_identity, |command_binding| {
                command_binding.set_tip(tip.clone())
            })
            .change_ability(ability_identity, |ability_binding| {
                ability_binding
                    .change_button(ButtonRole::OnButton, |button| button.set_tip(tip.clone()))
            });
        let slot_identities = [
            command_factory("CmdStop"),
            ability_factory("zzzz"),
            off_state_factory("zzzz"),
        ];

        let texts = slot_identities.map(|slot_identity| {
            SlotName::from((&catalog, &custom_keys, slot_identity)).to_string()
        });

        assert_eq!(texts, ["Stay (S)"; 3]);
    }
}
