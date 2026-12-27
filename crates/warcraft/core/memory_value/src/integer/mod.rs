use crate::block::MemoryBlock;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt;
use std::num::TryFromIntError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy, Default, Deserialize, Serialize)]
#[serde(from = "u32", into = "u32")]
pub struct Integer {
    block: MemoryBlock<4>,
}

impl Layer for Integer {
    type Layer = DomainLayer;
}

impl ValueObject for Integer {}

impl PartialOrd for Integer {
    fn partial_cmp(&self, integer: &Self) -> Option<Ordering> {
        Some(self.cmp(integer))
    }
}

impl Ord for Integer {
    fn cmp(&self, integer: &Self) -> Ordering {
        self.integer().cmp(&integer.integer())
    }
}

impl Integer {
    pub fn integer(&self) -> u32 {
        u32::from(*self)
    }
}

impl From<u32> for Integer {
    fn from(integer: u32) -> Self {
        let bytes = integer.to_le_bytes();
        Self::from(bytes)
    }
}

impl From<[u8; 4]> for Integer {
    fn from(bytes: [u8; 4]) -> Self {
        let block = MemoryBlock::from(bytes);
        Self { block }
    }
}

impl From<&[u8; 4]> for Integer {
    fn from(bytes: &[u8; 4]) -> Self {
        Self::from(*bytes)
    }
}

impl From<MemoryBlock<4>> for Integer {
    fn from(block: MemoryBlock<4>) -> Self {
        Self { block }
    }
}

impl TryFrom<usize> for Integer {
    type Error = TryFromIntError;

    fn try_from(count: usize) -> Result<Self, Self::Error> {
        u32::try_from(count).map(Self::from)
    }
}

impl From<Integer> for u32 {
    fn from(integer: Integer) -> Self {
        let bytes = <[u8; 4]>::from(integer.block);
        Self::from_le_bytes(bytes)
    }
}

impl fmt::Display for Integer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.integer())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_integer_starts_with_its_least_significant_byte() {
        let bytes = [0x78, 0x56, 0x34, 0x12];

        let integer = Integer::from(&bytes);

        let block = MemoryBlock::from(bytes);
        assert_eq!(integer.integer(), 0x12345678);
        assert_eq!(u32::from(integer), 0x12345678);
        assert_eq!(Integer::from(block), integer);
    }

    #[test]
    fn a_count_becomes_an_integer_where_it_fits() {
        let counts: [usize; 2] = [99, usize::MAX];

        let outcomes = counts.map(Integer::try_from);

        let [integer, error] = outcomes;
        assert_eq!(integer.unwrap().integer(), 99);
        assert!(error.is_err());
    }

    #[test]
    fn integers_compare_as_their_values() {
        let values: [u32; 2] = [1, 1000];

        let integers = values.map(Integer::from);

        assert!(integers[0] < integers[1]);
    }

    #[test]
    fn an_integer_reads_and_serializes_as_its_value() {
        let value: u32 = 12345;
        let integer = Integer::from(value);

        let json = serde_json::to_string(&integer).unwrap();

        let integer_copy: Integer = serde_json::from_str(&json).unwrap();
        assert_eq!(json, "12345");
        assert_eq!(integer.to_string(), json);
        assert_eq!(integer_copy, integer);
    }

    #[test]
    fn an_integer_of_the_memory_has_a_fixed_layout() {
        let expectation = [4, 1];

        let layout = [size_of::<Integer>(), align_of::<Integer>()];

        assert_eq!(layout, expectation);
    }
}
