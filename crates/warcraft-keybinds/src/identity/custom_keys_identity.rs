use stack_domain_driven_design_core::identifier::Identifier;
use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

/// The identity of the one [`crate::CustomKeys`] aggregate. There is exactly one
/// `CustomKeys` per editor, so its identity carries no data: every value of this type
/// names that same aggregate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CustomKeysIdentity;

impl Layer for CustomKeysIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for CustomKeysIdentity {}

impl Identifier for CustomKeysIdentity {}

#[cfg(test)]
mod ddd_marker_tests {
    use super::CustomKeysIdentity;
    use crate::ddd_conformance::assert_identifier;

    #[test]
    fn custom_keys_identity_is_an_identifier() {
        assert_identifier::<CustomKeysIdentity>();
    }
}
