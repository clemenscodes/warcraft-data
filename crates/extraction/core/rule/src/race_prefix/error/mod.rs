use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RacePrefixError {
    text: String,
}

impl Layer for RacePrefixError {
    type Layer = DomainLayer;
}

impl ValueObject for RacePrefixError {}

impl From<&str> for RacePrefixError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for RacePrefixError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the first letter of `{}` names no race",
            self.text
        )
    }
}

impl core::error::Error for RacePrefixError {}
