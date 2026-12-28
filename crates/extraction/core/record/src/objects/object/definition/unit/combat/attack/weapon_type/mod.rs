use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum WeaponType {
    NormalWeapon,
    InstantWeapon,
    Artillery,
    ArtilleryLine,
    Missile,
    MissileSplash,
    MissileBounce,
    MissileLine,
    Absence,
    #[default]
    UnknownType,
}

impl Layer for WeaponType {
    type Layer = DomainLayer;
}

impl ValueObject for WeaponType {}

impl From<&str> for WeaponType {
    fn from(text: &str) -> Self {
        let lowercase_text = text.trim().to_ascii_lowercase();
        match lowercase_text.as_str() {
            "normal" => Self::NormalWeapon,
            "instant" => Self::InstantWeapon,
            "artillery" => Self::Artillery,
            "aline" => Self::ArtilleryLine,
            "missile" => Self::Missile,
            "msplash" => Self::MissileSplash,
            "mbounce" => Self::MissileBounce,
            "mline" => Self::MissileLine,
            "none" => Self::Absence,
            _ => Self::UnknownType,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_of_the_game_makes_its_weapon_type() {
        let texts = [
            "normal",
            "instant",
            "artillery",
            "aline",
            "missile",
            "msplash",
            "mbounce",
            "mline",
            "none",
        ];

        let weapon_types = texts.map(WeaponType::from);

        assert_eq!(
            weapon_types,
            [
                WeaponType::NormalWeapon,
                WeaponType::InstantWeapon,
                WeaponType::Artillery,
                WeaponType::ArtilleryLine,
                WeaponType::Missile,
                WeaponType::MissileSplash,
                WeaponType::MissileBounce,
                WeaponType::MissileLine,
                WeaponType::Absence
            ]
        );
    }

    #[test]
    fn a_text_in_upper_case_with_spaces_around_it_makes_the_same_weapon_type() {
        let text = " NORMAL ";

        let weapon_type = WeaponType::from(text);

        assert_eq!(weapon_type, WeaponType::NormalWeapon);
    }

    #[test]
    fn a_foreign_text_makes_the_default_weapon_type() {
        let text = "garbage";

        let weapon_type = WeaponType::from(text);

        assert_eq!(weapon_type, WeaponType::UnknownType);
        assert_eq!(weapon_type, WeaponType::default());
    }
}
