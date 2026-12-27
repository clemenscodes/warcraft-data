use crate::block::MemoryBlock;
use crate::quotation::Quotation;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(from = "String", into = "String")]
pub struct Text<const SIZE: usize> {
    block: MemoryBlock<SIZE>,
}

impl<const SIZE: usize> Layer for Text<SIZE> {
    type Layer = DomainLayer;
}

impl<const SIZE: usize> ValueObject for Text<SIZE> {}

impl<const SIZE: usize> Text<SIZE> {
    pub fn text(&self) -> String {
        String::from(*self)
    }
}

impl<const SIZE: usize> From<MemoryBlock<SIZE>> for Text<SIZE> {
    fn from(block: MemoryBlock<SIZE>) -> Self {
        Self { block }
    }
}

impl<const SIZE: usize> From<[u8; SIZE]> for Text<SIZE> {
    fn from(bytes: [u8; SIZE]) -> Self {
        let block = MemoryBlock::from(bytes);
        Self { block }
    }
}

impl<const SIZE: usize> From<&[u8; SIZE]> for Text<SIZE> {
    fn from(bytes: &[u8; SIZE]) -> Self {
        Self::from(*bytes)
    }
}

impl<const SIZE: usize> From<&str> for Text<SIZE> {
    fn from(text: &str) -> Self {
        let block = MemoryBlock::from(text);
        Self { block }
    }
}

impl<const SIZE: usize> From<String> for Text<SIZE> {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

impl<const SIZE: usize> From<Text<SIZE>> for String {
    fn from(text: Text<SIZE>) -> Self {
        let block_text = text.block.to_string();
        let quoted_text = block_text
            .strip_prefix('"')
            .and_then(|quotation_text| quotation_text.strip_suffix('"'));
        quoted_text.map(Self::from).unwrap_or(block_text)
    }
}

impl<const SIZE: usize> fmt::Display for Text<SIZE> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.text();
        let quotation = Quotation::from(text);
        write!(formatter, "{quotation}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_loses_the_quotes_around_it() {
        let texts = ["hello", r#""quoted""#, r#"""#, r#""open"#].map(Text::<16>::from);

        let quoted_texts = texts.map(|text| text.text());

        assert_eq!(quoted_texts, ["hello", "quoted", r#"""#, r#""open"#]);
    }

    #[test]
    fn a_text_is_cut_to_its_size() {
        let text: Text<4> = Text::from("toolongstring");

        let quoted_text = text.text();

        assert_eq!(quoted_text, "tool");
    }

    #[test]
    fn a_text_is_made_from_its_bytes() {
        let bytes = *b"ab\0d";

        let text = Text::from(&bytes);

        let block = MemoryBlock::from(bytes);
        assert_eq!(text, Text::from(block));
        assert_eq!(text.text(), "ab");
    }

    #[test]
    fn a_text_reads_and_serializes_as_its_quotation() {
        let text: Text<16> = Text::from("line\nline");

        let json = serde_json::to_string(&text).unwrap();

        let text_copy: Text<16> = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#""line\nline""#);
        assert_eq!(text.to_string(), json);
        assert_eq!(text_copy, text);
    }

    #[test]
    fn a_text_of_the_memory_has_a_fixed_layout() {
        let expectation = [36, 1];

        let layout = [size_of::<Text<36>>(), align_of::<Text<36>>()];

        assert_eq!(layout, expectation);
    }
}
