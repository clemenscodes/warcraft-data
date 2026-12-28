use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::row_cells::RowCells;
use crate::source_file::SourceFile;
use alloc::collections::BTreeSet;
use alloc::collections::btree_set;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::unit_swap::UnitSwapRecord;
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

const EFFECT_COLUMNS: [&str; 4] = ["effect1", "effect2", "effect3", "effect4"];
const SWAP_EFFECT: &str = "rtma";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitSwaps {
    swaps: BTreeSet<UnitSwapRecord>,
}

impl Layer for UnitSwaps {
    type Layer = DomainLayer;
}

impl ValueObject for UnitSwaps {}

impl UnitSwaps {
    fn maybe_row_swap(row_view: &RowView<'_>) -> Option<UnitSwapRecord> {
        let has_swap_effect = EFFECT_COLUMNS
            .into_iter()
            .any(|column_name| row_view.trim_cell(column_name) == SWAP_EFFECT);
        let units = row_view
            .maybe_unit("code1")
            .zip(row_view.maybe_unit("code2"))
            .filter(|_| has_swap_effect);
        units.map(|(former_unit, replacement_unit)| UnitSwapRecord {
            former_unit,
            replacement_unit,
        })
    }
}

impl Rule for UnitSwaps {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_balance_file() && path.file_name().ends_with("upgradedata.slk")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        let swaps = table
            .view_rows()
            .flat_map(|row_view| Self::maybe_row_swap(&row_view))
            .collect();
        Self { swaps }
    }

    fn merge_file(self, supplement: Self) -> Self {
        let Self { mut swaps } = self;
        swaps.extend(supplement.swaps);
        Self { swaps }
    }
}

impl IntoIterator for UnitSwaps {
    type Item = UnitSwapRecord;
    type IntoIter = btree_set::IntoIter<UnitSwapRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.swaps.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_cells::tests::fixture::table_text_factory;
    use crate::source_file::tests::fixture::source_file_factory;
    use alloc::vec::Vec;
    use extraction_core_record::identity::RecordIdentity;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/upgradedata.slk";

        pub(super) fn swaps_factory(rows: &[&[&str]]) -> UnitSwaps {
            let columns = ["upgradeid", "effect1", "effect4", "code1", "code2"];
            let text = table_text_factory(&columns, rows);
            let source_file = source_file_factory(PATH, &text);
            UnitSwaps::parse_file(&source_file)
        }

        pub(super) fn swap_factory(unit_text: &str, counterpart_text: &str) -> UnitSwapRecord {
            UnitSwapRecord {
                former_unit: RecordIdentity::from(unit_text),
                replacement_unit: RecordIdentity::from(counterpart_text),
            }
        }
    }

    #[test]
    fn the_overlays_of_the_balance_state_swaps() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:_balance/custom_v1.w3mod:units/upgradedata.slk",
            "war3.w3mod:units/notused_upgradedata.slk",
            "war3.w3mod:units/unitdata.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(UnitSwaps::recognizes_path);

        assert_eq!(flags, [true, true, false, false]);
    }

    #[test]
    fn an_upgrade_with_the_effect_of_a_swap_replaces_a_unit() {
        let swaps = fixture::swaps_factory(&[
            &["Robk", "rtma", "", "ohun", "otbk"],
            &["Rxxx", "", "rtma", "hrif", "hrtt"],
            &["Rhme", "ratd", "", "hfoo", "hkni"],
            &["Ryyy", "rtma", "", "hfoo", "-"],
            &["Rzzz", "rtma", "", "2", "hfoo"],
        ]);

        let swap_records: Vec<UnitSwapRecord> = swaps.into_iter().collect();

        let expectation = [("hrif", "hrtt"), ("ohun", "otbk")].map(
            |(unit_text, counterpart_text)| fixture::swap_factory(unit_text, counterpart_text),
        );
        assert_eq!(swap_records, expectation);
    }

    #[test]
    fn a_supplement_adds_its_swaps() {
        let swaps = fixture::swaps_factory(&[&["Robk", "rtma", "", "ohun", "otbk"]]);
        let supplement = fixture::swaps_factory(&[
            &["Robk", "rtma", "", "ohun", "otbk"],
            &["Rxxx", "rtma", "", "hrif", "hrtt"],
        ]);

        let result = swaps.merge_file(supplement.clone());

        assert_eq!(result, supplement);
    }
}
