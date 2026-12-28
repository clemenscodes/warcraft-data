use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::section_values::SectionValues;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::coordinate::Coordinate;
use extraction_core_section::Section;
use extraction_core_section::text::{HeaderSyntax, SectionedText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityButton {
    pub position: Option<Coordinate>,
    pub research_position: Option<Coordinate>,
    pub off_position: Option<Coordinate>,
    pub ubertip: Option<String>,
    pub research_ubertip: Option<String>,
    pub off_ubertip: Option<String>,
    pub off_tip: Option<String>,
    pub off_icon: Option<String>,
    pub requirement: Option<String>,
}

impl Layer for AbilityButton {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityButton {}

impl From<&Section> for AbilityButton {
    fn from(section: &Section) -> Self {
        Self {
            position: section.maybe_first_position("buttonpos"),
            research_position: section.maybe_first_position("researchbuttonpos"),
            off_position: section.maybe_first_position("unbuttonpos"),
            ubertip: section.maybe_first_text(&["ubertip"]),
            research_ubertip: section.maybe_first_text(&["researchubertip"]),
            off_ubertip: section.maybe_first_text(&["unubertip"]),
            off_tip: section.maybe_first_text(&["untip"]),
            off_icon: section.maybe_first_text(&["unart", "unicon"]),
            requirement: section.maybe_first_text(&["requires"]),
        }
    }
}

impl Entry for AbilityButton {
    fn merge_entry(self, supplement: Self) -> Self {
        Self {
            position: self.position.or(supplement.position),
            research_position: self.research_position.or(supplement.research_position),
            off_position: self.off_position.or(supplement.off_position),
            ubertip: self.ubertip.or(supplement.ubertip),
            research_ubertip: self.research_ubertip.or(supplement.research_ubertip),
            off_ubertip: self.off_ubertip.or(supplement.off_ubertip),
            off_tip: self.off_tip.or(supplement.off_tip),
            off_icon: self.off_icon.or(supplement.off_icon),
            requirement: self.requirement.or(supplement.requirement),
        }
    }
}

impl Rule for Entries<AbilityButton> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name().ends_with("abilityfunc.txt")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        SectionedText::from((text, HeaderSyntax::LineEnd))
            .sections()
            .map(|section| {
                let identity_text = String::from(section.identity().trimmed_text());
                (identity_text, AbilityButton::from(section))
            })
            .filter(|(identity_text, button)| {
                !identity_text.is_empty() && *button != AbilityButton::default()
            })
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

        pub(super) const PATH: &str = "war3.w3mod:units/neutralabilityfunc.txt";

        pub(super) fn buttons_factory(text: &str) -> Entries<AbilityButton> {
            let source_file = source_file_factory(PATH, text);
            Entries::parse_file(&source_file)
        }

        pub(super) fn button_factory() -> AbilityButton {
            AbilityButton {
                position: "0,2".parse().ok(),
                research_position: "1,0".parse().ok(),
                off_position: "2,1".parse().ok(),
                ubertip: Some(String::from("Slows.")),
                research_ubertip: Some(String::from("Learns.")),
                off_ubertip: Some(String::from("Stops.")),
                off_tip: Some(String::from("Stop")),
                off_icon: Some(String::from("off.blp")),
                requirement: Some(String::from("Rhpt")),
            }
        }
    }

    #[test]
    fn a_base_file_alone_states_the_buttons_of_abilities() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:_balance/custom_v1.w3mod:units/neutralabilityfunc.txt",
            "war3.w3mod:units/neutralunitfunc.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<AbilityButton>::recognizes_path);

        assert_eq!(flags, [true, false, false]);
    }

    #[test]
    fn a_section_states_every_part_of_a_button() {
        let text = "[ Aslo ]\nButtonpos=0,2\nResearchbuttonpos=1,0\nUnbuttonpos=2,1\n\
                    Ubertip=Slows.\nResearchubertip=Learns.\nUnubertip=Stops.\nUntip=Stop\n\
                    Unicon=off.blp\nRequires=Rhpt\n";

        let buttons = fixture::buttons_factory(text);

        let expectation = fixture::button_factory();
        assert_eq!(buttons.maybe_entry("Aslo"), Some(&expectation));
    }

    #[test]
    fn the_first_value_with_a_result_wins() {
        let text = "[Aslo]\nButtonpos=0,-11\nButtonpos=0,2\nButtonpos=1,1\nUbertip=\n\
                    Ubertip=Slows.\nUbertip=Later.\n";

        let buttons = fixture::buttons_factory(text);

        let expectation = AbilityButton {
            position: "0,2".parse().ok(),
            ubertip: Some(String::from("Slows.")),
            ..AbilityButton::default()
        };
        assert_eq!(buttons.maybe_entry("Aslo"), Some(&expectation));
    }

    #[test]
    fn a_section_without_a_button_or_without_an_identity_has_no_entry() {
        let text = "[AT1a]\nButtonpos=0,-11\n[ ]\nButtonpos=0,2\n";

        let buttons = fixture::buttons_factory(text);

        assert_eq!(buttons, Entries::default());
    }

    #[test]
    fn a_supplement_adds_what_a_button_lacks() {
        let button = fixture::button_factory();
        let text = "[Aslo]\nButtonpos=3,2\n";
        let buttons = fixture::buttons_factory(text);
        let supplement = Entries::from_iter([(String::from("Aslo"), button.clone())]);

        let result = buttons.merge_file(supplement);

        let expectation = AbilityButton {
            position: "3,2".parse().ok(),
            ..button
        };
        assert_eq!(result.maybe_entry("Aslo"), Some(&expectation));
    }
}
