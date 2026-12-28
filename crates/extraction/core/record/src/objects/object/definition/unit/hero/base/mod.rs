use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttributeBase {
    pub strength: u32,
    pub agility: u32,
    pub intelligence: u32,
}

impl Layer for AttributeBase {
    type Layer = DomainLayer;
}

impl ValueObject for AttributeBase {}
