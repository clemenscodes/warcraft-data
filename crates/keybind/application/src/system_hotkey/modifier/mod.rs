use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum HotkeyModifier {
    #[default]
    Absence,
    Alt,
    Control,
    ControlOrAlt,
    Shift,
}

impl Layer for HotkeyModifier {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_system_hotkey::HotkeyModifier> for HotkeyModifier {
    fn from(hotkey_modifier: keybind_core_system_hotkey::HotkeyModifier) -> Self {
        match hotkey_modifier {
            keybind_core_system_hotkey::HotkeyModifier::Absence => Self::Absence,
            keybind_core_system_hotkey::HotkeyModifier::Alt => Self::Alt,
            keybind_core_system_hotkey::HotkeyModifier::Control => Self::Control,
            keybind_core_system_hotkey::HotkeyModifier::ControlOrAlt => Self::ControlOrAlt,
            keybind_core_system_hotkey::HotkeyModifier::Shift => Self::Shift,
        }
    }
}

impl From<HotkeyModifier> for keybind_core_system_hotkey::HotkeyModifier {
    fn from(hotkey_modifier: HotkeyModifier) -> Self {
        match hotkey_modifier {
            HotkeyModifier::Absence => Self::Absence,
            HotkeyModifier::Alt => Self::Alt,
            HotkeyModifier::Control => Self::Control,
            HotkeyModifier::ControlOrAlt => Self::ControlOrAlt,
            HotkeyModifier::Shift => Self::Shift,
        }
    }
}

impl fmt::Display for HotkeyModifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let core_modifier = keybind_core_system_hotkey::HotkeyModifier::from(*self);
        write!(formatter, "{core_modifier}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_modifier_survives_the_core() {
        let hotkey_modifiers = [
            HotkeyModifier::Absence,
            HotkeyModifier::Alt,
            HotkeyModifier::Control,
            HotkeyModifier::ControlOrAlt,
            HotkeyModifier::Shift,
        ];

        let core_hotkey_modifiers = hotkey_modifiers
            .map(keybind_core_system_hotkey::HotkeyModifier::from);

        assert_eq!(
            core_hotkey_modifiers.map(HotkeyModifier::from),
            hotkey_modifiers
        );
    }
}
