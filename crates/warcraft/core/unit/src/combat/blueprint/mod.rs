use crate::attack::UnitAttack;
use crate::mana_pool::ManaPool;
use crate::regeneration_type::RegenerationType;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_combat::DefenseType;
use warcraft_core_quantity::{Armor, RegenerationRate};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitCombatBlueprint {
    pub hit_points: u32,
    pub hit_point_regeneration: RegenerationRate,
    pub regeneration_type: RegenerationType,
    pub armor: Armor,
    pub defense_type: DefenseType,
    pub attack: Option<UnitAttack>,
    pub mana_pool: Option<ManaPool>,
}

impl Layer for UnitCombatBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for UnitCombatBlueprint {}
