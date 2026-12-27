use crate::entries::{Entries, Entry};
use crate::section_values::SectionValues;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use extraction_core_section::Section;
use extraction_core_section::assignments::assignment::value::Value;
use extraction_core_section::text::{HeaderSyntax, SectionedText, SourceText};
use warcraft_core_hotkey::{SectionHotkeys, SectionHotkeysBlueprint};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct FileHotkeys {
    hotkeys: Entries<SectionHotkeys>,
}

impl Layer for FileHotkeys {
    type Layer = DomainLayer;
}

impl ValueObject for FileHotkeys {}

impl FileHotkeys {
    pub fn hotkeys(&self) -> &Entries<SectionHotkeys> {
        &self.hotkeys
    }

    pub(crate) fn merge_hotkeys(self, supplement: Self) -> Self {
        let hotkeys = self.hotkeys.merge_entries(supplement.hotkeys);
        Self { hotkeys }
    }

    fn maybe_section_hotkeys(section: &Section) -> Option<SectionHotkeys> {
        let [hotkey, off_hotkey, research_hotkey] = ["hotkey", "unhotkey", "researchhotkey"]
            .map(|key_text| section.filter_values(&[key_text]).next_back())
            .map(|value| value.map(Value::strip_remark).map(String::from));
        let has_hotkey = hotkey.is_some() || off_hotkey.is_some() || research_hotkey.is_some();
        has_hotkey.then(|| {
            SectionHotkeys::from(SectionHotkeysBlueprint {
                section: String::from(section.identity().trimmed_text()),
                hotkey,
                off_hotkey,
                research_hotkey,
            })
        })
    }
}

impl Entry for SectionHotkeys {
    fn merge_entry(self, supplement: Self) -> Self {
        let hotkey = supplement.maybe_hotkey().or(self.maybe_hotkey());
        let off_hotkey = supplement.maybe_off_hotkey().or(self.maybe_off_hotkey());
        let research_hotkey = supplement
            .maybe_research_hotkey()
            .or(self.maybe_research_hotkey());
        Self::from(SectionHotkeysBlueprint {
            section: String::from(self.section()),
            hotkey: hotkey.map(String::from),
            off_hotkey: off_hotkey.map(String::from),
            research_hotkey: research_hotkey.map(String::from),
        })
    }
}

impl From<&SourceText> for FileHotkeys {
    fn from(source_text: &SourceText) -> Self {
        let hotkeys = SectionedText::from((source_text, HeaderSyntax::OpeningBracket))
            .sections()
            .flat_map(Self::maybe_section_hotkeys)
            .fold(Entries::default(), |entries, hotkeys| {
                entries.merge_entry(String::from(hotkeys.section()), hotkeys)
            });
        Self { hotkeys }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

        pub(super) fn section_hotkeys_factory(
            section: &str,
            hotkey: Option<&str>,
            off_hotkey: Option<&str>,
            research_hotkey: Option<&str>,
        ) -> SectionHotkeys {
            SectionHotkeys::from(SectionHotkeysBlueprint {
                section: String::from(section),
                hotkey: hotkey.map(String::from),
                off_hotkey: off_hotkey.map(String::from),
                research_hotkey: research_hotkey.map(String::from),
            })
        }

        pub(super) fn file_hotkeys_factory(text: &str) -> FileHotkeys {
            let source_text = SourceText::from(text);
            FileHotkeys::from(&source_text)
        }
    }

    #[test]
    fn a_hotkey_contains_no_remark_and_an_empty_one_remains() {
        let text = "// Hotkey=X\n[ AHbz ] remark\nHotkey=B // Blizzard\nUnhotkey=\n\
                    Researchhotkey=Z\nTip=Blizzard\n[AHab]\nTip=Aura\n";

        let file_hotkeys = fixture::file_hotkeys_factory(text);

        let expectation = fixture::section_hotkeys_factory("AHbz", Some("B"), Some(""), Some("Z"));
        let hotkeys = file_hotkeys.hotkeys();
        assert_eq!(hotkeys.maybe_entry("AHbz"), Some(&expectation));
        assert_eq!(hotkeys.entry_count(), 1);
    }

    #[test]
    fn the_last_value_wins_across_the_sections_of_an_identity() {
        let text = "[AHbz]\nHotkey=B\nHotkey=C\nUnhotkey=U\n[AHbz]\nHotkey=D\nResearchhotkey=R\n";

        let file_hotkeys = fixture::file_hotkeys_factory(text);

        let expectation = fixture::section_hotkeys_factory("AHbz", Some("D"), Some("U"), Some("R"));
        let hotkeys = file_hotkeys.hotkeys();
        assert_eq!(hotkeys.maybe_entry("AHbz"), Some(&expectation));
    }
}
