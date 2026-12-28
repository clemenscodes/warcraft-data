pub mod base;
pub mod growth;

use crate::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
use crate::unit::PrimaryAttribute;
use base::AttributeBaseRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use growth::AttributeGrowthRecord;
use warcraft_core_unit::{AttributeBase, AttributeGrowth, HeroAttributes, ManaPool};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HeroRecord {
    pub primary_attribute: PrimaryAttribute,
    pub base: AttributeBaseRecord,
    pub growth: AttributeGrowthRecord,
    pub mana_pool: ManaPoolRecord,
}

impl Layer for HeroRecord {
    type Layer = ApplicationLayer;
}

impl From<HeroRecord> for HeroAttributes {
    fn from(record: HeroRecord) -> Self {
        let HeroRecord {
            primary_attribute,
            base,
            growth,
            mana_pool,
        } = record;
        let attribute_base = AttributeBase::from(base);
        let attribute_growth = AttributeGrowth::from(growth);
        let hero_mana_pool = ManaPool::from(mana_pool);
        let hero_attribute = warcraft_core_unit::PrimaryAttribute::from(primary_attribute);
        Self::from((
            hero_mana_pool,
            attribute_base,
            attribute_growth,
            hero_attribute,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::unit::hero::base::AttributeBaseRecord;
    use crate::catalog::record::object::definition::unit::hero::growth::AttributeGrowthRecord;

    #[test]
    fn the_record_of_a_hero_converts_into_its_counterpart_of_the_core() {
        let record = HeroRecord {
            primary_attribute: PrimaryAttribute::Agility,
            base: AttributeBaseRecord {
                agility: 22,
                ..AttributeBaseRecord::default()
            },
            growth: AttributeGrowthRecord {
                agility: 1750,
                ..AttributeGrowthRecord::default()
            },
            mana_pool: ManaPoolRecord {
                mana: 225,
                regeneration: 0,
            },
        };

        let counterpart = HeroAttributes::from(record);

        let expectation = HeroAttributes::from((
            ManaPool::from(ManaPoolRecord {
                mana: 225,
                regeneration: 0,
            }),
            AttributeBase::from((0, 22, 0)),
            AttributeGrowth::from(AttributeGrowthRecord {
                agility: 1750,
                ..AttributeGrowthRecord::default()
            }),
            warcraft_core_unit::PrimaryAttribute::Agility,
        ));
        assert_eq!(counterpart, expectation);
    }
}
