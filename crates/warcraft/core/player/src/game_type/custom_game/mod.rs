use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum CustomGameType {
    DirectStrike,
    Legion,
    ForeignMap,
}

impl Layer for CustomGameType {
    type Layer = DomainLayer;
}

impl ValueObject for CustomGameType {}
