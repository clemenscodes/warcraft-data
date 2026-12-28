use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct CompactText {
    text: String,
}

impl Layer for CompactText {
    type Layer = DomainLayer;
}

impl ValueObject for CompactText {}

impl From<&str> for CompactText {
    fn from(spacious_text: &str) -> Self {
        let mut segments = Vec::from_iter(spacious_text.split([' ', '\t']));
        segments.retain(|segment| !segment.is_empty());
        let compact_text = segments.join(" ");
        let text = String::from(compact_text.trim());
        Self { text }
    }
}

impl From<CompactText> for String {
    fn from(compact_text: CompactText) -> Self {
        compact_text.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_and_tabulators_between_words_become_a_single_space() {
        let spacious_text = " \tDeals \t 100  damage. ";

        let compact_text = CompactText::from(spacious_text);

        assert_eq!(String::from(compact_text), "Deals 100 damage.");
    }
}
