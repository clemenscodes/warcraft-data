use crate::hotkey::AbilityIdentity;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SlotIdentity {
    Ability { ability_identity: AbilityIdentity },
    OffState { ability_identity: AbilityIdentity },
    Command { command_identity: ObjectIdentity },
}

impl Layer for SlotIdentity {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_slot::SlotIdentity> for SlotIdentity {
    fn from(slot_identity: keybind_core_slot::SlotIdentity) -> Self {
        match slot_identity {
            keybind_core_slot::SlotIdentity::Ability { ability_identity } => Self::Ability {
                ability_identity: AbilityIdentity::from(ability_identity),
            },
            keybind_core_slot::SlotIdentity::OffState { ability_identity } => Self::OffState {
                ability_identity: AbilityIdentity::from(ability_identity),
            },
            keybind_core_slot::SlotIdentity::Command { command_identity } => Self::Command {
                command_identity: ObjectIdentity::from(command_identity),
            },
        }
    }
}

impl From<SlotIdentity> for keybind_core_slot::SlotIdentity {
    fn from(slot_identity: SlotIdentity) -> Self {
        match slot_identity {
            SlotIdentity::Ability { ability_identity } => Self::Ability {
                ability_identity: keybind_core_hotkey::AbilityIdentity::from(ability_identity),
            },
            SlotIdentity::OffState { ability_identity } => Self::OffState {
                ability_identity: keybind_core_hotkey::AbilityIdentity::from(ability_identity),
            },
            SlotIdentity::Command { command_identity } => Self::Command {
                command_identity: keybind_core_identity::ObjectIdentity::from(command_identity),
            },
        }
    }
}

impl SlotIdentity {
    pub fn object_identity(&self) -> ObjectIdentity {
        match self {
            Self::Ability { ability_identity } | Self::OffState { ability_identity } => {
                ability_identity.object_identity()
            }
            Self::Command { command_identity } => *command_identity,
        }
    }

    pub fn text(&self) -> &'static str {
        self.object_identity().text()
    }

    pub fn has_pinned_position(&self) -> bool {
        keybind_core_slot::SlotIdentity::from(*self).has_pinned_position()
    }
}

impl fmt::Display for SlotIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn ability_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::Ability { ability_identity }
        }

        pub(crate) fn off_state_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::OffState { ability_identity }
        }

        pub(crate) fn command_factory(text: &'static str) -> SlotIdentity {
            let command_identity = ObjectIdentity::new(text);
            SlotIdentity::Command { command_identity }
        }
    }

    #[test]
    fn a_slot_survives_the_core_and_has_the_text_of_its_object() {
        let slot_identities = [
            fixture::ability_factory("Adef"),
            fixture::off_state_factory("Adef"),
            fixture::command_factory("CmdStop"),
        ];

        let core_identities = slot_identities.map(keybind_core_slot::SlotIdentity::from);

        let texts = slot_identities.map(|slot_identity| slot_identity.to_string());
        let outcomes = slot_identities.map(|slot_identity| slot_identity.has_pinned_position());
        assert_eq!(core_identities.map(SlotIdentity::from), slot_identities);
        assert_eq!(texts, ["Adef", "Adef", "CmdStop"]);
        assert_eq!(outcomes, [false, false, true]);
    }
}
