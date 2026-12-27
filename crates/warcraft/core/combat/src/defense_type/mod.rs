use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum DefenseType {
    LightArmor,
    MediumArmor,
    HeavyArmor,
    Fortification,
    NormalArmor,
    HeroArmor,
    DivineArmor,
    #[default]
    Absence,
}

impl Layer for DefenseType {
    type Layer = DomainLayer;
}

impl ValueObject for DefenseType {}

impl DefenseType {
    pub const DEFENSE_TYPES: [Self; 8] = [
        Self::LightArmor,
        Self::MediumArmor,
        Self::HeavyArmor,
        Self::Fortification,
        Self::NormalArmor,
        Self::HeroArmor,
        Self::DivineArmor,
        Self::Absence,
    ];
}

impl From<&str> for DefenseType {
    fn from(text: &str) -> Self {
        let lowercase_text = text.trim().to_ascii_lowercase();
        match lowercase_text.as_str() {
            "small" | "light" => Self::LightArmor,
            "medium" => Self::MediumArmor,
            "large" | "heavy" => Self::HeavyArmor,
            "fort" | "fortified" => Self::Fortification,
            "normal" => Self::NormalArmor,
            "hero" => Self::HeroArmor,
            "divine" => Self::DivineArmor,
            _ => Self::Absence,
        }
    }
}

impl fmt::Display for DefenseType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::LightArmor => "Light",
            Self::MediumArmor => "Medium",
            Self::HeavyArmor => "Heavy",
            Self::Fortification => "Fortified",
            Self::NormalArmor => "Normal",
            Self::HeroArmor => "Hero",
            Self::DivineArmor => "Divine",
            Self::Absence => "Unarmored",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_of_the_game_makes_its_defense_type() {
        let texts = [
            "small",
            "light",
            "medium",
            "large",
            "heavy",
            "fort",
            "fortified",
            "normal",
            "hero",
            "divine",
        ];

        let defense_types = texts.map(DefenseType::from);

        assert_eq!(
            defense_types,
            [
                DefenseType::LightArmor,
                DefenseType::LightArmor,
                DefenseType::MediumArmor,
                DefenseType::HeavyArmor,
                DefenseType::HeavyArmor,
                DefenseType::Fortification,
                DefenseType::Fortification,
                DefenseType::NormalArmor,
                DefenseType::HeroArmor,
                DefenseType::DivineArmor
            ]
        );
    }

    #[test]
    fn a_text_in_upper_case_with_spaces_around_it_makes_the_same_defense_type() {
        let text = " SMALL ";

        let defense_type = DefenseType::from(text);

        assert_eq!(defense_type, DefenseType::LightArmor);
    }

    #[test]
    fn a_foreign_text_makes_the_default_defense_type() {
        let text = "garbage";

        let defense_type = DefenseType::from(text);

        assert_eq!(defense_type, DefenseType::Absence);
        assert_eq!(defense_type, DefenseType::default());
    }

    #[test]
    fn every_defense_type_reads_as_its_label() {
        let defense_types = [
            DefenseType::LightArmor,
            DefenseType::MediumArmor,
            DefenseType::HeavyArmor,
            DefenseType::Fortification,
            DefenseType::NormalArmor,
            DefenseType::HeroArmor,
            DefenseType::DivineArmor,
            DefenseType::Absence,
        ];

        let labels = defense_types.map(|defense_type| defense_type.to_string());

        assert_eq!(
            labels,
            [
                "Light",
                "Medium",
                "Heavy",
                "Fortified",
                "Normal",
                "Hero",
                "Divine",
                "Unarmored"
            ]
        );
    }

    #[test]
    fn the_defense_types_are_in_the_order_of_the_damage_table() {
        let labels = DefenseType::DEFENSE_TYPES.map(|defense_type| defense_type.to_string());

        let expectation = [
            "Light",
            "Medium",
            "Heavy",
            "Fortified",
            "Normal",
            "Hero",
            "Divine",
            "Unarmored",
        ];
        assert_eq!(labels, expectation);
    }
}
