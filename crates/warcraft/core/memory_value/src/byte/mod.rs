use crate::block::MemoryBlock;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(from = "u8", into = "u8")]
pub struct Byte {
    block: MemoryBlock<1>,
}

impl Layer for Byte {
    type Layer = DomainLayer;
}

impl ValueObject for Byte {}

impl Byte {
    pub fn byte(&self) -> u8 {
        u8::from(*self)
    }
}

impl From<u8> for Byte {
    fn from(byte: u8) -> Self {
        Self::from([byte])
    }
}

impl From<[u8; 1]> for Byte {
    fn from(bytes: [u8; 1]) -> Self {
        let block = MemoryBlock::from(bytes);
        Self { block }
    }
}

impl From<MemoryBlock<1>> for Byte {
    fn from(block: MemoryBlock<1>) -> Self {
        Self { block }
    }
}

impl From<Byte> for u8 {
    fn from(byte: Byte) -> Self {
        let bytes = <[u8; 1]>::from(byte.block);
        Self::from_le_bytes(bytes)
    }
}

impl fmt::Display for Byte {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.byte())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_yields_the_value_it_is_made_from() {
        let block = MemoryBlock::from([42]);

        let byte = Byte::from(block);

        assert_eq!(byte.byte(), 42);
        assert_eq!(u8::from(byte), 42);
    }

    #[test]
    fn bytes_compare_as_their_values() {
        let values = [1, 255];

        let bytes = values.map(Byte::from);

        let [byte, greater_byte] = bytes;
        assert!(byte < greater_byte);
        assert_eq!(byte, Byte::from([1]));
    }

    #[test]
    fn a_byte_reads_and_serializes_as_its_value() {
        let byte = Byte::from(42);

        let json = serde_json::to_string(&byte).unwrap();

        let byte_copy: Byte = serde_json::from_str(&json).unwrap();
        assert_eq!(json, "42");
        assert_eq!(byte.to_string(), json);
        assert_eq!(byte_copy, byte);
    }

    #[test]
    fn a_byte_of_the_memory_has_a_fixed_layout() {
        let expectation = [1, 1];

        let layout = [size_of::<Byte>(), align_of::<Byte>()];

        assert_eq!(layout, expectation);
    }
}
