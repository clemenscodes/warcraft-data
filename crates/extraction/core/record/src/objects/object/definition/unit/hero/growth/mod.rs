use crate::quantity::GrowthRate;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeGrowth {
    pub strength: GrowthRate,
    pub agility: GrowthRate,
    pub intelligence: GrowthRate,
}

impl Layer for AttributeGrowth {
    type Layer = DomainLayer;
}

impl ValueObject for AttributeGrowth {}
