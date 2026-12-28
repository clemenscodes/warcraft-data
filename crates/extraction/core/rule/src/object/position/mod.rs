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

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ButtonPositions {
    pub position: Option<Coordinate>,
    pub research_position: Option<Coordinate>,
}

impl Layer for ButtonPositions {
    type Layer = DomainLayer;
}

impl ValueObject for ButtonPositions {}

impl From<&Section> for ButtonPositions {
    fn from(section: &Section) -> Self {
        Self {
            position: section.maybe_first_position("buttonpos"),
            research_position: section.maybe_first_position("researchbuttonpos"),
        }
    }
}

impl Entry for ButtonPositions {
    fn merge_entry(self, supplement: Self) -> Self {
        Self {
            position: self.position.or(supplement.position),
            research_position: self.research_position.or(supplement.research_position),
        }
    }
}

impl Rule for Entries<ButtonPositions> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_name = path.file_name().to_ascii_lowercase();
        path.is_base_file()
            && (lowercase_name == "itemfunc.txt"
                || lowercase_name.ends_with("unitfunc.txt")
                || lowercase_name.ends_with("upgradefunc.txt"))
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        SectionedText::from((text, HeaderSyntax::LineEnd))
            .sections()
            .map(|section| {
                let identity_text = String::from(section.identity().text());
                (identity_text, ButtonPositions::from(section))
            })
            .filter(|(_, positions)| *positions != ButtonPositions::default())
            .fold(Self::default(), |entries, (identity_text, positions)| {
                entries.merge_entry(identity_text, positions)
            })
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

        pub(super) fn positions_factory(text: &str) -> Entries<ButtonPositions> {
            let source_file = source_file_factory("war3.w3mod:units/orcunitfunc.txt", text);
            Entries::parse_file(&source_file)
        }
    }

    #[test]
    fn the_base_files_of_units_items_and_upgrades_state_positions() {
        let paths = [
            "war3.w3mod:units/OrcUnitFunc.txt",
            "war3.w3mod:units/ItemFunc.txt",
            "war3.w3mod:units/orcupgradefunc.txt",
            "war3.w3mod:units/orcabilityfunc.txt",
            "x/enus.w3mod:units/orcunitfunc.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<ButtonPositions>::recognizes_path);

        assert_eq!(flags, [true, true, true, false, false]);
    }

    #[test]
    fn the_first_position_of_an_identity_wins_across_its_sections() {
        let text = "[ogru]\nButtonpos=0,-11\nButtonpos=0,2\nButtonpos=1,1\n[ohun]\nTip=Hunter\n\
                    [ogru]\nButtonpos=3,2\nResearchbuttonpos=1,0\n";

        let positions = fixture::positions_factory(text);

        let expectation = ButtonPositions {
            position: "0,2".parse().ok(),
            research_position: "1,0".parse().ok(),
        };
        assert_eq!(positions.maybe_entry("ogru"), Some(&expectation));
        assert_eq!(positions.entry_count(), 1);
    }

    #[test]
    fn a_supplement_adds_the_positions_an_object_lacks() {
        let positions = fixture::positions_factory("[ogru]\nButtonpos=0,2\n");
        let supplement = fixture::positions_factory(
            "[ogru]\nButtonpos=1,1\nResearchbuttonpos=1,0\n",
        );

        let result = positions.merge_file(supplement);

        let expectation = ButtonPositions {
            position: "0,2".parse().ok(),
            research_position: "1,0".parse().ok(),
        };
        assert_eq!(result.maybe_entry("ogru"), Some(&expectation));
    }
}
