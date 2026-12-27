use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct MemoryBlock<const SIZE: usize> {
    bytes: [u8; SIZE],
}

impl<const SIZE: usize> Layer for MemoryBlock<SIZE> {
    type Layer = DomainLayer;
}

impl<const SIZE: usize> ValueObject for MemoryBlock<SIZE> {}

impl<const SIZE: usize> Default for MemoryBlock<SIZE> {
    fn default() -> Self {
        let bytes = [0; SIZE];
        Self { bytes }
    }
}

impl<const SIZE: usize> From<[u8; SIZE]> for MemoryBlock<SIZE> {
    fn from(bytes: [u8; SIZE]) -> Self {
        Self { bytes }
    }
}

impl<const SIZE: usize> From<&[u8; SIZE]> for MemoryBlock<SIZE> {
    fn from(bytes: &[u8; SIZE]) -> Self {
        Self::from(*bytes)
    }
}

impl<const SIZE: usize> From<&str> for MemoryBlock<SIZE> {
    fn from(text: &str) -> Self {
        let mut bytes = [0; SIZE];
        for (byte, text_byte) in bytes.iter_mut().zip(text.bytes()) {
            *byte = text_byte;
        }
        Self { bytes }
    }
}

impl<const SIZE: usize> From<MemoryBlock<SIZE>> for [u8; SIZE] {
    fn from(block: MemoryBlock<SIZE>) -> Self {
        block.bytes
    }
}

impl<const SIZE: usize> AsRef<[u8]> for MemoryBlock<SIZE> {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl<const SIZE: usize> fmt::Display for MemoryBlock<SIZE> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text_bytes = self.bytes.split(|byte| *byte == 0).next();
        let text = text_bytes.map(String::from_utf8_lossy);
        formatter.write_str(&text.unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_contains_the_bytes_of_its_array() {
        let bytes = [1, 2, 3, 4];

        let block = MemoryBlock::from(&bytes);

        assert_eq!(block.as_ref(), &bytes);
        assert_eq!(<[u8; 4]>::from(block), bytes);
    }

    #[test]
    fn a_new_block_is_zero() {
        let block: MemoryBlock<4> = MemoryBlock::default();

        let bytes = <[u8; 4]>::from(block);

        assert_eq!(bytes, [0; 4]);
    }

    #[test]
    fn a_block_reads_as_its_text_up_to_a_zero() {
        let blocks = [*b"ab\0d", *b"abcd", [0; 4]].map(MemoryBlock::from);

        let texts = blocks.map(|block| block.to_string());

        assert_eq!(texts, ["ab", "abcd", ""]);
    }

    #[test]
    fn a_text_is_cut_to_the_size_of_its_block() {
        let texts = ["hero", "heroes", "he"];

        let blocks = texts.map(MemoryBlock::<4>::from);

        let expectation = [*b"hero", *b"hero", *b"he\0\0"].map(MemoryBlock::from);
        assert_eq!(blocks, expectation);
    }

    #[test]
    fn a_byte_outside_the_encoding_reads_as_the_replacement_character() {
        let block = MemoryBlock::from([b'a', 0xFF, b'b']);

        let text = block.to_string();

        assert_eq!(text, "a\u{FFFD}b");
    }

    #[test]
    fn a_block_of_the_memory_has_a_fixed_layout() {
        let expectation = [36, 1];

        let layout = [size_of::<MemoryBlock<36>>(), align_of::<MemoryBlock<36>>()];

        assert_eq!(layout, expectation);
    }
}
