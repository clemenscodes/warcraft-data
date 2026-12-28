use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum AttackType {
    NormalAttack,
    PierceAttack,
    SiegeAttack,
    MagicAttack,
    ChaosAttack,
    HeroAttack,
    SpellAttack,
    #[default]
    UnknownType,
}

impl Layer for AttackType {
    type Layer = DomainLayer;
}

impl ValueObject for AttackType {}

impl From<&str> for AttackType {
    fn from(text: &str) -> Self {
        let lowercase_text = text.trim().to_ascii_lowercase();
        match lowercase_text.as_str() {
            "normal" => Self::NormalAttack,
            "pierce" => Self::PierceAttack,
            "siege" => Self::SiegeAttack,
            "magic" => Self::MagicAttack,
            "chaos" => Self::ChaosAttack,
            "hero" => Self::HeroAttack,
            "spells" => Self::SpellAttack,
            _ => Self::UnknownType,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_of_the_game_makes_its_attack_type() {
        let texts = [
            "normal", "pierce", "siege", "magic", "chaos", "hero", "spells",
        ];

        let attack_types = texts.map(AttackType::from);

        assert_eq!(
            attack_types,
            [
                AttackType::NormalAttack,
                AttackType::PierceAttack,
                AttackType::SiegeAttack,
                AttackType::MagicAttack,
                AttackType::ChaosAttack,
                AttackType::HeroAttack,
                AttackType::SpellAttack
            ]
        );
    }

    #[test]
    fn a_text_in_upper_case_with_spaces_around_it_makes_the_same_attack_type() {
        let text = " NORMAL ";

        let attack_type = AttackType::from(text);

        assert_eq!(attack_type, AttackType::NormalAttack);
    }

    #[test]
    fn a_foreign_text_makes_the_default_attack_type() {
        let text = "garbage";

        let attack_type = AttackType::from(text);

        assert_eq!(attack_type, AttackType::UnknownType);
        assert_eq!(attack_type, AttackType::default());
    }
}
