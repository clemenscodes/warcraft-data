pub mod attack;

mod defense_type;
mod regeneration_type;

use super::ManaPool;
use crate::quantity::{Armor, RegenerationRate};
use attack::UnitAttack;
pub use defense_type::DefenseType;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use regeneration_type::RegenerationType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitCombat {
    pub hit_points: u32,
    pub hit_point_regeneration: RegenerationRate,
    pub regeneration_type: RegenerationType,
    pub armor: Armor,
    pub defense_type: DefenseType,
    pub attack: Option<UnitAttack>,
    pub mana_pool: Option<ManaPool>,
}

impl Layer for UnitCombat {
    type Layer = DomainLayer;
}

impl ValueObject for UnitCombat {}
