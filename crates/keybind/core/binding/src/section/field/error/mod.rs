use crate::section::field::key::FieldKeyError;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SectionFieldError {
    Separator,
    FieldKey { error: FieldKeyError },
}

impl Layer for SectionFieldError {
    type Layer = DomainLayer;
}

impl ValueObject for SectionFieldError {}

impl From<FieldKeyError> for SectionFieldError {
    fn from(error: FieldKeyError) -> Self {
        Self::FieldKey { error }
    }
}

impl fmt::Display for SectionFieldError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Separator => {
                formatter.write_str("no equal sign separates the key of the field from its text")
            }
            Self::FieldKey { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for SectionFieldError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_names_the_absent_separator_or_the_key() {
        let field_key_error = FieldKeyError::from("UnknownField");
        let errors = [
            SectionFieldError::Separator,
            SectionFieldError::from(field_key_error),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "no equal sign separates the key of the field from its text",
            "`UnknownField` names no field of a section",
        ];
        assert_eq!(texts, expectation);
    }
}
