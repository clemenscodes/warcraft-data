use stack_domain_driven_design_core::identifier::Identifier;
use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

/// The identity of the one [`crate::GridLayout`] aggregate. There is exactly one
/// `GridLayout` per editor, so its identity carries no data: every value of this type
/// names that same aggregate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GridLayoutIdentity;

impl Layer for GridLayoutIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for GridLayoutIdentity {}

impl Identifier for GridLayoutIdentity {}

#[cfg(test)]
mod ddd_marker_tests {
    use super::GridLayoutIdentity;
    use crate::ddd_conformance::assert_identifier;

    #[test]
    fn grid_layout_identity_is_an_identifier() {
        assert_identifier::<GridLayoutIdentity>();
    }
}
