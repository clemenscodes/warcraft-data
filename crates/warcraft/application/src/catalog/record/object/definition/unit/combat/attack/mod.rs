use crate::combat::{AttackType, WeaponType};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_quantity::Cooldown;
use warcraft_core_unit::{UnitAttack, UnitAttackBlueprint};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttackRecord {
    pub minimum_damage: u32,
    pub maximum_damage: u32,
    pub range: u32,
    pub cooldown: u32,
    pub attack_type: AttackType,
    pub weapon_type: WeaponType,
}

impl Layer for AttackRecord {
    type Layer = ApplicationLayer;
}

impl From<AttackRecord> for UnitAttack {
    fn from(record: AttackRecord) -> Self {
        let AttackRecord {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        } = record;
        Self::from(UnitAttackBlueprint {
            minimum_damage,
            maximum_damage,
            range,
            cooldown: Cooldown::from(cooldown),
            attack_type: warcraft_core_combat::AttackType::from(attack_type),
            weapon_type: warcraft_core_combat::WeaponType::from(weapon_type),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_an_attack_converts_into_its_counterpart_of_the_core() {
        let record = AttackRecord {
            minimum_damage: 45,
            maximum_damage: 62,
            range: 1150,
            cooldown: 3500,
            attack_type: AttackType::SiegeAttack,
            weapon_type: WeaponType::Artillery,
        };

        let counterpart = UnitAttack::from(record);

        let expectation = UnitAttack::from(UnitAttackBlueprint {
            minimum_damage: 45,
            maximum_damage: 62,
            range: 1150,
            cooldown: Cooldown::from(3500),
            attack_type: warcraft_core_combat::AttackType::SiegeAttack,
            weapon_type: warcraft_core_combat::WeaponType::Artillery,
        });
        assert_eq!(counterpart, expectation);
    }
}
