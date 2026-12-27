use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum DisplacementPolicy {
    #[default]
    Swap,
    Obstruction,
}

impl Layer for DisplacementPolicy {
    type Layer = DomainLayer;
}

impl ValueObject for DisplacementPolicy {}
