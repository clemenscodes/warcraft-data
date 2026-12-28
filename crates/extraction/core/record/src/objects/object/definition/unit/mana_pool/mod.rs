use crate::quantity::RegenerationRate;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ManaPool {
    pub mana: u32,
    pub regeneration: RegenerationRate,
}

impl Layer for ManaPool {
    type Layer = DomainLayer;
}

impl ValueObject for ManaPool {}
