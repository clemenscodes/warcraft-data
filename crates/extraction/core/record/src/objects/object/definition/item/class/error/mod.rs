use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ItemClassError {
    text: String,
}

impl Layer for ItemClassError {
    type Layer = DomainLayer;
}

impl ValueObject for ItemClassError {}

impl From<&str> for ItemClassError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for ItemClassError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no class of items", self.text)
    }
}

impl core::error::Error for ItemClassError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_error_names_its_text() {
        let error = ItemClassError::from("NotAClass");

        let text = error.to_string();

        assert_eq!(text, "`NotAClass` names no class of items");
    }
}
