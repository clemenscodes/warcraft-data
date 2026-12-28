mod error;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::HotkeyModifierError;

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
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyModifier {}

impl TryFrom<&str> for HotkeyModifier {
    type Error = HotkeyModifierError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let lowercase_text = text.trim().to_ascii_lowercase();
        match lowercase_text.as_str() {
            "alt" => Ok(Self::Alt),
            "ctrl" => Ok(Self::Control),
            "ctrl_or_alt" => Ok(Self::ControlOrAlt),
            "shift" => Ok(Self::Shift),
            _ => Err(HotkeyModifierError::from(text)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_modifier_is_made_of_its_text_in_a_file_in_any_case() {
        let texts = ["Alt", "ctrl", "Ctrl_or_Alt", " shift "];

        let modifiers = texts.map(HotkeyModifier::try_from);

        let expectation = [
            Ok(HotkeyModifier::Alt),
            Ok(HotkeyModifier::Control),
            Ok(HotkeyModifier::ControlOrAlt),
            Ok(HotkeyModifier::Shift),
        ];
        assert_eq!(modifiers, expectation);
    }

    #[test]
    fn a_text_that_names_no_modifier_is_an_error() {
        let texts = ["Meta", ""];

        let modifiers = texts.map(HotkeyModifier::try_from);

        assert_eq!(
            modifiers,
            texts.map(|text| Err(HotkeyModifierError::from(text)))
        );
    }
}
