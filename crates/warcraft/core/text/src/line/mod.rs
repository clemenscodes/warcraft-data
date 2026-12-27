use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::slice;
use std::vec;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TextLines {
    lines: Vec<String>,
}

impl Layer for TextLines {
    type Layer = DomainLayer;
}

impl ValueObject for TextLines {}

impl FromIterator<String> for TextLines {
    fn from_iter<Lines: IntoIterator<Item = String>>(text_lines: Lines) -> Self {
        let mut lines: Vec<String> = Vec::new();
        for line in text_lines {
            if !line.is_empty() && lines.last() != Some(&line) {
                lines.push(line);
            }
        }
        Self { lines }
    }
}

impl IntoIterator for TextLines {
    type Item = String;
    type IntoIter = vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.lines.into_iter()
    }
}

impl<'line> IntoIterator for &'line TextLines {
    type Item = &'line String;
    type IntoIter = slice::Iter<'line, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.lines.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_lines_and_repeated_neighbors_are_left_out() {
        let lines = ["Q", "", "Q", "W", "Q"].map(String::from);

        let text_lines = TextLines::from_iter(lines);

        assert_eq!(Vec::from_iter(&text_lines), ["Q", "W", "Q"]);
        assert_eq!(Vec::from_iter(text_lines), ["Q", "W", "Q"]);
    }
}
