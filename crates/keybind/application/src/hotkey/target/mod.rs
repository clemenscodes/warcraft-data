use crate::hotkey::ability::AbilityIdentity;
use crate::hotkey::button_role::ButtonRole;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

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
    type Layer = ApplicationLayer;
}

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

impl From<HotkeyTarget> for keybind_core_hotkey::HotkeyTarget {
    fn from(hotkey_target: HotkeyTarget) -> Self {
        match hotkey_target {
            HotkeyTarget::AbilityButton {
                ability_identity,
                button_role,
            } => Self::AbilityButton {
                ability_identity: keybind_core_hotkey::AbilityIdentity::from(ability_identity),
                button_role: keybind_core_hotkey::ButtonRole::from(button_role),
            },
            HotkeyTarget::Command { command_identity } => Self::Command {
                command_identity: keybind_core_identity::ObjectIdentity::from(command_identity),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_the_button_of_an_ability_or_of_a_command() {
        let object_identity = ObjectIdentity::new("CmdStop");
        let ability_identity = AbilityIdentity::from(object_identity);
        let hotkey_targets = [
            HotkeyTarget::from((ability_identity, ButtonRole::OffButton)),
            HotkeyTarget::from(object_identity),
        ];

        let core_targets = hotkey_targets.map(keybind_core_hotkey::HotkeyTarget::from);

        let core_identity = keybind_core_identity::ObjectIdentity::new("CmdStop");
        let core_ability = keybind_core_hotkey::AbilityIdentity::from(core_identity);
        let core_role = keybind_core_hotkey::ButtonRole::OffButton;
        let expectation = [
            keybind_core_hotkey::HotkeyTarget::from((core_ability, core_role)),
            keybind_core_hotkey::HotkeyTarget::from(core_identity),
        ];
        assert_eq!(core_targets, expectation);
    }
}
