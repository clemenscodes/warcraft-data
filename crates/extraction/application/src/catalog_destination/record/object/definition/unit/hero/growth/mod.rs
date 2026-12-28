use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::hero;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeGrowth {
    pub strength: u32,
    pub agility: u32,
    pub intelligence: u32,
}

impl Layer for AttributeGrowth {
    type Layer = ApplicationLayer;
}

impl From<hero::AttributeGrowth> for AttributeGrowth {
    fn from(record: hero::AttributeGrowth) -> Self {
        let hero::AttributeGrowth {
            strength,
            agility,
            intelligence,
        } = record;
        Self {
            strength: strength.thousandth_count(),
            agility: agility.thousandth_count(),
            intelligence: intelligence.thousandth_count(),
        }
    }
}
