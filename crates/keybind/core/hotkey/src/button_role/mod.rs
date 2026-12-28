use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ButtonRole {
    #[default]
    OnButton,
    OffButton,
    ResearchButton,
}

impl Layer for ButtonRole {
    type Layer = DomainLayer;
}

impl ValueObject for ButtonRole {}
