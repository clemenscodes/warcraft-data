use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::combat::attack;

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

impl From<attack::WeaponType> for WeaponType {
    fn from(weapon_type: attack::WeaponType) -> Self {
        match weapon_type {
            attack::WeaponType::NormalWeapon => Self::NormalWeapon,
            attack::WeaponType::InstantWeapon => Self::InstantWeapon,
            attack::WeaponType::Artillery => Self::Artillery,
            attack::WeaponType::ArtilleryLine => Self::ArtilleryLine,
            attack::WeaponType::Missile => Self::Missile,
            attack::WeaponType::MissileSplash => Self::MissileSplash,
            attack::WeaponType::MissileBounce => Self::MissileBounce,
            attack::WeaponType::MissileLine => Self::MissileLine,
            attack::WeaponType::Absence => Self::Absence,
            attack::WeaponType::UnknownType => Self::UnknownType,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_weapon_type_of_the_core_has_its_counterpart() {
        let weapon_types = [
            attack::WeaponType::NormalWeapon,
            attack::WeaponType::InstantWeapon,
            attack::WeaponType::Artillery,
            attack::WeaponType::ArtilleryLine,
            attack::WeaponType::Missile,
            attack::WeaponType::MissileSplash,
            attack::WeaponType::MissileBounce,
            attack::WeaponType::MissileLine,
            attack::WeaponType::Absence,
            attack::WeaponType::UnknownType,
        ];

        let counterparts = weapon_types.map(WeaponType::from);

        assert_eq!(
            counterparts,
            [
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
            ]
        );
    }
}
