use crate::section::field::SectionField;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SectionLine<'text> {
    Header { identity_text: &'text str },
    Field { section_field: SectionField<'text> },
    Remark { text: &'text str },
}

impl Layer for SectionLine<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for SectionLine<'_> {}

impl<'text> From<&'text str> for SectionLine<'text> {
    fn from(line: &'text str) -> Self {
        let text = line.trim();
        let header_text = text
            .strip_prefix('[')
            .and_then(|header_text| header_text.strip_suffix(']'))
            .map(str::trim);
        if let Some(identity_text) = header_text
            && !identity_text.is_empty()
        {
            return Self::Header { identity_text };
        }
        match SectionField::try_from(text) {
            Ok(section_field) => Self::Field { section_field },
            Err(_) => Self::Remark { text },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_in_brackets_is_the_header_of_a_section() {
        let lines = ["[AHhb]", "  [ AHhb ]  "];

        let section_lines = lines.map(SectionLine::from);

        let identity_text = "AHhb";
        assert_eq!(section_lines, [SectionLine::Header { identity_text }; 2]);
    }

    #[test]
    fn a_key_with_a_text_is_a_field() {
        let line = " Hotkey=Q ";

        let section_line = SectionLine::from(line);

        let section_field = SectionField::try_from("Hotkey=Q").unwrap();
        assert_eq!(section_line, SectionLine::Field { section_field });
    }

    #[test]
    fn every_line_without_a_header_or_a_known_key_is_a_remark() {
        let lines = [
            "",
            "// This is a comment",
            "; Also a comment",
            "//Hotkey=Q",
            ";Hotkey=Q",
            "UnknownField=something",
            "GameCommand=1",
            "[]",
            "[AHhb",
        ];

        let section_lines = lines.map(SectionLine::from);

        let expectation = lines.map(|text| SectionLine::Remark { text });
        assert_eq!(section_lines, expectation);
    }
}
