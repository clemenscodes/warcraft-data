use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ManaPool {
    pub mana: u32,
    pub regeneration: u32,
}

impl Layer for ManaPool {
    type Layer = ApplicationLayer;
}

impl From<unit::ManaPool> for ManaPool {
    fn from(record: unit::ManaPool) -> Self {
        let unit::ManaPool { mana, regeneration } = record;
        Self {
            mana,
            regeneration: regeneration.thousandth_count(),
        }
    }
}
