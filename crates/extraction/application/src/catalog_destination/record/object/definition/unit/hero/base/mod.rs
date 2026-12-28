use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::hero;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeBase {
    pub strength: u32,
    pub agility: u32,
    pub intelligence: u32,
}

impl Layer for AttributeBase {
    type Layer = ApplicationLayer;
}

impl From<hero::AttributeBase> for AttributeBase {
    fn from(record: hero::AttributeBase) -> Self {
        let hero::AttributeBase {
            strength,
            agility,
            intelligence,
        } = record;
        Self {
            strength,
            agility,
            intelligence,
        }
    }
}
