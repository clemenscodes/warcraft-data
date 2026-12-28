use domain_driven_design_application::layer::{ApplicationLayer, Layer};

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
    type Layer = ApplicationLayer;
}

impl From<WeaponType> for warcraft_core_combat::WeaponType {
    fn from(weapon_type: WeaponType) -> Self {
        match weapon_type {
            WeaponType::NormalWeapon => Self::NormalWeapon,
            WeaponType::InstantWeapon => Self::InstantWeapon,
            WeaponType::Artillery => Self::Artillery,
            WeaponType::ArtilleryLine => Self::ArtilleryLine,
            WeaponType::Missile => Self::Missile,
            WeaponType::MissileSplash => Self::MissileSplash,
            WeaponType::MissileBounce => Self::MissileBounce,
            WeaponType::MissileLine => Self::MissileLine,
            WeaponType::Absence => Self::Absence,
            WeaponType::UnknownType => Self::UnknownType,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weapon_type_is_translated_into_its_counterpart_of_the_core() {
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

        let counterparts = weapon_types.map(warcraft_core_combat::WeaponType::from);

        let expectation = [
            warcraft_core_combat::WeaponType::NormalWeapon,
            warcraft_core_combat::WeaponType::InstantWeapon,
            warcraft_core_combat::WeaponType::Artillery,
            warcraft_core_combat::WeaponType::ArtilleryLine,
            warcraft_core_combat::WeaponType::Missile,
            warcraft_core_combat::WeaponType::MissileSplash,
            warcraft_core_combat::WeaponType::MissileBounce,
            warcraft_core_combat::WeaponType::MissileLine,
            warcraft_core_combat::WeaponType::Absence,
            warcraft_core_combat::WeaponType::UnknownType,
        ];
        assert_eq!(counterparts, expectation);
    }
}
