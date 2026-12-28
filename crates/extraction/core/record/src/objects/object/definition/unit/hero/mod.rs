pub mod primary_attribute;

mod base;
mod growth;

use super::ManaPool;
pub use base::AttributeBase;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use growth::AttributeGrowth;
use primary_attribute::PrimaryAttribute;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HeroAttributes {
    pub mana_pool: ManaPool,
    pub base: AttributeBase,
    pub growth: AttributeGrowth,
    pub primary_attribute: PrimaryAttribute,
}

impl Layer for HeroAttributes {
    type Layer = DomainLayer;
}

impl ValueObject for HeroAttributes {}
