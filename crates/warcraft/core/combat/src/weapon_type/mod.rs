use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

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

impl WeaponType {
    pub fn targets_ground(&self) -> bool {
        matches!(self, Self::Artillery | Self::ArtilleryLine)
    }
}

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

impl fmt::Display for WeaponType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::NormalWeapon => "Normal",
            Self::InstantWeapon => "Instant",
            Self::Artillery => "Artillery (Targets Ground)",
            Self::ArtilleryLine => "Artillery (Line)",
            Self::Missile => "Missile",
            Self::MissileSplash => "Missile (Splash)",
            Self::MissileBounce => "Missile (Bounce)",
            Self::MissileLine => "Missile (Line)",
            Self::Absence => "None",
            Self::UnknownType => "Unknown",
        };
        formatter.write_str(label)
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

    #[test]
    fn every_weapon_type_reads_as_its_label() {
        let weapon_types = [
            WeaponType::NormalWeapon,
            WeaponType::InstantWeapon,
            WeaponType::Artillery,
            WeaponType::ArtilleryLine,
            WeaponType::Missile,
            WeaponType::MissileSplash,
            WeaponType::MissileBounce,
            WeaponType::MissileLine,
            WeaponType::Absence,
            WeaponType::UnknownType,
        ];

        let labels = weapon_types.map(|weapon_type| weapon_type.to_string());

        assert_eq!(
            labels,
            [
                "Normal",
                "Instant",
                "Artillery (Targets Ground)",
                "Artillery (Line)",
                "Missile",
                "Missile (Splash)",
                "Missile (Bounce)",
                "Missile (Line)",
                "None",
                "Unknown"
            ]
        );
    }

    #[test]
    fn only_artillery_targets_the_ground() {
        let weapon_types = [
            WeaponType::Artillery,
            WeaponType::ArtilleryLine,
            WeaponType::Missile,
            WeaponType::NormalWeapon,
        ];

        let targets = weapon_types.map(|weapon_type| weapon_type.targets_ground());

        assert_eq!(targets, [true, true, false, false]);
    }
}
