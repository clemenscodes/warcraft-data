use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum HotkeyPolicy {
    #[default]
    GridLetter,
    Constancy,
}

impl Layer for HotkeyPolicy {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyPolicy {}
