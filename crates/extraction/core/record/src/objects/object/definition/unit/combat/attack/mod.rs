mod attack_type;
mod weapon_type;

use crate::quantity::Cooldown;
pub use attack_type::AttackType;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use weapon_type::WeaponType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitAttack {
    pub minimum_damage: u32,
    pub maximum_damage: u32,
    pub range: u32,
    pub cooldown: Cooldown,
    pub attack_type: AttackType,
    pub weapon_type: WeaponType,
}

impl Layer for UnitAttack {
    type Layer = DomainLayer;
}

impl ValueObject for UnitAttack {}
