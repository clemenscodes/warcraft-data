use crate::ability_identity::AbilityIdentity;
use crate::button_role::ButtonRole;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum HotkeyTarget {
    AbilityButton {
        ability_identity: AbilityIdentity,
        button_role: ButtonRole,
    },
    Command {
        command_identity: ObjectIdentity,
    },
}

impl Layer for HotkeyTarget {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyTarget {}

impl From<(AbilityIdentity, ButtonRole)> for HotkeyTarget {
    fn from((ability_identity, button_role): (AbilityIdentity, ButtonRole)) -> Self {
        Self::AbilityButton {
            ability_identity,
            button_role,
        }
    }
}

impl From<ObjectIdentity> for HotkeyTarget {
    fn from(command_identity: ObjectIdentity) -> Self {
        Self::Command { command_identity }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_target_of_an_ability_names_one_of_its_buttons() {
        let ability_identity = AbilityIdentity::from(ObjectIdentity::new("AHhb"));

        let target = HotkeyTarget::from((ability_identity, ButtonRole::ResearchButton));

        let expectation = HotkeyTarget::AbilityButton {
            ability_identity,
            button_role: ButtonRole::ResearchButton,
        };
        assert_eq!(target, expectation);
    }

    #[test]
    fn the_target_of_a_command_names_the_command() {
        let command_identity = ObjectIdentity::new("CmdMove");

        let target = HotkeyTarget::from(command_identity);

        assert_eq!(target, HotkeyTarget::Command { command_identity });
    }
}
