use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::row_cells::RowCells;
use crate::source_file::SourceFile;
use crate::thousandths::Thousandths;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::{IdentityList, RecordIdentity};
use extraction_core_record::objects::object::definition::ability::MAXIMUM_ABILITY_LEVEL;
use extraction_core_record::quantity::Chance;
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

const HERO_MARK: &str = "1";
const TALENT_MARK: &str = "talent";
const TALENT_TIER_PREFIX: char = 't';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityMechanic {
    pub code: Option<RecordIdentity>,
    pub morph_unit: Option<RecordIdentity>,
    pub source_unit: Option<RecordIdentity>,
    pub target_unit: Option<RecordIdentity>,
    pub evasion_chances: [Chance; MAXIMUM_ABILITY_LEVEL],
    pub summon_tiers: IdentityList,
    pub talent_flag: bool,
}

impl Layer for AbilityMechanic {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityMechanic {}

impl AbilityMechanic {
    fn parse_evasion_chances(row_view: &RowView<'_>) -> [Chance; MAXIMUM_ABILITY_LEVEL] {
        let level_count = row_view.parse_level_count();
        let column_prefix = match row_view.trim_cell("code") {
            "AEev" => "DataA",
            "ANdb" => "DataD",
            _ => return Default::default(),
        };
        core::array::from_fn(|index| {
            let level = index + 1;
            if level > level_count {
                return Chance::default();
            }
            let quantity = row_view.parse_quantity(&format!("{column_prefix}{level}"));
            let probability = u16::from(Thousandths::from(quantity));
            Chance::from(probability)
        })
    }

    fn parse_summon_tiers(row_view: &RowView<'_>) -> IdentityList {
        let units = (1..=row_view.parse_level_count())
            .flat_map(|level| row_view.maybe_unit(&format!("UnitID{level}")))
            .fold(Vec::new(), |mut units: Vec<RecordIdentity>, unit| {
                if units.iter().all(|tier| tier.text() != unit.text()) {
                    units.push(unit);
                }
                units
            });
        match units.as_slice() {
            [] | [_] => IdentityList::default(),
            _ => IdentityList::from_iter(units),
        }
    }

    fn states_talent(row_view: &RowView<'_>) -> bool {
        let comments = row_view.trim_cell("comments").to_ascii_lowercase();
        let has_tier = comments
            .split(|character: char| !character.is_ascii_alphanumeric())
            .flat_map(|segment| segment.strip_prefix(TALENT_TIER_PREFIX))
            .any(|tier_text| {
                !tier_text.is_empty() && tier_text.bytes().all(|byte| byte.is_ascii_digit())
            });
        row_view.trim_cell("hero") == HERO_MARK && (has_tier || comments.contains(TALENT_MARK))
    }
}

impl From<&RowView<'_>> for AbilityMechanic {
    fn from(row_view: &RowView<'_>) -> Self {
        let code = Some(row_view.trim_cell("code"))
            .filter(|code_text| !code_text.is_empty())
            .map(RecordIdentity::from);
        Self {
            code,
            morph_unit: row_view.maybe_unit("UnitID1"),
            source_unit: row_view.maybe_unit("DataA1"),
            target_unit: row_view.maybe_unit("DataB1"),
            evasion_chances: Self::parse_evasion_chances(row_view),
            summon_tiers: Self::parse_summon_tiers(row_view),
            talent_flag: Self::states_talent(row_view),
        }
    }
}

impl Entry for AbilityMechanic {
    fn merge_entry(self, _: Self) -> Self {
        self
    }
}

