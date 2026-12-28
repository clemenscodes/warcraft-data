use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::section_values::SectionValues;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_section::Section;
use extraction_core_section::assignments::assignment::value::Value;
use extraction_core_section::assignments::assignment::value::list::ValueList;
use extraction_core_section::text::{HeaderSyntax, SectionedText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectText {
    pub tips: ValueList,
    pub ubertips: ValueList,
    pub research_ubertips: ValueList,
    pub off_tip: Option<String>,
    pub off_ubertip: Option<String>,
}

impl Layer for ObjectText {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectText {}

impl ObjectText {
    fn parse_list(section: &Section, key_text: &str) -> ValueList {
        section
            .filter_values(&[key_text])
            .map(Value::parse_list)
            .find(|list| list.text_count() > 0)
            .unwrap_or_default()
    }

    fn select_list(list: ValueList, supplement: ValueList) -> ValueList {
        if list.text_count() > 0 {
            list
        } else {
            supplement
        }
    }
}

impl From<&Section> for ObjectText {
    fn from(section: &Section) -> Self {
        let off_tips = Self::parse_list(section, "untip");
        let off_ubertips = Self::parse_list(section, "unubertip");
        Self {
            tips: Self::parse_list(section, "tip"),
            ubertips: Self::parse_list(section, "ubertip"),
            research_ubertips: Self::parse_list(section, "researchubertip"),
            off_tip: off_tips.into_iter().next(),
            off_ubertip: off_ubertips.into_iter().next(),
        }
    }
}

impl Entry for ObjectText {
    fn merge_entry(self, supplement: Self) -> Self {
        Self {
            tips: Self::select_list(self.tips, supplement.tips),
            ubertips: Self::select_list(self.ubertips, supplement.ubertips),
            research_ubertips: Self::select_list(
                self.research_ubertips,
                supplement.research_ubertips,
            ),
            off_tip: self.off_tip.or(supplement.off_tip),
            off_ubertip: self.off_ubertip.or(supplement.off_ubertip),
        }
    }
}

impl Rule for Entries<ObjectText> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_name = path.file_name().to_ascii_lowercase();
        path.is_english_file()
            && (["itemstrings.txt", "commandstrings.txt"].contains(&lowercase_name.as_str())
                || lowercase_name.ends_with("abilitystrings.txt")
                || lowercase_name.ends_with("unitstrings.txt")
                || lowercase_name.ends_with("upgradestrings.txt"))
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        SectionedText::from((text, HeaderSyntax::LineEnd))
            .sections()
            .rev()
            .map(|section| {
                let identity_text = String::from(section.identity().text());
                (identity_text, ObjectText::from(section))
            })
            .filter(|(_, object_text)| *object_text != ObjectText::default())
            .collect()
    }

    fn merge_file(self, supplement: Self) -> Self {
        self.merge_entries(supplement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;

    mod fixture {
        use super::*;

        pub(super) fn object_texts_factory(text: &str) -> Entries<ObjectText> {
            let path = "x/enus.w3mod:units/humanabilitystrings.txt";
            let source_file = source_file_factory(path, text);
            Entries::parse_file(&source_file)
        }

        pub(super) fn list_factory(text: &str) -> ValueList {
            Value::from(text).parse_list()
        }
    }

    #[test]
    fn the_english_files_of_every_kind_of_object_state_texts() {
        let paths = [
            "x/enus.w3mod:units/HumanAbilityStrings.txt",
            "x/enus.w3mod:units/humanunitstrings.txt",
            "x/enus.w3mod:units/humanupgradestrings.txt",
            "x/enus.w3mod:units/itemstrings.txt",
            "x/enus.w3mod:units/commandstrings.txt",
            "x/enus.w3mod:units/commonstrings.txt",
            "x/zhcn.w3mod:units/itemstrings.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(Entries::<ObjectText>::recognizes_path);

        assert_eq!(flags, [true, true, true, true, true, false, false]);
    }

    #[test]
    fn the_first_list_with_a_text_wins() {
        let text = r#"[AHbz]
Tip=
Tip="Blizzard, Level 1","Blizzard, Level 2"
Tip=Later
Ubertip="Calls down ice."
Researchubertip="Learns to call down ice."
Untip=
Untip="Stop","Halt"
Unubertip="Stops.""#;

        let object_texts = fixture::object_texts_factory(text);

        let tips = r#""Blizzard, Level 1","Blizzard, Level 2""#;
        let expectation = ObjectText {
            tips: fixture::list_factory(tips),
            ubertips: fixture::list_factory("Calls down ice."),
            research_ubertips: fixture::list_factory("Learns to call down ice."),
            off_tip: Some(String::from("Stop")),
            off_ubertip: Some(String::from("Stops.")),
        };
        assert_eq!(object_texts.maybe_entry("AHbz"), Some(&expectation));
    }

    #[test]
    fn the_first_section_with_a_text_wins() {
        let text = "[AHbz]\nName=Blizzard\n[AHbz]\nTip=First\n[AHbz]\nTip=Second\nUbertip=Second\n";

        let object_texts = fixture::object_texts_factory(text);

        let expectation = ObjectText {
            tips: fixture::list_factory("First"),
            ..ObjectText::default()
        };
        assert_eq!(object_texts.maybe_entry("AHbz"), Some(&expectation));
    }

    #[test]
    fn a_supplement_adds_the_texts_an_object_lacks() {
        let object_texts = fixture::object_texts_factory("[AHbz]\nTip=First\n");
        let supplement = fixture::object_texts_factory("[AHbz]\nTip=Second\nUbertip=Ice\n");

        let result = object_texts.merge_file(supplement);

        let expectation = ObjectText {
            tips: fixture::list_factory("First"),
            ubertips: fixture::list_factory("Ice"),
            ..ObjectText::default()
        };
        assert_eq!(result.maybe_entry("AHbz"), Some(&expectation));
    }
}
