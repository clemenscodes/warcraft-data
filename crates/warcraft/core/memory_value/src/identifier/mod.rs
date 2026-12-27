pub mod presence;

use crate::block::MemoryBlock;
use crate::quotation::Quotation;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use presence::IdentifierPresence;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(from = "String", into = "String")]
pub struct Identifier {
    block: MemoryBlock<4>,
}

impl Layer for Identifier {
    type Layer = DomainLayer;
}

impl ValueObject for Identifier {}

impl domain_driven_design_core::identifier::Identifier for Identifier {}

impl Identifier {
    pub fn text(&self) -> String {
        String::from(*self)
    }

    pub fn presence(&self) -> IdentifierPresence {
        IdentifierPresence::from(self.block)
    }
}

impl From<[u8; 4]> for Identifier {
    fn from(bytes: [u8; 4]) -> Self {
        let block = MemoryBlock::from(bytes);
        Self { block }
    }
}

impl From<MemoryBlock<4>> for Identifier {
    fn from(block: MemoryBlock<4>) -> Self {
        Self { block }
    }
}

impl From<&str> for Identifier {
    fn from(text: &str) -> Self {
        let text_block = MemoryBlock::from(text);
        let text_bytes = <[u8; 4]>::from(text_block);
        let integer = u32::from_be_bytes(text_bytes);
        Self::from(integer.to_le_bytes())
    }
}

impl From<String> for Identifier {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

impl From<Identifier> for String {
    fn from(identifier: Identifier) -> Self {
        let bytes = <[u8; 4]>::from(identifier.block);
        let integer = u32::from_le_bytes(bytes);
        let text_block = MemoryBlock::from(integer.to_be_bytes());
        text_block.to_string()
    }
}

impl fmt::Display for Identifier {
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
    fn an_identifier_yields_the_text_it_is_made_from() {
        let texts = ["hpea", "Amov", "toolong", "ab"];

        let identifiers = texts.map(Identifier::from);

        let identifier_texts = identifiers.map(|identifier| identifier.text());
        assert_eq!(identifier_texts, ["hpea", "Amov", "tool", "ab"]);
    }

    #[test]
    fn an_identifier_is_backwards_in_memory() {
        let block = MemoryBlock::from(*b"aeph");

        let identifier = Identifier::from(block);

        assert_eq!(identifier, Identifier::from("hpea"));
    }

    #[test]
    fn an_identifier_is_absent_where_every_byte_is_zero() {
        let identifiers = [Identifier::from([0; 4]), Identifier::from("Amov")];

        let presences = identifiers.map(|identifier| identifier.presence());

        let expectation = [IdentifierPresence::Absence, IdentifierPresence::Presence];
        assert_eq!(presences, expectation);
    }

    #[test]
    fn identifiers_are_equal_where_their_bytes_are() {
        let texts = ["hpea", "hpea", "hfoo"];

        let identifiers = texts.map(Identifier::from);

        assert_eq!(identifiers[0], identifiers[1]);
        assert_ne!(identifiers[0], identifiers[2]);
    }

    #[test]
    fn an_identifier_reads_and_serializes_as_its_quotation() {
        let identifier = Identifier::from("hpea");

        let json = serde_json::to_string(&identifier).unwrap();

        let identifier_copy: Identifier = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#""hpea""#);
        assert_eq!(identifier.to_string(), json);
        assert_eq!(identifier_copy, identifier);
    }

    #[test]
    fn an_identifier_contains_its_bytes_in_the_order_of_the_memory() {
        let bytes = *b"aeph";

        let identifiers = [Identifier::from("hpea"), Identifier::from(bytes)];

        let blocks = identifiers.map(|identifier| identifier.block);
        assert_eq!(blocks, [MemoryBlock::from(bytes); 2]);
    }

    #[test]
    fn an_identifier_of_the_memory_has_a_fixed_layout() {
        let expectation = [4, 1];

        let layout = [size_of::<Identifier>(), align_of::<Identifier>()];

        assert_eq!(layout, expectation);
    }
}
