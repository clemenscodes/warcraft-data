use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum RegenerationType {
    #[default]
    AnyTime,
    Night,
    Blight,
    Absence,
}

impl Layer for RegenerationType {
    type Layer = DomainLayer;
}

impl ValueObject for RegenerationType {}

impl From<&str> for RegenerationType {
    fn from(text: &str) -> Self {
        let lowercase_text = text.trim().to_ascii_lowercase();
        match lowercase_text.as_str() {
            "night" => Self::Night,
            "blight" => Self::Blight,
            "none" | "" | "-" | "_" => Self::Absence,
            _ => Self::AnyTime,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_of_the_game_makes_its_regeneration_type() {
        let texts = ["always", "Night", " blight ", "none"];

        let regeneration_types = texts.map(RegenerationType::from);

        let expectation = [
            RegenerationType::AnyTime,
            RegenerationType::Night,
            RegenerationType::Blight,
            RegenerationType::Absence,
        ];
        assert_eq!(regeneration_types, expectation);
    }

    #[test]
    fn an_empty_text_and_a_dash_are_the_absence_of_a_regeneration() {
        let texts = ["", "-", "_"];

        let regeneration_types = texts.map(RegenerationType::from);

        assert_eq!(regeneration_types, [RegenerationType::Absence; 3]);
    }

    #[test]
    fn a_foreign_text_regenerates_at_any_time() {
        let text = "garbage";

        let regeneration_type = RegenerationType::from(text);

        assert_eq!(regeneration_type, RegenerationType::default());
    }
}
