pub mod ability;

use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::source_file::SourceFile;
use ability::HeroAbility;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_table::Table;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct HeroAbilities {
    abilities: BTreeMap<String, BTreeSet<HeroAbility>>,
}

impl Layer for HeroAbilities {
    type Layer = DomainLayer;
}

impl ValueObject for HeroAbilities {}

impl HeroAbilities {
    pub fn chain_abilities(&self) -> impl Iterator<Item = &HeroAbility> {
        self.abilities.values().flatten()
    }

    pub fn maybe_abilities(&self, hero_name: &str) -> Option<&BTreeSet<HeroAbility>> {
        self.abilities.get(hero_name)
    }
}

impl Rule for HeroAbilities {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name() == "abilitydata.slk"
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        table
            .view_rows()
            .flat_map(|row_view| HeroAbility::maybe_row_ability(&row_view))
            .fold(Self::default(), |abilities, (hero_name, ability)| {
                let supplement = BTreeMap::from([(hero_name, BTreeSet::from([ability]))]);
                abilities.merge_file(Self {
                    abilities: supplement,
                })
            })
    }

    fn merge_file(self, supplement: Self) -> Self {
        let Self { mut abilities } = self;
        for (hero_name, hero_abilities) in supplement.abilities {
            let entry = abilities.entry(hero_name).or_default();
            entry.extend(hero_abilities);
        }
        Self { abilities }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_cells::tests::fixture::table_text_factory;
    use crate::source_file::tests::fixture::source_file_factory;
    use alloc::vec::Vec;
    use extraction_core_record::identity::RecordIdentity;
    use extraction_core_record::objects::object::definition::ability::AbilityClass;
    use extraction_core_record::quantity::Cooldown;
    use extraction_core_record::race::Race;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/abilitydata.slk";

        pub(super) fn abilities_factory(rows: &[&[&str]]) -> HeroAbilities {
            let columns = [
                "alias", "comments", "hero", "race", "levels", "Cool1", "Cool2", "Cool3", "Cool4",
            ];
            let text = table_text_factory(&columns, rows);
            let source_file = source_file_factory(PATH, &text);
            HeroAbilities::parse_file(&source_file)
        }
    }

    #[test]
    fn the_base_file_alone_states_the_abilities_of_heroes() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:units/unitbalance.slk",
            "war3.w3mod:units/itemdata.slk",
            "other.w3mod:units/abilitydata.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(HeroAbilities::recognizes_path);

        assert_eq!(flags, [true, false, false, false]);
    }

    #[test]
    fn a_row_with_three_levels_states_a_standard_ability() {
        let comments = "Paladin - Holy Light (some notes)";
        let row = [
            "AHbh", comments, "1", "human", "3", "7.5", "5.5", "3.5", "0",
        ];

        let abilities = fixture::abilities_factory(&[&row]);

        let expectation = BTreeSet::from([HeroAbility {
            race: Race::Human,
            maximum_level: 3,
            class: AbilityClass::Standard,
            name: String::from("Holy Light"),
            identity: RecordIdentity::from("AHbh"),
            cooldowns: [7500, 5500, 3500, 0, 0].map(Cooldown::from),
        }]);
        assert_eq!(abilities.maybe_abilities("Paladin"), Some(&expectation));
        assert_eq!(abilities.chain_abilities().count(), 1);
    }

    #[test]
    fn a_row_with_another_count_of_levels_states_an_ultimate_ability() {
        let row = ["AHav", "Paladin - Avatar", "1", "human", "1"];

        let abilities = fixture::abilities_factory(&[&row]);

        let results: Vec<(usize, AbilityClass)> = abilities
            .chain_abilities()
            .map(|ability| (ability.maximum_level, ability.class))
            .collect();
        assert_eq!(results, [(1, AbilityClass::Ultimate)]);
    }

    #[test]
    fn every_race_of_heroes_has_abilities() {
        let rows = [
            ["A001", "Hero - Ability", "1", "human", "3"],
            ["A002", "Hero - Ability", "1", "nightelf", "3"],
            ["A003", "Hero - Ability", "1", "orc", "3"],
            ["A004", "Hero - Ability", "1", "undead", "3"],
            ["A005", "Hero - Ability", "1", "creeps", "3"],
        ];
        let table_rows = rows.each_ref().map(<[&str; 5]>::as_slice);

        let abilities = fixture::abilities_factory(&table_rows);

        let races: BTreeSet<Race> = abilities
            .chain_abilities()
            .map(|ability| ability.race)
            .collect();
        let expectation = [
            Race::Human,
            Race::NightElf,
            Race::Orc,
            Race::Undead,
            Race::Neutral,
        ];
        assert_eq!(races, BTreeSet::from(expectation));
    }

    #[test]
    fn a_row_without_a_hero_a_race_or_a_name_states_nothing() {
        let rows = [
            ["Aply", "Peasant - Something", "0", "human", "1"],
            ["AZZZ", "Nobody - Nothing", "1", "naga", "3"],
            ["AHbh", "Holy Light", "1", "human", "3"],
            ["", "Paladin - Holy Light", "1", "human", "3"],
        ];
        let table_rows = rows.each_ref().map(<[&str; 5]>::as_slice);

        let abilities = fixture::abilities_factory(&table_rows);

        assert_eq!(abilities, HeroAbilities::default());
    }

    #[test]
    fn a_row_without_comments_states_nothing() {
        let text = table_text_factory(&["alias", "hero", "race"], &[&["AHbh", "1", "human"]]);
        let source_file = source_file_factory(fixture::PATH, &text);

        let abilities = HeroAbilities::parse_file(&source_file);

        assert_eq!(abilities, HeroAbilities::default());
    }
}
