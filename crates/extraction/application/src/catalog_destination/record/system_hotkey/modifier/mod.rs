use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::system_hotkey::modifier;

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

impl From<modifier::HotkeyModifier> for HotkeyModifier {
    fn from(hotkey_modifier: modifier::HotkeyModifier) -> Self {
        match hotkey_modifier {
            modifier::HotkeyModifier::Absence => Self::Absence,
            modifier::HotkeyModifier::Alt => Self::Alt,
            modifier::HotkeyModifier::Control => Self::Control,
            modifier::HotkeyModifier::ControlOrAlt => Self::ControlOrAlt,
            modifier::HotkeyModifier::Shift => Self::Shift,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hotkey_modifier_of_the_core_has_its_counterpart() {
        let hotkey_modifiers = [
            modifier::HotkeyModifier::Absence,
            modifier::HotkeyModifier::Alt,
            modifier::HotkeyModifier::Control,
            modifier::HotkeyModifier::ControlOrAlt,
            modifier::HotkeyModifier::Shift,
        ];

        let counterparts = hotkey_modifiers.map(HotkeyModifier::from);

        assert_eq!(
            counterparts,
            [
                HotkeyModifier::Absence,
                HotkeyModifier::Alt,
                HotkeyModifier::Control,
                HotkeyModifier::ControlOrAlt,
                HotkeyModifier::Shift,
            ]
        );
    }
}
