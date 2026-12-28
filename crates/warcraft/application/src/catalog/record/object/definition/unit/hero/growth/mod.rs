use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_quantity::GrowthRate;
use warcraft_core_unit::AttributeGrowth;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeGrowthRecord {
    pub strength: u32,
    pub agility: u32,
    pub intelligence: u32,
}

impl Layer for AttributeGrowthRecord {
    type Layer = ApplicationLayer;
}

impl From<AttributeGrowthRecord> for AttributeGrowth {
    fn from(record: AttributeGrowthRecord) -> Self {
        let AttributeGrowthRecord {
            strength,
            agility,
            intelligence,
        } = record;
        let strength_growth = GrowthRate::from(strength);
        let agility_growth = GrowthRate::from(agility);
        let intelligence_growth = GrowthRate::from(intelligence);
        Self::from((strength_growth, agility_growth, intelligence_growth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_an_attribute_growth_converts_into_its_counterpart_of_the_core() {
        let record = AttributeGrowthRecord {
            strength: 2700,
            agility: 1500,
            intelligence: 1800,
        };

        let counterpart = AttributeGrowth::from(record);

        let expectation = AttributeGrowth::from((
            GrowthRate::from(2700),
            GrowthRate::from(1500),
            GrowthRate::from(1800),
        ));
        assert_eq!(counterpart, expectation);
    }
}
