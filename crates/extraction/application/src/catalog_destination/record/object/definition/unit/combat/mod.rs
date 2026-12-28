pub mod attack;
pub mod defense_type;
pub mod regeneration_type;

use crate::catalog_destination::record::object::definition::unit::mana_pool::ManaPool;
use attack::UnitAttack;
use defense_type::DefenseType;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::combat;
use regeneration_type::RegenerationType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct UnitCombat {
    pub hit_points: u32,
    pub hit_point_regeneration: u32,
    pub regeneration_type: RegenerationType,
    pub armor: i32,
    pub defense_type: DefenseType,
    pub attack: Option<UnitAttack>,
    pub mana_pool: Option<ManaPool>,
}

impl Layer for UnitCombat {
    type Layer = ApplicationLayer;
}

impl From<combat::UnitCombat> for UnitCombat {
    fn from(record: combat::UnitCombat) -> Self {
        let combat::UnitCombat {
            hit_points,
            hit_point_regeneration,
            regeneration_type,
            armor,
            defense_type,
            attack,
            mana_pool,
        } = record;
        Self {
            hit_points,
            hit_point_regeneration: hit_point_regeneration.thousandth_count(),
            regeneration_type: RegenerationType::from(regeneration_type),
            armor: armor.thousandth_count(),
            defense_type: DefenseType::from(defense_type),
            attack: attack.map(UnitAttack::from),
            mana_pool: mana_pool.map(ManaPool::from),
        }
    }
}
