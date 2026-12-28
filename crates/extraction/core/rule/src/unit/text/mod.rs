use crate::archive_path::ArchivePath;
use crate::entries::Entries;
use crate::object::group::ObjectGroup;
use crate::object::group::entries::entry::GroupEntry;
use crate::section_values::SectionValues;
use alloc::format;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_section::Section;
use extraction_core_section::text::{HeaderSyntax, SectionedText, SourceText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitText {
    pub name: String,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
}

impl Layer for UnitText {
    type Layer = DomainLayer;
}

impl ValueObject for UnitText {}

impl From<&Section> for UnitText {
    fn from(section: &Section) -> Self {
        let name = section.maybe_first_quotation("name").unwrap_or_default();
        Self {
            name,
            tip: section.maybe_first_quotation("tip"),
            ubertip: section.maybe_first_quotation("ubertip"),
        }
    }
}

impl GroupEntry for UnitText {
    fn recognizes_group(path: &ArchivePath, group: ObjectGroup) -> bool {
        let file_prefix = group.file_prefix();
        let file_name = match group {
            ObjectGroup::Race { .. } | ObjectGroup::Campaign => {
                format!("{file_prefix}unitstrings.txt")
            }
            ObjectGroup::Item | ObjectGroup::Commons => format!("{file_prefix}strings.txt"),
        };
        path.is_english_file() && path.file_name() == file_name
    }

    fn parse_entries(source_text: &SourceText) -> Entries<Self> {
        SectionedText::from((source_text, HeaderSyntax::LineEnd))
            .sections()
            .map(|section| {
                let identity_text = String::from(section.identity().text());
                (identity_text, Self::from(section))
            })
            .filter(|(_, unit_text)| {
                let Self { name, tip, ubertip } = unit_text;
                !name.trim().is_empty() || tip.is_some() || ubertip.is_some()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    mod fixture {
        use super::*;

        pub(super) fn unit_texts_factory(text: &str) -> Entries<UnitText> {
            let source_text = SourceText::from(text);
            UnitText::parse_entries(&source_text)
        }
    }

    #[test]
    fn a_file_belongs_to_the_group_of_its_prefix_alone() {
        let groups = ObjectGroup::GROUPS;
        let paths = [
            "humanunit",
            "nightelfunit",
            "orcunit",
            "undeadunit",
            "neutralunit",
            "item",
            "campaignunit",
            "common",
        ]
        .map(|prefix| format!("x/enus.w3mod:units/{prefix}strings.txt"))
        .map(|text| ArchivePath::from(text.as_str()));

        let group_lists = paths.each_ref().map(|path| {
            let file_groups = groups
                .into_iter()
                .filter(|group| UnitText::recognizes_group(path, *group));
            Vec::from_iter(file_groups)
        });

        let expectation = groups.map(|group| vec![group]);
        assert_eq!(group_lists, expectation);
    }

    #[test]
    fn a_section_states_the_texts_of_a_unit() {
        let text = "[hpea]\nName=Peasant\nTip=Train Peasant\nUbertip=Works.\n[htow]\n\
                    Name=Town Hall\n";

        let unit_texts = fixture::unit_texts_factory(text);

        let expectation = UnitText {
            name: String::from("Peasant"),
            tip: Some(String::from("Train Peasant")),
            ubertip: Some(String::from("Works.")),
        };
        let name_expectation = UnitText {
            name: String::from("Town Hall"),
            ..UnitText::default()
        };
        assert_eq!(unit_texts.maybe_entry("hpea"), Some(&expectation));
        assert_eq!(unit_texts.maybe_entry("htow"), Some(&name_expectation));
    }

    #[test]
    fn a_unit_without_a_name_has_an_entry_for_its_tooltip_alone() {
        let text = "[hpea]\nTip=Train Peasant\n[htow]\nUbertip=Hall\n[hhou]\nName=\n";

        let unit_texts = fixture::unit_texts_factory(text);

        let expectation = UnitText {
            tip: Some(String::from("Train Peasant")),
            ..UnitText::default()
        };
        assert_eq!(unit_texts.maybe_entry("hpea"), Some(&expectation));
        assert_eq!(unit_texts.entry_count(), 2);
    }
}
