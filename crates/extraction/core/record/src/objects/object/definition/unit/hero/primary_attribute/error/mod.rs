use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct PrimaryAttributeError {
    text: String,
}

impl Layer for PrimaryAttributeError {
    type Layer = DomainLayer;
}

impl ValueObject for PrimaryAttributeError {}

impl From<&str> for PrimaryAttributeError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for PrimaryAttributeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no attribute of a hero", self.text)
    }
}

impl core::error::Error for PrimaryAttributeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_names_its_text() {
        let error = PrimaryAttributeError::from("xyz");

        let text = error.to_string();

        assert_eq!(text, "`xyz` names no attribute of a hero");
    }
}
