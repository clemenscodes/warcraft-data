use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::race_prefix::RacePrefix;
use crate::row_cells::RowCells;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::unit::UnitKind;
use extraction_core_record::race::Race;
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

const HERO_MARK: &str = "hero";
const STRUCTURE_MARK: &str = "1";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UnitBalance {
    pub race: Race,
    pub kind: UnitKind,
    pub construction_time: u32,
    pub level: u32,
    pub gold_cost: u32,
}

impl Layer for UnitBalance {
    type Layer = DomainLayer;
}

impl ValueObject for UnitBalance {}

impl From<(RacePrefix, &RowView<'_>)> for UnitBalance {
    fn from((race_prefix, row_view): (RacePrefix, &RowView<'_>)) -> Self {
        let kind = if row_view.maybe_cell("defType") == Some(HERO_MARK) {
            UnitKind::Hero
        } else if row_view.maybe_cell("isbldg") == Some(STRUCTURE_MARK) {
            UnitKind::Structure
        } else {
            UnitKind::Worker
        };
        Self {
            race: race_prefix.race(),
            kind,
            construction_time: row_view.parse_count("bldtm"),
            level: row_view.parse_count("level"),
            gold_cost: row_view.parse_count("goldcost"),
        }
    }
}

impl Entry for UnitBalance {
    fn merge_entry(self, _: Self) -> Self {
        self
    }
}

impl Rule for Entries<UnitBalance> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name() == "unitbalance.slk"
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        table
            .view_rows()
            .flat_map(|row_view| {
                let identity_text = row_view.trim_cell("unitBalanceID");
                let prefix_outcome = RacePrefix::try_from(identity_text);
                prefix_outcome.map(|race_prefix| {
                    let balance = UnitBalance::from((race_prefix, &row_view));
                    (String::from(identity_text), balance)
                })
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
    use crate::row_cells::tests::fixture::table_text_factory;
    use crate::source_file::tests::fixture::source_file_factory;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/unitbalance.slk";

        pub(super) fn balances_factory(rows: &[&[&str]]) -> Entries<UnitBalance> {
            let columns = [
                "unitBalanceID",
                "defType",
                "isbldg",
                "bldtm",
                "level",
                "goldcost",
            ];
            let text = table_text_factory(&columns, rows);
            let source_file = source_file_factory(PATH, &text);
            Entries::parse_file(&source_file)
        }
    }

    #[test]
    fn the_base_file_alone_states_the_balance_of_units() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:units/abilitydata.slk",
            "other.w3mod:units/unitbalance.slk",
            "war3.w3mod:_balance/custom_v1.w3mod:units/unitbalance.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<UnitBalance>::recognizes_path);

        assert_eq!(flags, [true, false, false, false]);
    }

    #[test]
    fn a_row_states_the_race_the_kind_and_the_cost_of_a_unit() {
        let rows: [&[&str]; 3] = [
            &["hpea", "worker", "0", "15", "1", "75"],
            &["htow", "building", "1", "60", "-", "385"],
            &["Hamg", "hero", "0", "55", "5", "425"],
        ];

        let balances = fixture::balances_factory(&rows);

        let worker_expectation = UnitBalance {
            race: Race::Human,
            kind: UnitKind::Worker,
            construction_time: 15,
            level: 1,
            gold_cost: 75,
        };
        let structure_expectation = UnitBalance {
            kind: UnitKind::Structure,
            construction_time: 60,
            level: 0,
            gold_cost: 385,
            ..worker_expectation
        };
        let hero_expectation = UnitBalance {
            kind: UnitKind::Hero,
            construction_time: 55,
            level: 5,
            gold_cost: 425,
            ..worker_expectation
        };
        assert_eq!(balances.maybe_entry("hpea"), Some(&worker_expectation));
        assert_eq!(balances.maybe_entry("htow"), Some(&structure_expectation));
        assert_eq!(balances.maybe_entry("Hamg"), Some(&hero_expectation));
    }

    #[test]
    fn a_row_without_a_race_states_nothing() {
        let rows: [&[&str]; 2] = [&["zzzz", "worker", "0", "10"], &["", "worker", "0", "10"]];

        let balances = fixture::balances_factory(&rows);

        assert_eq!(balances, Entries::default());
    }

    #[test]
    fn the_balance_of_the_first_file_wins() {
        let balances = fixture::balances_factory(&[&["hpea", "worker", "0", "15"]]);
        let supplement = fixture::balances_factory(&[&["hpea", "worker", "0", "20"]]);

        let result = balances.clone().merge_file(supplement);

        assert_eq!(result, balances);
    }
}