impl Rule for Entries<AbilityMechanic> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_balance_file() && path.file_name().ends_with("abilitydata.slk")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        table
            .view_rows()
            .map(|row_view| {
                let identity_text = String::from(row_view.trim_cell("alias"));
                (identity_text, AbilityMechanic::from(&row_view))
            })
            .filter(|(identity_text, mechanic)| {
                !identity_text.is_empty() && *mechanic != AbilityMechanic::default()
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

        pub(super) const PATH: &str = "war3.w3mod:units/abilitydata.slk";

        pub(super) fn mechanics_factory(
            columns: &[&str],
            rows: &[&[&str]],
        ) -> Entries<AbilityMechanic> {
            let text = table_text_factory(columns, rows);
            let source_file = source_file_factory(PATH, &text);
            Entries::parse_file(&source_file)
        }
    }

    #[test]
    fn the_overlays_of_the_balance_state_mechanics() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:_balance/custom_v1.w3mod:units/abilitydata.slk",
            "war3.w3mod:units/notused_abilitydata.slk",
            "war3.w3mod:units/unitabilities.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<AbilityMechanic>::recognizes_path);

        assert_eq!(flags, [true, true, false, false]);
    }

    #[test]
    fn the_code_selects_the_columns_of_the_evasion_chance() {
        let columns = [
            "alias", "code", "levels", "DataA1", "DataA2", "DataA3", "DataA4", "DataD1", "DataD2",
            "DataD3",
        ];
        let ability_row = ["AEev", "AEev", "3", "0.1", "0.2", "0.3", "0.4"];
        let counterpart_row = [
            "Acdb", "ANdb", "3", "10", "10", "10", "10", "0.07", "0.14", "0.21",
        ];
        let item_row = ["Shop", "Apit", "1"];

        let mechanics = fixture::mechanics_factory(
            &columns,
            &[&ability_row, &counterpart_row, &item_row],
        );

        let chances = ["AEev", "Acdb", "Shop"].map(|identity_text| {
            let mechanic = mechanics.maybe_entry(identity_text).unwrap();
            mechanic.evasion_chances
        });
        let expectation = [[100, 200, 300, 0, 0], [70, 140, 210, 0, 0], [0, 0, 0, 0, 0]]
            .map(|probabilities| probabilities.map(Chance::from));
        assert_eq!(chances, expectation);
    }

    #[test]
    fn a_talent_is_an_ability_of_a_hero_with_the_mark_of_talents() {
        let columns = ["alias", "code", "hero", "comments"];
        let rows = [
            ["AHgh", "AHgh", "1", "Guiding Hand"],
            ["AHq1", "AHgh", "1", "Guiding Hand - talent 1"],
            ["AHw1", "AHwc", "1", "Warcry - T1 - Magic Immunity"],
            ["ATcr", "AIcr", "0", "TalentCooldownReduction15"],
        ];
        let table_rows = rows.each_ref().map(<[&str; 4]>::as_slice);

        let mechanics = fixture::mechanics_factory(&columns, &table_rows);

        let flags = ["AHgh", "AHq1", "AHw1", "ATcr"].map(|identity_text| {
            let mechanic = mechanics.maybe_entry(identity_text).unwrap();
            mechanic.talent_flag
        });
        assert_eq!(flags, [false, true, true, false]);
    }

    #[test]
    fn a_unit_has_an_identity_of_four_letters_or_digits() {
        let columns = ["alias", "code", "levels", "UnitID1", "DataA1", "DataB1"];
        let unit_row = ["Amil", "Amil", "1", "hmil", "hpea", "hmil"];
        let value_row = ["AHbz", "", "1", "_", "6", "a-bc"];

        let mechanics = fixture::mechanics_factory(&columns, &[&unit_row, &value_row]);

        let [unit, source_unit] = ["hmil", "hpea"].map(RecordIdentity::from);
        let expectation = AbilityMechanic {
            code: Some(RecordIdentity::from("Amil")),
            morph_unit: Some(unit.clone()),
            source_unit: Some(source_unit),
            target_unit: Some(unit),
            ..AbilityMechanic::default()
        };
        assert_eq!(mechanics.maybe_entry("Amil"), Some(&expectation));
        assert_eq!(mechanics.entry_count(), 1);
    }

    #[test]
    fn a_summon_has_tiers_for_two_units_or_more() {
        let columns = ["alias", "code", "levels", "UnitID1", "UnitID2", "UnitID3"];
        let tier_row = ["AOsf", "AOsf", "3", "osw1", "osw2", "osw2"];
        let counterpart_row = ["AHwe", "AHwe", "2", "hwat", "hwat", "hwt3"];

        let mechanics = fixture::mechanics_factory(&columns, &[&tier_row, &counterpart_row]);

        let tiers = ["AOsf", "AHwe"].map(|identity_text| {
            let mechanic = mechanics.maybe_entry(identity_text).unwrap();
            mechanic.summon_tiers.clone()
        });
        let units = ["osw1", "osw2"].map(RecordIdentity::from);
        let expectation = [IdentityList::from_iter(units), IdentityList::default()];
        assert_eq!(tiers, expectation);
    }

    #[test]
    fn the_mechanic_of_the_first_file_wins() {
        let columns = ["alias", "code"];
        let mechanics = fixture::mechanics_factory(&columns, &[&["AHbz", "AHbz"], &["", "AHbz"]]);
        let supplement = fixture::mechanics_factory(&columns, &[&["AHbz", "ANbz"]]);

        let result = mechanics.clone().merge_file(supplement);

        assert_eq!(result, mechanics);
    }
}
