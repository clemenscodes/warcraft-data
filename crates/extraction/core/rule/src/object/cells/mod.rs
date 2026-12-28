use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::source_file::SourceFile;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

const FILE_NAMES: [&str; 8] = [
    "abilitydata.slk",
    "unitbalance.slk",
    "unitweapons.slk",
    "unitdata.slk",
    "unitabilities.slk",
    "upgradedata.slk",
    "itemdata.slk",
    "abilitybuffdata.slk",
];

const IDENTITY_COLUMNS: [&str; 15] = [
    "alias",
    "abilCode",
    "abilcode",
    "unitID",
    "unitid",
    "unitBalanceID",
    "unitbalanceid",
    "unitWeaponID",
    "unitweaponid",
    "itemID",
    "itemid",
    "upgradeid",
    "code",
    "buffID",
    "buffid",
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectCells {
    cells: BTreeMap<String, String>,
}

impl Layer for ObjectCells {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectCells {}

impl ObjectCells {
    pub fn maybe_cell(&self, column_name: &str) -> Option<&str> {
        let similar_cell = || {
            self.cells
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(column_name))
                .map(|(_, cell)| cell)
        };
        self.cells
            .get(column_name)
            .or_else(similar_cell)
            .map(String::as_str)
    }
}

impl FromIterator<(String, String)> for ObjectCells {
    fn from_iter<Sequence: IntoIterator<Item = (String, String)>>(sequence: Sequence) -> Self {
        let cells = sequence.into_iter().collect();
        Self { cells }
    }
}

impl From<(&Table, &RowView<'_>)> for ObjectCells {
    fn from((table, row_view): (&Table, &RowView<'_>)) -> Self {
        table
            .columns()
            .into_iter()
            .filter(|(_, column_name)| !column_name.is_empty())
            .flat_map(|(column_key, column_name)| {
                let cell = row_view.row().maybe_cell(*column_key).map(str::trim);
                cell.map(|cell| (column_name.clone(), String::from(cell)))
            })
            .filter(|(_, cell)| !cell.is_empty())
            .collect()
    }
}

impl Entry for ObjectCells {
    fn merge_entry(self, supplement: Self) -> Self {
        let mut cells = supplement.cells;
        cells.extend(self.cells);
        Self { cells }
    }
}

impl Rule for Entries<ObjectCells> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_name = path.file_name().to_ascii_lowercase();
        path.is_base_file() && FILE_NAMES.contains(&lowercase_name.as_str())
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        let objects: Vec<(String, ObjectCells)> = table
            .view_rows()
            .flat_map(|row_view| {
                let identity_text = IDENTITY_COLUMNS
                    .into_iter()
                    .flat_map(|column_name| row_view.maybe_cell(column_name))
                    .map(str::trim)
                    .find(|identity_text| !identity_text.is_empty());
                identity_text.map(|identity_text| {
                    let object_cells = ObjectCells::from((&table, &row_view));
                    (String::from(identity_text), object_cells)
                })
            })
            .collect();
        objects
            .into_iter()
            .rev()
            .fold(Self::default(), |entries, (identity_text, object_cells)| {
                entries.merge_entry(identity_text, object_cells)
            })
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

        pub(super) fn objects_factory(columns: &[&str], rows: &[&[&str]]) -> Entries<ObjectCells> {
            let text = table_text_factory(columns, rows);
            let source_file = source_file_factory("war3.w3mod:units/unitdata.slk", &text);
            Entries::parse_file(&source_file)
        }

        pub(super) fn cells_factory(cells: &[(&str, &str)]) -> ObjectCells {
            cells
                .iter()
                .map(|(column_name, cell)| (String::from(*column_name), String::from(*cell)))
                .collect()
        }
    }

    #[test]
    fn the_base_tables_of_objects_state_cells() {
        let paths = [
            "war3.w3mod:units/AbilityData.slk",
            "war3.w3mod:units/unitweapons.slk",
            "war3.w3mod:units/notused_unitdata.slk",
            "war3.w3mod:units/unitui.slk",
            "war3.w3mod:_balance/custom_v1.w3mod:units/unitdata.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<ObjectCells>::recognizes_path);

        assert_eq!(flags, [true, true, false, false, false]);
    }

    #[test]
    fn the_first_column_with_an_identity_names_the_object() {
        let columns = ["code", "alias", "", "race"];
        let rows: [&[&str]; 3] = [
            &["AHbz", " AHb1 ", "surplus", " human "],
            &["Aloc", "", "", "_"],
            &["", " ", "", "orc"],
        ];

        let objects = fixture::objects_factory(&columns, &rows);

        let expectation = fixture::cells_factory(&[
            ("alias", "AHb1"),
            ("code", "AHbz"),
            ("race", "human"),
        ]);
        let code_expectation = fixture::cells_factory(&[("code", "Aloc"), ("race", "_")]);
        assert_eq!(objects.maybe_entry("AHb1"), Some(&expectation));
        assert_eq!(objects.maybe_entry("Aloc"), Some(&code_expectation));
        assert_eq!(objects.entry_count(), 2);
    }

    #[test]
    fn the_last_row_of_a_file_and_the_first_file_win() {
        let columns = ["unitID", "race", "level"];
        let rows: [&[&str]; 2] = [&["hpea", "orc", "1"], &["hpea", "human", ""]];
        let objects = fixture::objects_factory(&columns, &rows);
        let supplement = fixture::objects_factory(
            &["unitID", "race", "prio"],
            &[&["hpea", "undead", "9"]],
        );

        let result = objects.merge_file(supplement);

        let expectation = fixture::cells_factory(&[
            ("level", "1"),
            ("prio", "9"),
            ("race", "human"),
            ("unitID", "hpea"),
        ]);
        assert_eq!(result.maybe_entry("hpea"), Some(&expectation));
    }

    #[test]
    fn a_cell_has_the_exact_column_name_or_else_one_in_any_case() {
        let object_cells = fixture::cells_factory(&[("HP", "1"), ("hp", "2"), ("Level", "3")]);

        let cells = ["hp", "Hp", "level", "race"].map(|name| object_cells.maybe_cell(name));

        assert_eq!(cells, [Some("2"), Some("1"), Some("3"), None]);
    }
}
