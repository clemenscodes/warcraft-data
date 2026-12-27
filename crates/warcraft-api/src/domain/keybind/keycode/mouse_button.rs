use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

/// A mouse side button Warcraft III can bind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MouseButton {
    Back,
    Forward,
}

impl Layer for MouseButton {
    type Layer = DomainLayer;
}

impl ValueObject for MouseButton {}
