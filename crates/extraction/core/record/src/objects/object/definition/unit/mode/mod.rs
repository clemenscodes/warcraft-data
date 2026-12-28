use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitMode {
    #[default]
    Melee,
    Campaign,
}

impl Layer for UnitMode {
    type Layer = DomainLayer;
}

impl ValueObject for UnitMode {}
