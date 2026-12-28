use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_combat::{AttackType, WeaponType};
use warcraft_core_quantity::Cooldown;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitAttackBlueprint {
    pub minimum_damage: u32,
    pub maximum_damage: u32,
    pub range: u32,
    pub cooldown: Cooldown,
    pub attack_type: AttackType,
    pub weapon_type: WeaponType,
}

impl Layer for UnitAttackBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for UnitAttackBlueprint {}
