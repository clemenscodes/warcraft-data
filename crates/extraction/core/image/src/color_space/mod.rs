use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub enum ColorSpace {
    LinearLight,
    StandardRedGreenBlue,
}

impl Layer for ColorSpace {
    type Layer = DomainLayer;
}

impl ValueObject for ColorSpace {}
