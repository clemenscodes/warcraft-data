pub mod attack_type;
pub mod weapon_type;

use attack_type::AttackType;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::combat::attack;
use weapon_type::WeaponType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitAttack {
    pub minimum_damage: u32,
    pub maximum_damage: u32,
    pub range: u32,
    pub cooldown: u32,
    pub attack_type: AttackType,
    pub weapon_type: WeaponType,
}

impl Layer for UnitAttack {
    type Layer = ApplicationLayer;
}

impl From<attack::UnitAttack> for UnitAttack {
    fn from(record: attack::UnitAttack) -> Self {
        let attack::UnitAttack {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        } = record;
        Self {
            minimum_damage,
            maximum_damage,
            range,
            cooldown: cooldown.millisecond_count(),
            attack_type: AttackType::from(attack_type),
            weapon_type: WeaponType::from(weapon_type),
        }
    }
}
