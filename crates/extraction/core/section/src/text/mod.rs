mod header_syntax;
mod line;
mod outline;
mod source;

use crate::Section;
use crate::assignments::Assignments;
use crate::assignments::assignment::Assignment;
use alloc::vec::Vec;
use core::slice;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use line::Line;
use outline::Outline;

pub use header_syntax::HeaderSyntax;
pub use source::SourceText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionedText {
    preamble: Assignments,
    sections: Vec<Section>,
}

impl Layer for SectionedText {
    type Layer = DomainLayer;
}

impl ValueObject for SectionedText {}

impl SectionedText {
    pub fn preamble(&self) -> &Assignments {
        &self.preamble
    }

    pub fn sections(&self) -> slice::Iter<'_, Section> {
        self.sections.iter()
    }

    pub fn chain_assignments(&self) -> impl Iterator<Item = &Assignment> {
        let section_assignments = self.sections().flat_map(Section::assignments);
        (&self.preamble).into_iter().chain(section_assignments)
    }

    pub fn join_preamble(self) -> Self {
        let Self { preamble, sections } = self;
        let mut section_sequence = sections.into_iter();
        match section_sequence.next() {
            Some(section) => {
                let joined_section = section.prepend_assignments(preamble);
                let sections = [joined_section]
                    .into_iter()
                    .chain(section_sequence)
                    .collect();
                let preamble = Assignments::default();
                Self { preamble, sections }
            }
            None => {
                let sections = Vec::new();
                Self { preamble, sections }
            }
        }
    }
}

impl From<(&SourceText, HeaderSyntax)> for SectionedText {
    fn from((source_text, header_syntax): (&SourceText, HeaderSyntax)) -> Self {
        source_text
            .text()
            .lines()
            .map(|line_text| Line::from((line_text, header_syntax)))
            .fold(Outline::default(), Outline::append_line)
            .into()
    }
}

impl<'text> IntoIterator for &'text SectionedText {
    type Item = &'text Section;
    type IntoIter = slice::Iter<'text, Section>;

    fn into_iter(self) -> Self::IntoIter {
        self.sections()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assignments::assignment::value::Value;
    use alloc::vec;

    mod fixture {
        use super::*;

        pub(super) fn sectioned_text_factory(
            text: &str,
            header_syntax: HeaderSyntax,
        ) -> SectionedText {
            let source_text = SourceText::from(text);
            SectionedText::from((&source_text, header_syntax))
        }
    }

    mod helper {
        use super::*;

        pub(super) fn list_identity_texts(sectioned_text: &SectionedText) -> Vec<&str> {
            sectioned_text
                .into_iter()
                .map(|section| section.identity().text())
                .collect()
        }

        pub(super) fn list_value_texts(sectioned_text: &SectionedText) -> Vec<Vec<&str>> {
            sectioned_text
                .sections()
                .map(|section| {
                    section
                        .assignments()
                        .into_iter()
                        .map(|assignment| assignment.value().text())
                        .collect()
                })
                .collect()
        }
    }

    #[test]
    fn a_text_contains_its_sections_in_their_order_with_every_repetition() {
        let text = "[b]\nArt=1\n\n[a]\n; Art=2\nArt=3\nArt\n[b]\nArt=4\n";

        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let identity_texts = helper::list_identity_texts(&sectioned_text);
        let value_texts = helper::list_value_texts(&sectioned_text);
        assert_eq!(identity_texts, ["b", "a", "b"]);
        assert_eq!(value_texts, [["1"], ["3"], ["4"]]);
    }

    #[test]
    fn the_preamble_contains_the_assignments_before_the_first_section() {
        let text = "Art=1\n[a]\nArt=2\n";

        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let value = sectioned_text.preamble().maybe_last_value("Art");
        let value_texts = helper::list_value_texts(&sectioned_text);
        assert_eq!(value, Some(&Value::from("1")));
        assert_eq!(value_texts, [["2"]]);
    }

    #[test]
    fn a_joined_preamble_belongs_to_the_first_section() {
        let text = "Art=1\n[a]\nArt=2\n[b]\nArt=3\n";
        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let result = sectioned_text.join_preamble();

        let value_texts = helper::list_value_texts(&result);
        assert_eq!(result.preamble(), &Assignments::default());
        assert_eq!(value_texts, [vec!["1", "2"], vec!["3"]]);
    }

    #[test]
    fn a_joined_preamble_without_a_section_stays_the_preamble() {
        let text = "Art=1\n";
        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let result = sectioned_text.clone().join_preamble();

        assert_eq!(result, sectioned_text);
    }

    #[test]
    fn the_assignments_of_a_text_are_those_of_its_preamble_and_of_every_section() {
        let text = "Art=1\n[a]\nArt=2\n[b]\nArt=3\n";
        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let value_texts: Vec<&str> = sectioned_text
            .chain_assignments()
            .map(|assignment| assignment.value().text())
            .collect();

        assert_eq!(value_texts, ["1", "2", "3"]);
    }

    #[test]
    fn a_section_has_the_last_remark_before_its_header() {
        let text = "// first\n// second\n//////\n//\n[a]\nArt=1\n[b]\n// third\nArt=2\n[c]\n";

        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let remark_texts: Vec<Option<&str>> = sectioned_text
            .sections()
            .map(|section| section.maybe_remark().map(|remark| remark.text()))
            .collect();
        assert_eq!(remark_texts, [Some("second"), None, Some("third")]);
    }

    #[test]
    fn a_header_that_ends_its_line_admits_no_remark_after_its_bracket() {
        let text = "[a]\nArt=1\n[b] remark\nArt=2\n[c\nArt=3\n";

        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::LineEnd);

        let identity_texts = helper::list_identity_texts(&sectioned_text);
        let value_texts = helper::list_value_texts(&sectioned_text);
        assert_eq!(identity_texts, ["a"]);
        assert_eq!(value_texts, [["1", "2", "3"]]);
    }

    #[test]
    fn a_header_that_ends_at_its_bracket_admits_a_remark_after_it() {
        let text = "[a]\nArt=1\n[b] remark\nArt=2\n[c\nArt=3\n";

        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::ClosingBracket);

        let identity_texts = helper::list_identity_texts(&sectioned_text);
        let value_texts = helper::list_value_texts(&sectioned_text);
        assert_eq!(identity_texts, ["a", "b"]);
        assert_eq!(value_texts, [vec!["1"], vec!["2", "3"]]);
    }

    #[test]
    fn an_opening_bracket_alone_ends_the_section_before_it() {
        let text = "[a]\nArt=1\n[b] remark\nArt=2\n[c\nArt=3\n[d]\nArt=4\n";

        let sectioned_text = fixture::sectioned_text_factory(text, HeaderSyntax::OpeningBracket);

        let identity_texts = helper::list_identity_texts(&sectioned_text);
        let value_texts = helper::list_value_texts(&sectioned_text);
        assert_eq!(identity_texts, ["a", "b", "d"]);
        assert_eq!(value_texts, [["1"], ["2"], ["4"]]);
    }
}
