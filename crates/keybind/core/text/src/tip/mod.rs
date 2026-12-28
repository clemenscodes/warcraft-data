pub mod title;

use crate::level_marker::LevellessText;
use crate::line::TextLines;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Tip {
    text: String,
}

impl Layer for Tip {
    type Layer = DomainLayer;
}

impl ValueObject for Tip {}

impl Tip {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for Tip {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl From<&str> for Tip {
    fn from(text: &str) -> Self {
        Self::from(String::from(text))
    }
}

impl fmt::Display for Tip {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

impl From<&Tip> for TextLines {
    fn from(tip: &Tip) -> Self {
        let segments = tip.text.split(['\n', ',']);
        let lines = segments.map(|segment| {
            let levelless_text = LevellessText::from(segment);
            let segment_text = levelless_text.text().trim_start();
            let line = segment_text
                .trim_end_matches(|character: char| character == '-' || character.is_whitespace());
            String::from(line)
        });
        Self::from_iter(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec::Vec;

    #[test]
    fn a_tip_reads_as_its_text() {
        let text = "Train |cffffcc00F|rootman";

        let tip = Tip::from(text);

        assert_eq!(tip.text(), text);
        assert_eq!(tip.to_string(), text);
    }

    #[test]
    fn a_tip_yields_a_line_for_every_segment_without_its_level() {
        let tip = Tip::from("Storm Bolt - [Level 1], Storm Bolt - [Level 2]\n Bash -, ");

        let text_lines = TextLines::from(&tip);

        assert_eq!(Vec::from_iter(text_lines), ["Storm Bolt", "Bash"]);
    }
}
