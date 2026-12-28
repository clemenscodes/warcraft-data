use crate::translation::object::definition::unit::mana_pool::ManaPoolTranslation;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::object::definition::unit::combat::attack::UnitAttack;
use extraction_application::catalog_destination::record::object::definition::unit::combat::attack::{attack_type, weapon_type};
use extraction_application::catalog_destination::record::object::definition::unit::combat::{defense_type, regeneration_type};
use extraction_application::catalog_destination::record::object::definition::unit::combat;
use warcraft_application::catalog::record::object::definition::unit::combat::CombatRecord;
use warcraft_application::catalog::record::object::definition::unit::combat::attack::AttackRecord;
use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
use warcraft_application::combat::{AttackType, DefenseType, WeaponType};
use warcraft_application::unit::RegenerationType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CombatTranslation {
    combat: combat::UnitCombat,
}

impl Layer for CombatTranslation {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for CombatTranslation {}

impl From<combat::UnitCombat> for CombatTranslation {
    fn from(combat: combat::UnitCombat) -> Self {
        Self { combat }
    }
}

impl CombatTranslation {
    fn translate_attack_type(attack_type: attack_type::AttackType) -> AttackType {
        match attack_type {
            attack_type::AttackType::NormalAttack => AttackType::NormalAttack,
            attack_type::AttackType::PierceAttack => AttackType::PierceAttack,
            attack_type::AttackType::SiegeAttack => AttackType::SiegeAttack,
            attack_type::AttackType::MagicAttack => AttackType::MagicAttack,
            attack_type::AttackType::ChaosAttack => AttackType::ChaosAttack,
            attack_type::AttackType::HeroAttack => AttackType::HeroAttack,
            attack_type::AttackType::SpellAttack => AttackType::SpellAttack,
            attack_type::AttackType::UnknownType => AttackType::UnknownType,
        }
    }

    fn translate_weapon_type(weapon_type: weapon_type::WeaponType) -> WeaponType {
        match weapon_type {
            weapon_type::WeaponType::NormalWeapon => WeaponType::NormalWeapon,
            weapon_type::WeaponType::InstantWeapon => WeaponType::InstantWeapon,
            weapon_type::WeaponType::Artillery => WeaponType::Artillery,
            weapon_type::WeaponType::ArtilleryLine => WeaponType::ArtilleryLine,
            weapon_type::WeaponType::Missile => WeaponType::Missile,
            weapon_type::WeaponType::MissileSplash => WeaponType::MissileSplash,
            weapon_type::WeaponType::MissileBounce => WeaponType::MissileBounce,
            weapon_type::WeaponType::MissileLine => WeaponType::MissileLine,
            weapon_type::WeaponType::Absence => WeaponType::Absence,
            weapon_type::WeaponType::UnknownType => WeaponType::UnknownType,
        }
    }

    fn translate_defense_type(defense_type: defense_type::DefenseType) -> DefenseType {
        match defense_type {
            defense_type::DefenseType::LightArmor => DefenseType::LightArmor,
            defense_type::DefenseType::MediumArmor => DefenseType::MediumArmor,
            defense_type::DefenseType::HeavyArmor => DefenseType::HeavyArmor,
            defense_type::DefenseType::Fortification => DefenseType::Fortification,
            defense_type::DefenseType::NormalArmor => DefenseType::NormalArmor,
            defense_type::DefenseType::HeroArmor => DefenseType::HeroArmor,
            defense_type::DefenseType::DivineArmor => DefenseType::DivineArmor,
            defense_type::DefenseType::Absence => DefenseType::Absence,
        }
    }

    fn translate_regeneration_type(
        regeneration_type: regeneration_type::RegenerationType,
    ) -> RegenerationType {
        match regeneration_type {
            regeneration_type::RegenerationType::AnyTime => RegenerationType::AnyTime,
            regeneration_type::RegenerationType::Night => RegenerationType::Night,
            regeneration_type::RegenerationType::Blight => RegenerationType::Blight,
            regeneration_type::RegenerationType::Absence => RegenerationType::Absence,
        }
    }

