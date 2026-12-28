use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct FieldKeyError {
    text: String,
}

impl Layer for FieldKeyError {
    type Layer = DomainLayer;
}

impl ValueObject for FieldKeyError {}

impl From<&str> for FieldKeyError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for FieldKeyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no field of a section", self.text)
    }
}

impl core::error::Error for FieldKeyError {}
