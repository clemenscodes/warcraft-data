mod error;

use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::AbilityModifierError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum AbilityModifier {
    Alt,
    Control,
    ControlOrAlt,
    Shift,
}

impl Layer for AbilityModifier {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityModifier {}

impl AbilityModifier {
    const MODIFIERS: [Self; 4] = [Self::Alt, Self::Control, Self::ControlOrAlt, Self::Shift];

    pub fn text(&self) -> &'static str {
        match self {
            Self::Alt => "Alt",
            Self::Control => "Ctrl",
            Self::ControlOrAlt => "Ctrl_or_Alt",
            Self::Shift => "Shift",
        }
    }
}

impl FromStr for AbilityModifier {
    type Err = AbilityModifierError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::MODIFIERS
            .into_iter()
            .find(|modifier| modifier.text().eq_ignore_ascii_case(text))
            .ok_or_else(|| AbilityModifierError::from(text))
    }
}

impl fmt::Display for AbilityModifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_modifier_is_made_of_the_text_it_reads_as_in_any_case() {
        let texts = ["Alt", "Ctrl", "Ctrl_or_Alt", "Shift"];

        let modifiers = texts.map(|text| text.to_ascii_uppercase().parse());

        assert_eq!(modifiers, AbilityModifier::MODIFIERS.map(Ok));
        assert_eq!(
            AbilityModifier::MODIFIERS.map(|modifier| modifier.to_string()),
            texts
        );
    }

    #[test]
    fn a_text_that_names_no_modifier_is_an_error() {
        let texts = ["Meta", "", " Alt"];

        let modifiers = texts.map(AbilityModifier::from_str);

        assert_eq!(
            modifiers,
            texts.map(|text| Err(AbilityModifierError::from(text)))
        );
    }
}
