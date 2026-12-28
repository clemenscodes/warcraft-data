use crate::Section;
use crate::assignments::assignment::value::Value;
use crate::assignments::assignment::value::list::ValueList;
use crate::identity::SectionIdentity;
use crate::text::SectionedText;
use alloc::collections::{BTreeMap, btree_map};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionLists {
    lists: BTreeMap<SectionIdentity, ValueList>,
}

impl Layer for SectionLists {
    type Layer = DomainLayer;
}

impl ValueObject for SectionLists {}

impl SectionLists {
    pub fn list_count(&self) -> usize {
        self.lists.len()
    }

    pub fn maybe_list(&self, identity: &SectionIdentity) -> Option<&ValueList> {
        self.lists.get(identity)
    }
}

impl From<(SectionedText, &str)> for SectionLists {
    fn from((sectioned_text, key_text): (SectionedText, &str)) -> Self {
        let lists = sectioned_text
            .join_preamble()
            .sections()
            .map(|section| {
                let list = section.parse_paths(key_text);
                (section.identity().clone(), list)
            })
            .filter(|(_, list)| list.text_count() > 0)
            .collect();
        Self { lists }
    }
}

impl Section {
    fn parse_paths(&self, key_text: &str) -> ValueList {
        self.assignments()
            .maybe_last_value(key_text)
            .map(Value::parse_list)
            .map(ValueList::replace_backslashes)
            .unwrap_or_default()
    }
}

impl IntoIterator for SectionLists {
    type Item = (SectionIdentity, ValueList);
    type IntoIter = btree_map::IntoIter<SectionIdentity, ValueList>;

    fn into_iter(self) -> Self::IntoIter {
        self.lists.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{HeaderSyntax, SourceText};
    use alloc::string::String;
    use alloc::string::ToString;
    use alloc::vec::Vec;

    mod helper {
        use super::*;

        pub(super) fn list_sections(text: &str) -> Vec<(String, Vec<String>)> {
            let source_text = SourceText::from(text);
            let sectioned_text = SectionedText::from((&source_text, HeaderSyntax::LineEnd));
            SectionLists::from((sectioned_text, "Art"))
                .into_iter()
                .map(|(identity, list)| (identity.to_string(), list.into_iter().collect()))
                .collect()
        }

        pub(super) fn section_factory(identity: &str, texts: &[&str]) -> (String, Vec<String>) {
            let texts = texts.iter().copied().map(String::from).collect();
            (String::from(identity), texts)
        }
    }

    #[test]
    fn the_list_of_a_section_is_found_by_its_identity() {
        let source_text = SourceText::from("[foo]\nArt=\"a.blp\",\"b.blp\"\n");
        let sectioned_text = SectionedText::from((&source_text, HeaderSyntax::LineEnd));
        let identity = SectionIdentity::from("foo");
        let value = Value::from("a.blp,b.blp");

        let lists = SectionLists::from((sectioned_text, "Art"));

        let expectation = value.parse_list();
        assert_eq!(lists.list_count(), 1);
        assert_eq!(lists.maybe_list(&identity), Some(&expectation));
    }

    #[test]
    fn a_path_in_a_list_contains_slashes_alone() {
        let text = "[foo]\nArt=\"icons\\custom\\a.blp\"\n";

        let sections = helper::list_sections(text);

        let expectation = helper::section_factory("foo", &["icons/custom/a.blp"]);
        assert_eq!(sections, [expectation]);
    }

    #[test]
    fn every_section_has_a_list_of_its_own() {
        let text = "[alpha]\nArt=\"one.blp\"\n[beta]\nArt=\"two.blp\",\"three.blp\"";

        let sections = helper::list_sections(text);

        let expectation = [
            helper::section_factory("alpha", &["one.blp"]),
            helper::section_factory("beta", &["two.blp", "three.blp"]),
        ];
        assert_eq!(sections, expectation);
    }

    #[test]
    fn a_section_without_the_key_has_no_list() {
        let text = "[foo]\nUnrelated=something\nart=a.blp\n";

        let sections = helper::list_sections(text);

        assert!(sections.is_empty());
    }

    #[test]
    fn a_section_with_an_empty_list_is_left_out() {
        let text = "[foo]\nArt=\n[bar]\nArt=\"filled.blp\"\n[bar]\nArt=\n";

        let sections = helper::list_sections(text);

        let expectation = helper::section_factory("bar", &["filled.blp"]);
        assert_eq!(sections, [expectation]);
    }

    #[test]
    fn the_last_assignment_of_a_section_and_the_last_section_of_an_identity_win() {
        let text = "[foo]\nArt=a.blp\nArt=b.blp\n[bar]\nArt=c.blp\n[bar]\nArt=d.blp\n";

        let sections = helper::list_sections(text);

        let expectation = [
            helper::section_factory("bar", &["d.blp"]),
            helper::section_factory("foo", &["b.blp"]),
        ];
        assert_eq!(sections, expectation);
    }

    #[test]
    fn the_first_section_without_the_key_has_the_list_of_the_preamble() {
        let text = "Art=a.blp\n[foo]\nTip=b\n[bar]\nTip=c\n";

        let sections = helper::list_sections(text);

        let expectation = helper::section_factory("foo", &["a.blp"]);
        assert_eq!(sections, [expectation]);
    }
}
