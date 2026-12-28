pub mod base;
pub mod growth;
pub mod primary_attribute;

use crate::catalog_destination::record::object::definition::unit::mana_pool::ManaPool;
use base::AttributeBase;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::unit::hero;
use growth::AttributeGrowth;
use primary_attribute::PrimaryAttribute;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HeroAttributes {
    pub mana_pool: ManaPool,
    pub base: AttributeBase,
    pub growth: AttributeGrowth,
    pub primary_attribute: PrimaryAttribute,
}

impl Layer for HeroAttributes {
    type Layer = ApplicationLayer;
}

impl From<hero::HeroAttributes> for HeroAttributes {
    fn from(record: hero::HeroAttributes) -> Self {
        let hero::HeroAttributes {
            mana_pool,
            base,
            growth,
            primary_attribute,
        } = record;
        Self {
            mana_pool: ManaPool::from(mana_pool),
            base: AttributeBase::from(base),
            growth: AttributeGrowth::from(growth),
            primary_attribute: PrimaryAttribute::from(primary_attribute),
        }
    }
}
