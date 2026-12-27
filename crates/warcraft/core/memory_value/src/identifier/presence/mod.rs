use crate::block::MemoryBlock;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum IdentifierPresence {
    Absence,
    Presence,
}

impl Layer for IdentifierPresence {
    type Layer = DomainLayer;
}

impl ValueObject for IdentifierPresence {}

impl From<MemoryBlock<4>> for IdentifierPresence {
    fn from(block: MemoryBlock<4>) -> Self {
        let empty_block = MemoryBlock::default();
        if block == empty_block {
            Self::Absence
        } else {
            Self::Presence
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_byte_that_is_not_zero_is_a_presence() {
        let blocks = [[0, 0, 0, 0], [0, 0, 0, 1]].map(MemoryBlock::from);

        let presences = blocks.map(IdentifierPresence::from);

        let expectation = [IdentifierPresence::Absence, IdentifierPresence::Presence];
        assert_eq!(presences, expectation);
    }
}
