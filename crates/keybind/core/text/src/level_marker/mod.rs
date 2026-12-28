use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const LEVEL_PREFIX: &str = "[Level ";
const LEVEL_SUFFIX: char = ']';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct LevellessText {
    text: String,
}

impl Layer for LevellessText {
    type Layer = DomainLayer;
}

impl ValueObject for LevellessText {}

impl LevellessText {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}

impl From<&str> for LevellessText {
    fn from(marked_text: &str) -> Self {
        let mut text = String::with_capacity(marked_text.len());
        let mut remainder = marked_text;
        while let Some((front_text, level_text)) = remainder.split_once(LEVEL_PREFIX) {
            text.push_str(front_text);
            let digitless_text = level_text
                .trim_start_matches(|character: char| character.is_ascii_digit());
            let digit_count = level_text.len() - digitless_text.len();
            match digitless_text.strip_prefix(LEVEL_SUFFIX) {
                Some(back_text) if digit_count > 0 => remainder = back_text,
                Some(_) | None => {
                    text.push_str(LEVEL_PREFIX);
                    remainder = level_text;
                }
            }
        }
        text.push_str(remainder);
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_loses_every_level_marker() {
        let marked_text = "Storm Bolt [Level 1], Storm Bolt [Level 12]!";

        let levelless_text = LevellessText::from(marked_text);

        assert_eq!(levelless_text.text(), "Storm Bolt , Storm Bolt !");
    }

    #[test]
    fn a_marker_without_a_decimal_level_stays_in_the_text() {
        let marked_text = "[Level ] [Level %d] [Level 1x] [Level 2] [Level 3";

        let levelless_text = LevellessText::from(marked_text);

        let expectation = "[Level ] [Level %d] [Level 1x]  [Level 3";
        assert_eq!(levelless_text.text(), expectation);
    }
}
