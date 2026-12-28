use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_unit::AttributeBase;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeBaseRecord {
    pub strength: u32,
    pub agility: u32,
    pub intelligence: u32,
}

impl Layer for AttributeBaseRecord {
    type Layer = ApplicationLayer;
}

impl From<AttributeBaseRecord> for AttributeBase {
    fn from(record: AttributeBaseRecord) -> Self {
        let AttributeBaseRecord {
            strength,
            agility,
            intelligence,
        } = record;
        Self::from((strength, agility, intelligence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_an_attribute_base_converts_into_its_counterpart_of_the_core() {
        let record = AttributeBaseRecord {
            strength: 22,
            agility: 13,
            intelligence: 17,
        };

        let counterpart = AttributeBase::from(record);

        let expectation = AttributeBase::from((22, 13, 17));
        assert_eq!(counterpart, expectation);
    }
}
