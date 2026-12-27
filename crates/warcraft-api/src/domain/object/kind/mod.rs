//! [`WarcraftObjectKind`]: which kind of game object a `WarcraftObject` is.

use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarcraftObjectKind {
    #[default]
    Unit,
    Ability,
    Upgrade,
    Item,
    Command,
}

// DDD role: immutable, equality-by-value → Value Object.
impl Layer for WarcraftObjectKind {
    type Layer = DomainLayer;
}
impl ValueObject for WarcraftObjectKind {}
