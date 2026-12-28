use crate::text::description::Description;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::slice;
use std::vec;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TextLines {
    content: keybind_core_text::line::TextLines,
}

impl Layer for TextLines {
    type Layer = ApplicationLayer;
}

impl From<&Description> for TextLines {
    fn from(description: &Description) -> Self {
        let content = keybind_core_text::line::TextLines::from(description.content());
        Self { content }
    }
}

impl IntoIterator for TextLines {
    type Item = String;
    type IntoIter = vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.content.into_iter()
    }
}

impl<'line> IntoIterator for &'line TextLines {
    type Item = &'line String;
    type IntoIter = slice::Iter<'line, String>;

    fn into_iter(self) -> Self::IntoIter {
        (&self.content).into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_has_a_line_for_every_marker() {
        let description = Description::from("Heals a unit.|nMana: 65");

        let text_lines = TextLines::from(&description);

        let lines: Vec<&String> = (&text_lines).into_iter().collect();
        assert_eq!(lines, ["Heals a unit.", "Mana: 65"]);
        assert_eq!(
            text_lines.clone().into_iter().collect::<Vec<_>>(),
            ["Heals a unit.", "Mana: 65"]
        );
        assert_eq!(description.text(), "Heals a unit.|nMana: 65");
        assert_eq!(description.to_string(), description.text());
    }
}
