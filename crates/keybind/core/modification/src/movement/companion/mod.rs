use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum CompanionPolicy {
    #[default]
    Escort,
    Independence,
}

impl Layer for CompanionPolicy {
    type Layer = DomainLayer;
}

impl ValueObject for CompanionPolicy {}
