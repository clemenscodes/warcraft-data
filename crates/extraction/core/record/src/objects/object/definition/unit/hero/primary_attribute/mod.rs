mod error;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::PrimaryAttributeError;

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
}
