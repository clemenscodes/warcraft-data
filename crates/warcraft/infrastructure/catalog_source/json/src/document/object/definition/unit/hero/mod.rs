pub mod base;
pub mod growth;
pub mod primary_attribute;

use crate::document::default_value::DefaultValue;
use crate::document::object::definition::unit::mana_pool::ManaPoolRecord;
use base::AttributeBaseRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use growth::AttributeGrowthRecord;
use primary_attribute::PrimaryAttributeRecord;
use serde::{Deserialize, Serialize};
use warcraft_core_unit::{
    AttributeBase, AttributeGrowth, HeroAttributes, ManaPool, PrimaryAttribute,
};

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct HeroRecord {
    #[serde(with = "PrimaryAttributeRecord")]
    pub primary_attribute: PrimaryAttribute,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub base: AttributeBaseRecord,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub growth: AttributeGrowthRecord,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub mana_pool: ManaPoolRecord,
}

impl Layer for HeroRecord {
    type Layer = InfrastructureLayer;
}

impl From<HeroAttributes> for HeroRecord {
    fn from(hero_attributes: HeroAttributes) -> Self {
        let mana_pool = hero_attributes.mana_pool();
        let base = hero_attributes.base();
        let growth = hero_attributes.growth();
        Self {
            primary_attribute: hero_attributes.primary_attribute(),
            base: AttributeBaseRecord::from(base),
            growth: AttributeGrowthRecord::from(growth),
            mana_pool: ManaPoolRecord::from(mana_pool),
        }
    }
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
        Self::from((
            hero_mana_pool,
            attribute_base,
            attribute_growth,
            primary_attribute,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hero_reads_from_its_text() {
        let text = r#"{"primary_attribute":"agility","base":{"agility":22},"growth":{"agility":1750},"mana_pool":{"mana":225}}"#;
        let mana_pool = ManaPoolRecord {
            mana: 225,
            regeneration: 0,
        };
        let base = AttributeBase::from((0, 22, 0));
        let growth = AttributeGrowthRecord {
            agility: 1750,
            ..AttributeGrowthRecord::default()
        };
        let definition = HeroAttributes::from((
            ManaPool::from(mana_pool),
            base,
            AttributeGrowth::from(growth),
            PrimaryAttribute::Agility,
        ));

        let record: HeroRecord = serde_json::from_str(text).unwrap();

        assert_eq!(HeroAttributes::from(record), definition);
    }

    #[test]
    fn a_hero_serializes_as_its_text() {
        let mana_pool = ManaPoolRecord {
            mana: 225,
            regeneration: 0,
        };
        let base = AttributeBase::from((0, 22, 0));
        let growth = AttributeGrowthRecord {
            agility: 1750,
            ..AttributeGrowthRecord::default()
        };
        let definition = HeroAttributes::from((
            ManaPool::from(mana_pool),
            base,
            AttributeGrowth::from(growth),
            PrimaryAttribute::Agility,
        ));

        let record = HeroRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"primary_attribute":"agility","base":{"agility":22},"growth":{"agility":1750},"mana_pool":{"mana":225}}"#
        );
    }
}
