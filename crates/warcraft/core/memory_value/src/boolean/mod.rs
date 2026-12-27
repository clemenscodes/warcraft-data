use crate::block::MemoryBlock;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, Copy, Default, Deserialize, Serialize)]
#[serde(from = "bool", into = "bool")]
pub struct Boolean {
    block: MemoryBlock<1>,
}

impl Layer for Boolean {
    type Layer = DomainLayer;
}

impl ValueObject for Boolean {}

impl PartialEq for Boolean {
    fn eq(&self, boolean: &Self) -> bool {
        self.boolean() == boolean.boolean()
    }
}

impl Eq for Boolean {}

impl Boolean {
    pub fn boolean(&self) -> bool {
        bool::from(*self)
    }
}

impl From<bool> for Boolean {
    fn from(boolean: bool) -> Self {
        let byte = u8::from(boolean);
        let block = MemoryBlock::from([byte]);
        Self { block }
    }
}

impl From<MemoryBlock<1>> for Boolean {
    fn from(block: MemoryBlock<1>) -> Self {
        Self { block }
    }
}

impl From<Boolean> for bool {
    fn from(boolean: Boolean) -> Self {
        let empty_block = MemoryBlock::default();
        boolean.block != empty_block
    }
}

impl fmt::Display for Boolean {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.boolean())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boolean_is_true_where_its_byte_is_not_zero() {
        let blocks = [[0], [1], [2]].map(MemoryBlock::from);

        let booleans = blocks.map(Boolean::from);

        assert_eq!(booleans.map(bool::from), [false, true, true]);
    }

    #[test]
    fn a_boolean_yields_the_value_it_is_made_from() {
        let values = [true, false];

        let booleans = values.map(Boolean::from);

        assert_eq!(booleans.map(|boolean| boolean.boolean()), values);
    }

    #[test]
    fn a_boolean_reads_and_serializes_as_its_value() {
        let boolean = Boolean::from(true);

        let json = serde_json::to_string(&boolean).unwrap();

        let boolean_copy: Boolean = serde_json::from_str(&json).unwrap();
        assert_eq!(json, "true");
        assert_eq!(boolean.to_string(), json);
        assert_eq!(boolean_copy, boolean);
    }

    #[test]
    fn two_booleans_are_equal_where_both_are_true() {
        let bytes = [[1], [2]].map(MemoryBlock::from);

        let booleans = bytes.map(Boolean::from);

        assert_eq!(booleans[0], booleans[1]);
    }

    #[test]
    fn a_boolean_of_the_memory_has_a_fixed_layout() {
        let expectation = [1, 1];

        let layout = [size_of::<Boolean>(), align_of::<Boolean>()];

        assert_eq!(layout, expectation);
    }
}
