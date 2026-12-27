//! Compile-time conformance assertions for the role vocabulary of
//! `stack_domain_driven_design_core`.
//!
//! Each helper is a generic function whose `where` bound is the trait's own
//! contract. Calling `assert_value_object::<Hotkey>()` from a test fails to
//! compile unless `Hotkey` genuinely implements
//! `stack_domain_driven_design_core::value_object::ValueObject`. These are the
//! domain-crate analogue of the existing `assert_domain_aggregate` pattern,
//! generalized to every role this crate adopts. The whole module is compiled
//! only under `#[cfg(test)]` (see the declaration in `lib.rs`), so the
//! assertions add no cost to the shipped crate.

use stack_domain_driven_design_core::domain::DomainService;
use stack_domain_driven_design_core::entity::Entity;
use stack_domain_driven_design_core::factory::Factory;
use stack_domain_driven_design_core::identifier::Identifier;
use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::read_model::ReadModel;
use stack_domain_driven_design_core::specification::Specification;
use stack_domain_driven_design_core::value_object::ValueObject;

pub(crate) fn assert_value_object<Type>()
where
    Type: ValueObject,
{
}

pub(crate) fn assert_identifier<Type>()
where
    Type: Identifier,
{
}

pub(crate) fn assert_read_model<Type>()
where
    Type: ReadModel,
{
}

pub(crate) fn assert_entity<Type>()
where
    Type: Entity,
{
}

pub(crate) fn assert_domain_service<Type>()
where
    Type: DomainService,
{
}

pub(crate) fn assert_factory<Product, TheFactory>()
where
    Product: Layer<Layer = DomainLayer>,
    TheFactory: Factory<Product>,
{
}

pub(crate) fn assert_specification<Candidate, TheSpecification>()
where
    TheSpecification: Specification<Candidate>,
{
}

#[cfg(test)]
mod tests {
    use super::assert_domain_service;
    use super::assert_entity;
    use super::assert_factory;
    use super::assert_identifier;
    use super::assert_read_model;
    use super::assert_specification;
    use super::assert_value_object;
    use stack_domain_driven_design_core::domain::DomainService;
    use stack_domain_driven_design_core::entity::Entity;
    use stack_domain_driven_design_core::factory::Factory;
    use stack_domain_driven_design_core::identifier::Identifier;
    use stack_domain_driven_design_core::layer::DomainLayer;
    use stack_domain_driven_design_core::layer::Layer;
    use stack_domain_driven_design_core::read_model::ReadModel;
    use stack_domain_driven_design_core::specification::CandidateDecision;
    use stack_domain_driven_design_core::specification::Specification;
    use stack_domain_driven_design_core::value_object::ValueObject;
    use std::convert::Infallible;

    /// A single fixture that deliberately satisfies every domain role, purely
    /// to prove each assertion helper is wired to the right trait bound. Real
    /// domain types carry only the one role that fits them.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
    struct ConformantMarker;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
    struct EmptyBlueprint;

    impl Layer for ConformantMarker {
        type Layer = DomainLayer;
    }

    impl ValueObject for ConformantMarker {}

    impl Identifier for ConformantMarker {}

    impl ReadModel for ConformantMarker {}

    impl DomainService for ConformantMarker {}

    impl Entity for ConformantMarker {
        type Identity = Self;

        fn identity(&self) -> &Self::Identity {
            self
        }
    }

    impl Factory<Self> for ConformantMarker {
        type Blueprint<'blueprint> = EmptyBlueprint;
        type Error = Infallible;

        fn try_create_product(&self, _blueprint: Self::Blueprint<'_>) -> Result<Self, Self::Error> {
            Ok(*self)
        }
    }

    impl Specification<Self> for ConformantMarker {
        fn decide_acceptance(&self, _candidate: &Self) -> CandidateDecision {
            CandidateDecision::Acceptance
        }
    }

    #[test]
    fn harness_accepts_a_conformant_type() {
        assert_value_object::<ConformantMarker>();
        assert_identifier::<ConformantMarker>();
        assert_read_model::<ConformantMarker>();
        assert_entity::<ConformantMarker>();
        assert_domain_service::<ConformantMarker>();
        assert_factory::<ConformantMarker, ConformantMarker>();
        assert_specification::<ConformantMarker, ConformantMarker>();
    }
}
