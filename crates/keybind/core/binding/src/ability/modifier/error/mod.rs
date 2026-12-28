use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityModifierError {
    text: String,
}

impl Layer for AbilityModifierError {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityModifierError {}

impl From<&str> for AbilityModifierError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for AbilityModifierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no modifier of an ability", self.text)
    }
}

impl core::error::Error for AbilityModifierError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_names_its_text() {
        let error = AbilityModifierError::from("Meta");

        let text = error.to_string();

        assert_eq!(text, "`Meta` names no modifier of an ability");
    }
}
