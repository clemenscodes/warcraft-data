use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const SUBSTITUTE: char = '?';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct SubstitutedText {
    text: String,
}

impl Layer for SubstitutedText {
    type Layer = DomainLayer;
}

impl ValueObject for SubstitutedText {}

impl SubstitutedText {
    pub(super) fn text(&self) -> &str {
        &self.text
    }
}

impl From<&str> for SubstitutedText {
    fn from(marked_text: &str) -> Self {
        let mut text = String::with_capacity(marked_text.len());
        let mut depth: usize = 0;
        for character in marked_text.chars() {
            match (character, depth) {
                ('<', _) => depth += 1,
                ('>', 1) => {
                    depth = 0;
                    text.push(SUBSTITUTE);
                }
                (_, 0) => text.push(character),
                ('>', _) => depth -= 1,
                (_, _) => {}
            }
        }
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placeholder_becomes_a_question_mark() {
        let marked_text = "Deals <AHtb,DataA1> and <<AHtb>,Dur1> damage.";

        let substituted_text = SubstitutedText::from(marked_text);

        assert_eq!(substituted_text.text(), "Deals ? and ? damage.");
    }

    #[test]
    fn an_end_without_a_start_stays_and_a_start_without_an_end_cuts_the_text() {
        let marked_text = "1 > 0 <AHtb";

        let substituted_text = SubstitutedText::from(marked_text);

        assert_eq!(substituted_text.text(), "1 > 0 ");
    }
}
