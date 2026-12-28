mod placeholder;
mod space;

use crate::level_marker::LevellessText;
use crate::line::TextLines;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use placeholder::SubstitutedText;
use space::CompactText;

const LINE_MARKER: &str = "|n";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Description {
    text: String,
}

impl Layer for Description {
    type Layer = DomainLayer;
}

impl ValueObject for Description {}

impl Description {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for Description {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl From<&str> for Description {
    fn from(text: &str) -> Self {
        Self::from(String::from(text))
    }
}

impl fmt::Display for Description {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

impl From<&Description> for TextLines {
    fn from(description: &Description) -> Self {
        let line_text = description.text.replace(LINE_MARKER, "\n");
        let substituted_text = SubstitutedText::from(line_text.as_str());
        let lines = substituted_text.text().lines().map(|line| {
            let levelless_text = LevellessText::from(line);
            let compact_text = CompactText::from(levelless_text.text());
            String::from(compact_text)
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
    fn a_description_reads_as_its_text() {
        let text = "Deals <AHtb,DataA1> damage.";

        let description = Description::from(text);

        assert_eq!(description.text(), text);
        assert_eq!(description.to_string(), text);
    }

    #[test]
    fn a_description_yields_its_lines_without_markup() {
        let description = Description::from(
            "Deals  <AHtb,DataA1> damage.|n|n [Level 1] Stuns.\n[Level 2] Stuns.",
        );

        let text_lines = TextLines::from(&description);

        assert_eq!(Vec::from_iter(text_lines), ["Deals ? damage.", "Stuns."]);
    }
}
