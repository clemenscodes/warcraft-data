use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HotkeyModifierError {
    text: String,
}

impl Layer for HotkeyModifierError {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyModifierError {}

impl From<&str> for HotkeyModifierError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for HotkeyModifierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no modifier of a hotkey", self.text)
    }
}

impl core::error::Error for HotkeyModifierError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_names_its_text() {
        let error = HotkeyModifierError::from("Meta");

        let text = error.to_string();

        assert_eq!(text, "`Meta` names no modifier of a hotkey");
    }
}
