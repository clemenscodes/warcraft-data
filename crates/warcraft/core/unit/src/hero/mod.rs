mod base;
mod growth;

use crate::mana_pool::ManaPool;
use crate::primary_attribute::PrimaryAttribute;
pub use base::AttributeBase;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use growth::AttributeGrowth;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HeroAttributes {
    mana_pool: ManaPool,
    base: AttributeBase,
    growth: AttributeGrowth,
    primary_attribute: PrimaryAttribute,
}

impl Layer for HeroAttributes {
    type Layer = DomainLayer;
}

impl ValueObject for HeroAttributes {}

impl HeroAttributes {
    pub fn mana_pool(&self) -> ManaPool {
        self.mana_pool
    }

    pub fn base(&self) -> AttributeBase {
        self.base
    }

    pub fn growth(&self) -> AttributeGrowth {
        self.growth
    }

    pub fn primary_attribute(&self) -> PrimaryAttribute {
        self.primary_attribute
    }
}

impl From<(ManaPool, AttributeBase, AttributeGrowth, PrimaryAttribute)> for HeroAttributes {
    fn from(
        (mana_pool, base, growth, primary_attribute): (
            ManaPool,
            AttributeBase,
            AttributeGrowth,
            PrimaryAttribute,
        ),
    ) -> Self {
        Self {
            mana_pool,
            base,
            growth,
            primary_attribute,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attributes_contain_the_mana_the_base_the_growth_and_the_primary_attribute() {
        let mana_pool = ManaPool::default();
        let base = AttributeBase::from((23, 11, 17));
        let growth = AttributeGrowth::default();
        let primary_attribute = PrimaryAttribute::Agility;

        let hero_attributes = HeroAttributes::from((mana_pool, base, growth, primary_attribute));

        assert_eq!(hero_attributes.mana_pool(), mana_pool);
        assert_eq!(hero_attributes.base(), base);
        assert_eq!(hero_attributes.growth(), growth);
        assert_eq!(
            hero_attributes.primary_attribute(),
            PrimaryAttribute::Agility
        );
    }
}
