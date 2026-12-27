use domain_driven_design_core::identifier::Identifier;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GridLayoutIdentity;

impl Layer for GridLayoutIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for GridLayoutIdentity {}

impl Identifier for GridLayoutIdentity {}
