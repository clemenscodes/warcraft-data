use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::row_cells::RowCells;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::unit::editor::{
    EditorPresence, EditorVisibility,
};
use extraction_core_record::objects::object::definition::unit::{UnitMode, UnitSpecialty};
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

const AFFIRMATIONS: [&str; 3] = ["1", "true", "yes"];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UnitVisibility {
    pub mode: UnitMode,
    pub editor_presence: EditorPresence,
    pub editor_visibility: EditorVisibility,
    pub specialty: UnitSpecialty,
}

impl Layer for UnitVisibility {
    type Layer = DomainLayer;
}

impl ValueObject for UnitVisibility {}

impl From<&RowView<'_>> for UnitVisibility {
    fn from(row_view: &RowView<'_>) -> Self {
        let [has_campaign, has_presence, has_concealment, has_specialty] = [
            "campaign",
            "inEditor",
            "hiddenInEditor",
            "special",
        ]
        .map(|column_name| {
            let lowercase_cell = row_view.trim_cell(column_name).to_ascii_lowercase();
            AFFIRMATIONS.contains(&lowercase_cell.as_str())
        });
        Self {
            mode: if has_campaign {
                UnitMode::Campaign
            } else {
                UnitMode::Melee
            },
            editor_presence: EditorPresence::from(has_presence),
            editor_visibility: EditorVisibility::from(!has_concealment),
            specialty: UnitSpecialty::from(has_specialty),
        }
    }
}

impl Entry for UnitVisibility {
    fn merge_entry(self, _: Self) -> Self {
        self
    }
}

impl Rule for Entries<UnitVisibility> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name().ends_with("unitui.slk")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        table
            .view_rows()
            .map(|row_view| {
                let identity_text = String::from(row_view.trim_cell("unitUIID"));
                (identity_text, UnitVisibility::from(&row_view))
            })
            .filter(|(identity_text, _)| !identity_text.is_empty())
            .collect()
    }

    fn merge_file(self, supplement: Self) -> Self {
        self.merge_entries(supplement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_cells::tests::fixture::table_text_factory;
    use crate::source_file::tests::fixture::source_file_factory;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/unitui.slk";

        pub(super) fn visibilities_factory(rows: &[&[&str]]) -> Entries<UnitVisibility> {
            let columns = [
                "unitUIID",
                "campaign",
                "inEditor",
                "hiddenInEditor",
                "special",
            ];
            let text = table_text_factory(&columns, rows);
            let source_file = source_file_factory(PATH, &text);
            Entries::parse_file(&source_file)
        }
    }

    #[test]
    fn a_base_file_alone_states_the_visibility_of_units() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:_balance/custom_v1.w3mod:units/unitui.slk",
            "war3.w3mod:units/unitdata.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<UnitVisibility>::recognizes_path);

        assert_eq!(flags, [true, false, false]);
    }

    #[test]
    fn a_cell_with_an_affirmation_is_a_flag() {
        let rows: [&[&str]; 3] = [
            &["hpea", "0", "1", "-", ""],
            &["nzin", "TRUE", "_", "yes", " 1 "],
            &["", "1", "1", "1", "1"],
        ];

        let visibilities = fixture::visibilities_factory(&rows);

        let expectation = UnitVisibility {
            mode: UnitMode::Melee,
            editor_presence: EditorPresence::Presence,
            editor_visibility: EditorVisibility::Visibility,
            specialty: UnitSpecialty::Standard,
        };
        let mode_expectation = UnitVisibility {
            mode: UnitMode::Campaign,
            editor_presence: EditorPresence::Absence,
            editor_visibility: EditorVisibility::Concealment,
            specialty: UnitSpecialty::Specialty,
        };
        assert_eq!(visibilities.maybe_entry("hpea"), Some(&expectation));
        assert_eq!(visibilities.maybe_entry("nzin"), Some(&mode_expectation));
        assert_eq!(visibilities.entry_count(), 2);
    }

    #[test]
    fn the_visibility_of_the_first_file_wins() {
        let visibilities = fixture::visibilities_factory(&[&["hpea", "0"]]);
        let supplement = fixture::visibilities_factory(&[&["hpea", "1"]]);

        let result = visibilities.clone().merge_file(supplement);

        assert_eq!(result, visibilities);
    }
}
