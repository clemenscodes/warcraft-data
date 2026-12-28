use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const COLOR_DIGIT_COUNT: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct LegibleText {
    text: String,
}

impl Layer for LegibleText {
    type Layer = DomainLayer;
}

impl ValueObject for LegibleText {}

impl LegibleText {
    fn strip_codes(text: String) -> String {
        let stripped_text = Self::strip_outer_codes(&text);
        if stripped_text == text {
            text
        } else {
            Self::strip_codes(stripped_text)
        }
    }

    fn strip_outer_codes(text: &str) -> String {
        let mut output = String::with_capacity(text.len());
        let mut remainder = text;
        while let Some((prefix, suffix)) = remainder.split_once('|') {
            output.push_str(prefix);
            let mut characters = suffix.chars();
            remainder = match characters.next().map(|code| code.to_ascii_lowercase()) {
                Some('n') => {
                    output.push(' ');
                    characters.as_str()
                }
                Some('r') => characters.as_str(),
                Some('c') => Self::strip_color(characters.as_str()),
                Some('|') => {
                    output.push('|');
                    characters.as_str()
                }
                Some(_) | None => {
                    output.push('|');
                    suffix
                }
            };
        }
        output.push_str(remainder);
        output
    }

    fn strip_color(text: &str) -> &str {
        let digit_count = text
            .bytes()
            .take(COLOR_DIGIT_COUNT)
            .take_while(u8::is_ascii_hexdigit)
            .count();
        &text[digit_count..]
    }
}

impl From<String> for LegibleText {
    fn from(text: String) -> Self {
        let stripped_text = Self::strip_codes(text);
        let segments: Vec<&str> = stripped_text.split_whitespace().collect();
        let text = segments.join(" ");
        Self { text }
    }
}

impl From<LegibleText> for String {
    fn from(legible_text: LegibleText) -> Self {
        legible_text.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_legible_text_contains_no_code_of_the_format() {
        let texts = [
            "|cffffcc00Level 1|r - Heals",
            "First|n  Second|N",
            "a||b",
            "a|xb|",
            "|c12",
            "||nend",
        ];

        let legible_texts = texts.map(|text| String::from(LegibleText::from(String::from(text))));

        let expectation = ["Level 1 - Heals", "First Second", "a|b", "a|xb|", "", "end"];
        assert_eq!(legible_texts, expectation);
    }
}
