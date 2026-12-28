use alloc::format;
use alloc::string::ToString;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_binding::ability::{AbilityBinding, ButtonBinding};
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{ButtonRole, Hotkey};
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotBinding {
    slot_identity: SlotIdentity,
    hotkey: Option<Hotkey>,
    position: Option<Coordinate>,
    research_hotkey: Option<Hotkey>,
}

impl Layer for SlotBinding {
    type Layer = DomainLayer;
}

impl ValueObject for SlotBinding {}

impl From<(SlotIdentity, &AbilityBinding)> for SlotBinding {
    fn from((slot_identity, ability_binding): (SlotIdentity, &AbilityBinding)) -> Self {
        let button = ability_binding.select_button(ButtonRole::OnButton);
        let research_button = ability_binding.select_button(ButtonRole::ResearchButton);
        Self {
            slot_identity,
            hotkey: button.maybe_hotkey(),
            position: button.maybe_position(),
            research_hotkey: research_button.maybe_hotkey(),
        }
    }
}

impl From<&SlotBinding> for AbilityBinding {
    fn from(slot_binding: &SlotBinding) -> Self {
        let button = ButtonBinding::default()
            .set_hotkey(slot_binding.maybe_hotkey())
            .set_position(slot_binding.maybe_position());
        let research_button = ButtonBinding::default()
            .set_hotkey(slot_binding.maybe_research_hotkey());
        Self::default()
            .set_button(ButtonRole::OnButton, button)
            .set_button(ButtonRole::ResearchButton, research_button)
    }
}

impl SlotBinding {
    pub fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub fn maybe_hotkey(&self) -> Option<Hotkey> {
        self.hotkey
    }

    pub fn maybe_position(&self) -> Option<Coordinate> {
        self.position
    }

    pub fn maybe_research_hotkey(&self) -> Option<Hotkey> {
        self.research_hotkey
    }
}

impl fmt::Display for SlotBinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let slot_text = self.slot_identity.text();
        let hotkey_text = self
            .hotkey
            .as_ref()
            .map(Hotkey::to_string)
            .unwrap_or_default();
        let position_text = self
            .position
            .as_ref()
            .map(Coordinate::to_string)
            .unwrap_or_default();
        let research_text = self
            .research_hotkey
            .as_ref()
            .map(|hotkey| format!("  research={hotkey}"))
            .unwrap_or_default();
        write!(
            formatter,
            "  {slot_text:<12}  hotkey={hotkey_text:<4}  pos={position_text:<6}{research_text}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use keybind_core_identity::ObjectIdentity;

    #[test]
    fn a_slot_without_a_binding_shows_empty_columns() {
        let command_identity = ObjectIdentity::new("CmdStop");
        let slot_identity = SlotIdentity::Command { command_identity };
        let slot_binding = SlotBinding::from((slot_identity, &AbilityBinding::default()));

        let text = slot_binding.to_string();

        assert_eq!(text, "  CmdStop       hotkey=      pos=      ");
        assert_eq!(
            AbilityBinding::from(&slot_binding),
            AbilityBinding::default()
        );
    }
}
