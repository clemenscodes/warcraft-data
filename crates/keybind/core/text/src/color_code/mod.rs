use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const COLOR_DIGIT_COUNT: usize = 8;
const COLOR_MARKER: char = '|';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ColorlessText {
    text: String,
}

impl Layer for ColorlessText {
    type Layer = DomainLayer;
}

impl ValueObject for ColorlessText {}

impl ColorlessText {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<&str> for ColorlessText {
    fn from(marked_text: &str) -> Self {
        let mut text = String::with_capacity(marked_text.len());
        let mut characters = marked_text.chars();
        while let Some(character) = characters.next() {
            if character != COLOR_MARKER {
                text.push(character);
                continue;
            }
            match characters.next() {
                Some('c' | 'C') => characters.by_ref().take(COLOR_DIGIT_COUNT).for_each(drop),
                Some('r' | 'R') => {}
                Some(marker_character) => {
                    text.push(COLOR_MARKER);
                    text.push(marker_character);
                }
                None => text.push(COLOR_MARKER),
            }
        }
        Self { text }
    }
}

impl fmt::Display for ColorlessText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_text_loses_its_color_codes_in_either_case() {
        let marked_text = "|cffffcc00Q|r |CFFFFCC00W|R";

        let colorless_text = ColorlessText::from(marked_text);

        assert_eq!(colorless_text.text(), "Q W");
        assert_eq!(colorless_text.to_string(), "Q W");
    }

    #[test]
    fn a_marker_that_starts_no_color_code_stays_in_the_text() {
        let marked_text = "line|nline|";

        let colorless_text = ColorlessText::from(marked_text);

        assert_eq!(colorless_text.text(), "line|nline|");
    }

    #[test]
    fn a_color_code_the_text_ends_in_is_gone() {
        let marked_text = "line|cff";

        let colorless_text = ColorlessText::from(marked_text);

        assert_eq!(colorless_text.text(), "line");
    }
}
