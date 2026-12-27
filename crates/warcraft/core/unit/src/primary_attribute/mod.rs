mod error;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
pub use error::PrimaryAttributeError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PrimaryAttribute {
    #[default]
    Strength,
    Agility,
    Intelligence,
}

impl Layer for PrimaryAttribute {
    type Layer = DomainLayer;
}

impl ValueObject for PrimaryAttribute {}

impl TryFrom<&str> for PrimaryAttribute {
    type Error = PrimaryAttributeError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let uppercase_text = text.trim().to_ascii_uppercase();
        match uppercase_text.as_str() {
            "STR" => Ok(Self::Strength),
            "AGI" => Ok(Self::Agility),
            "INT" => Ok(Self::Intelligence),
            _ => Err(PrimaryAttributeError::from(text)),
        }
    }
}

impl fmt::Display for PrimaryAttribute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Strength => "Strength",
            Self::Agility => "Agility",
            Self::Intelligence => "Intelligence",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_of_the_game_makes_its_attribute_in_any_case() {
        let texts = ["str", " AGI ", "int"];

        let primary_attributes = texts.map(PrimaryAttribute::try_from);

        let expectation = [
            Ok(PrimaryAttribute::Strength),
            Ok(PrimaryAttribute::Agility),
            Ok(PrimaryAttribute::Intelligence),
        ];
        assert_eq!(primary_attributes, expectation);
    }

    #[test]
    fn a_text_that_names_no_attribute_is_an_error() {
        let text = "xyz";

        let primary_attribute = PrimaryAttribute::try_from(text);

        assert_eq!(primary_attribute, Err(PrimaryAttributeError::from("xyz")));
    }

    #[test]
    fn an_attribute_reads_as_its_full_name() {
        let primary_attributes = [
            PrimaryAttribute::Strength,
            PrimaryAttribute::Agility,
            PrimaryAttribute::Intelligence,
        ];

        let labels = primary_attributes.map(|primary_attribute| primary_attribute.to_string());

        assert_eq!(labels, ["Strength", "Agility", "Intelligence"]);
    }
}
