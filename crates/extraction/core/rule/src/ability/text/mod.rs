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
pub struct AbilityText {
    pub name: String,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
}

impl Layer for AbilityText {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityText {}

impl From<&Section> for AbilityText {
    fn from(section: &Section) -> Self {
        let name = section.maybe_first_quotation("name");
        let tip = section.maybe_first_quotation("tip");
        let ubertip = section.maybe_first_quotation("ubertip");
        let research_ubertip = section.maybe_first_quotation("researchubertip");
        match name.filter(|name| !name.trim().is_empty()) {
            Some(name) => Self {
                name,
                tip,
                ubertip,
                research_ubertip,
            },
            None => Self {
                name: tip.unwrap_or_default(),
                tip: None,
                ubertip,
                research_ubertip,
            },
        }
    }
}

impl GroupEntry for AbilityText {
    fn recognizes_group(path: &ArchivePath, group: ObjectGroup) -> bool {
        let file_prefix = group.file_prefix();
        path.is_english_file() && path.file_name() == format!("{file_prefix}abilitystrings.txt")
    }

    fn parse_entries(source_text: &SourceText) -> Entries<Self> {
        SectionedText::from((source_text, HeaderSyntax::LineEnd))
            .sections()
            .map(|section| {
                let identity_text = String::from(section.identity().text());
                (identity_text, Self::from(section))
            })
            .filter(|(_, ability_text)| !ability_text.name.trim().is_empty())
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

        pub(super) fn ability_texts_factory(text: &str) -> Entries<AbilityText> {
            let source_text = SourceText::from(text);
            AbilityText::parse_entries(&source_text)
        }
    }

    #[test]
    fn a_file_belongs_to_the_group_of_its_prefix_alone() {
        let groups = ObjectGroup::GROUPS;
        let paths = [
            "human", "nightelf", "orc", "undead", "neutral", "item", "campaign", "common",
        ]
        .map(|prefix| format!("x/enus.w3mod:units/{prefix}abilitystrings.txt"))
        .map(|text| ArchivePath::from(text.as_str()));

        let group_lists = paths.each_ref().map(|path| {
            let file_groups = groups
                .into_iter()
                .filter(|group| AbilityText::recognizes_group(path, *group));
            Vec::from_iter(file_groups)
        });

        let expectation = groups.map(|group| vec![group]);
        assert_eq!(group_lists, expectation);
    }

    #[test]
    fn a_file_of_another_language_belongs_to_no_group() {
        let path = ArchivePath::from("x/zhcn.w3mod:units/itemabilitystrings.txt");

        let flag = AbilityText::recognizes_group(&path, ObjectGroup::Item);

        assert!(!flag);
    }

    #[test]
    fn the_first_text_of_a_key_wins() {
        let text = r#"[AHhb]
Name=Holy Light
Name=Later
Tip="Holy Light, Level 1","Holy Light, Level 2"
Ubertip="Heals."
Researchubertip="Learns to heal."
[AHav]
Name=Avatar"#;

        let ability_texts = fixture::ability_texts_factory(text);

        let expectation = AbilityText {
            name: String::from("Holy Light"),
            tip: Some(String::from("Holy Light, Level 1")),
            ubertip: Some(String::from("Heals.")),
            research_ubertip: Some(String::from("Learns to heal.")),
        };
        let name_expectation = AbilityText {
            name: String::from("Avatar"),
            ..AbilityText::default()
        };
        assert_eq!(ability_texts.maybe_entry("AHhb"), Some(&expectation));
        assert_eq!(ability_texts.maybe_entry("AHav"), Some(&name_expectation));
    }

    #[test]
    fn an_ability_without_a_name_is_named_for_its_tip() {
        let text = "[AHhb]\nName= \nTip=Holy Light\nUbertip=Heals.\n";

        let ability_texts = fixture::ability_texts_factory(text);

        let expectation = AbilityText {
            name: String::from("Holy Light"),
            ubertip: Some(String::from("Heals.")),
            ..AbilityText::default()
        };
        assert_eq!(ability_texts.maybe_entry("AHhb"), Some(&expectation));
    }

    #[test]
    fn an_ability_with_neither_a_name_nor_a_tip_has_no_entry() {
        let text = "[AHhb]\nUbertip=Heals.\n[AHav]\nName=\nTip=\n";

        let ability_texts = fixture::ability_texts_factory(text);

        assert_eq!(ability_texts, Entries::default());
    }
}