    fn translate_attack(attack: UnitAttack) -> AttackRecord {
        let UnitAttack {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        } = attack;
        AttackRecord {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type: Self::translate_attack_type(attack_type),
            weapon_type: Self::translate_weapon_type(weapon_type),
        }
    }
}

impl From<CombatTranslation> for CombatRecord {
    fn from(translation: CombatTranslation) -> Self {
        let combat::UnitCombat {
            hit_points,
            hit_point_regeneration,
            regeneration_type,
            armor,
            defense_type,
            attack,
            mana_pool,
        } = translation.combat;
        let mana_pool = mana_pool.map(ManaPoolTranslation::from);
        Self {
            hit_points,
            hit_point_regeneration,
            regeneration_type: CombatTranslation::translate_regeneration_type(regeneration_type),
            armor,
            defense_type: CombatTranslation::translate_defense_type(defense_type),
            attack: attack.map(CombatTranslation::translate_attack),
            mana_pool: mana_pool.map(ManaPoolRecord::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_attack_type_has_its_counterpart() {
        let attack_types = [
            attack_type::AttackType::NormalAttack,
            attack_type::AttackType::PierceAttack,
            attack_type::AttackType::SiegeAttack,
            attack_type::AttackType::MagicAttack,
            attack_type::AttackType::ChaosAttack,
            attack_type::AttackType::HeroAttack,
            attack_type::AttackType::SpellAttack,
            attack_type::AttackType::UnknownType,
        ];

        let counterparts = attack_types.map(CombatTranslation::translate_attack_type);

        let expectation = [
            AttackType::NormalAttack,
            AttackType::PierceAttack,
            AttackType::SiegeAttack,
            AttackType::MagicAttack,
            AttackType::ChaosAttack,
            AttackType::HeroAttack,
            AttackType::SpellAttack,
            AttackType::UnknownType,
        ];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_weapon_type_has_its_counterpart() {
        let weapon_types = [
            weapon_type::WeaponType::NormalWeapon,
            weapon_type::WeaponType::InstantWeapon,
            weapon_type::WeaponType::Artillery,
            weapon_type::WeaponType::ArtilleryLine,
            weapon_type::WeaponType::Missile,
            weapon_type::WeaponType::MissileSplash,
            weapon_type::WeaponType::MissileBounce,
            weapon_type::WeaponType::MissileLine,
            weapon_type::WeaponType::Absence,
            weapon_type::WeaponType::UnknownType,
        ];

        let counterparts = weapon_types.map(CombatTranslation::translate_weapon_type);

        let expectation = [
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
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_defense_type_has_its_counterpart() {
        let defense_types = [
            defense_type::DefenseType::LightArmor,
            defense_type::DefenseType::MediumArmor,
            defense_type::DefenseType::HeavyArmor,
            defense_type::DefenseType::Fortification,
            defense_type::DefenseType::NormalArmor,
            defense_type::DefenseType::HeroArmor,
            defense_type::DefenseType::DivineArmor,
            defense_type::DefenseType::Absence,
        ];

        let counterparts = defense_types.map(CombatTranslation::translate_defense_type);

        let expectation = [
            DefenseType::LightArmor,
            DefenseType::MediumArmor,
            DefenseType::HeavyArmor,
            DefenseType::Fortification,
            DefenseType::NormalArmor,
            DefenseType::HeroArmor,
            DefenseType::DivineArmor,
            DefenseType::Absence,
        ];
        assert_eq!(counterparts, expectation);
    }

    #[test]
    fn every_regeneration_type_has_its_counterpart() {
        let regeneration_types = [
            regeneration_type::RegenerationType::AnyTime,
            regeneration_type::RegenerationType::Night,
            regeneration_type::RegenerationType::Blight,
            regeneration_type::RegenerationType::Absence,
        ];

        let counterparts = regeneration_types.map(CombatTranslation::translate_regeneration_type);

        let expectation = [
            RegenerationType::AnyTime,
            RegenerationType::Night,
            RegenerationType::Blight,
            RegenerationType::Absence,
        ];
        assert_eq!(counterparts, expectation);
    }
}
