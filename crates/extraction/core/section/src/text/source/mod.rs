use alloc::string::String;
use core::str;
use core::str::Utf8Error;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const BYTE_ORDER_MARK: char = '\u{FEFF}';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SourceText {
    text: String,
}

impl Layer for SourceText {
    type Layer = DomainLayer;
}

impl ValueObject for SourceText {}

impl SourceText {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn strip_byte_order_mark(self) -> Self {
        let text = self.text();
        let stripped_text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
        Self::from(stripped_text)
    }
}

impl From<&str> for SourceText {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl TryFrom<&[u8]> for SourceText {
    type Error = Utf8Error;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        str::from_utf8(bytes).map(Self::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bytes_of_a_text_are_a_source_text() {
        let bytes = "[hfoo]".as_bytes();

        let source_text = SourceText::try_from(bytes).unwrap();

        assert_eq!(source_text.text(), "[hfoo]");
    }

    #[test]
    fn bytes_that_are_no_text_are_an_error() {
        let bytes: &[u8] = &[0xFF, 0xFE];

        let error = SourceText::try_from(bytes).unwrap_err();

        assert_eq!(error.valid_up_to(), 0);
    }

    #[test]
    fn a_stripped_text_starts_after_its_byte_order_mark() {
        let texts = ["\u{FEFF}[hfoo]", "[hfoo]"];

        let stripped_texts = texts.map(|text| SourceText::from(text).strip_byte_order_mark());

        let expectation = SourceText::from("[hfoo]");
        assert_eq!(stripped_texts, [expectation.clone(), expectation]);
    }
}
