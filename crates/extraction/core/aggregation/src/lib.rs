#![no_std]

extern crate alloc;

mod ability;
mod command;
mod error;
mod icon_path;
mod item;
mod object;
mod racial_ability;
mod source;
mod talent;
mod text;
mod unit;
mod upgrade;

use ability::AbilityObjects;
use ability::button::SeparateButtons;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use command::CommandObjects;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::AggregationError;
use extraction_core_record::CatalogRecord;
use extraction_core_record::identity::{IdentityList, RecordIdentity};
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::section_hotkeys::SectionHotkeys;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::hotkey::file::FileHotkeys;
use item::ItemObjects;
use talent::Talents;
use unit::UnitObjects;
use upgrade::UpgradeObjects;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Aggregation {
    game_data: GameData,
}

impl Layer for Aggregation {
    type Layer = DomainLayer;
}

impl ValueObject for Aggregation {}

impl Aggregation {
    fn try_aggregate_objects(&self) -> Result<ObjectRecords, AggregationError> {
        let separate_buttons = SeparateButtons::from(&self.game_data);
        let game_data = GameData {
            ability_buttons: separate_buttons.buttons(),
            ..self.game_data.clone()
        };
        let units = UnitObjects::from(&game_data).records();
        let abilities = AbilityObjects::from(&game_data);
        let upgrades = UpgradeObjects::from(&game_data).records();
        let items = ItemObjects::from(&game_data).records();
        let absences = [
            (units.object_count() == 0, AggregationError::UnitAbsence),
            (items.object_count() == 0, AggregationError::ItemAbsence),
            (
                !abilities.has_file_ability(),
                AggregationError::AbilityAbsence,
            ),
            (
                !game_data.constants_file.has_constants(),
                AggregationError::ConstantAbsence,
            ),
        ];
        if let Some((_, error)) = absences.into_iter().find(|(is_absence, _)| *is_absence) {
            return Err(error);
        }
        let commands = CommandObjects::from(&game_data).records();
        Ok(units + abilities.records() + upgrades + items + commands)
    }

    fn aggregate_unit_tiers(&self) -> Vec<IdentityList> {
        let unit_tiers: BTreeMap<Vec<&str>, &IdentityList> = (&self.game_data.ability_mechanics)
            .into_iter()
            .map(|(_, mechanic)| &mechanic.summon_tiers)
            .filter(|summon_tiers| !summon_tiers.is_empty())
            .map(|summon_tiers| {
                let unit_texts = summon_tiers.into_iter().map(RecordIdentity::text);
                (unit_texts.collect(), summon_tiers)
            })
            .collect();
        unit_tiers.into_values().cloned().collect()
    }

    fn list_hotkeys(file_hotkeys: &FileHotkeys) -> Vec<SectionHotkeys> {
        file_hotkeys
            .hotkeys()
            .into_iter()
            .map(|(_, hotkeys)| hotkeys.clone())
            .collect()
    }
}

impl From<GameData> for Aggregation {
    fn from(game_data: GameData) -> Self {
        Self { game_data }
    }
}

impl TryFrom<Aggregation> for CatalogRecord {
    type Error = AggregationError;

    fn try_from(aggregation: Aggregation) -> Result<Self, Self::Error> {
        let game_data = &aggregation.game_data;
        let objects = aggregation.try_aggregate_objects()?;
        Ok(Self {
            objects,
            default_hotkeys: Aggregation::list_hotkeys(game_data.default_hotkeys.file_hotkeys()),
            localized_hotkeys: Aggregation::list_hotkeys(
                game_data.localized_hotkeys.file_hotkeys(),
            ),
            system_hotkeys: game_data.system_hotkeys.records().to_vec(),
            talents: Talents::from(game_data).records(),
            unit_tiers: aggregation.aggregate_unit_tiers(),
            unit_swaps: game_data.unit_swaps.clone().into_iter().collect(),
            gameplay_constants: game_data.constants_file.constants(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::{game_data_factory, identity_list_factory};

    mod fixture {
        use super::*;

        pub(super) const FILES: [(&str, &str); 7] = [
            ("unitbalance.slk", "unitBalanceID\nhfoo"),
            ("unitabilities.slk", "unitAbilID|abilList\nhfoo|Adef"),
            ("humanunitstrings.txt", "[hfoo]\nName=Footman\n"),
            ("humanabilitystrings.txt", "[Adef]\nName=Defend\nHotkey=D\n"),
            ("itemdata.slk", "itemID|class\nphea|Permanent"),
            ("itemstrings.txt", "[phea]\nName=Potion\n"),
            ("miscgame.txt", "[Misc]\nMaxHeroLevel=10\n"),
        ];

        pub(super) fn catalog_record_factory(files: &[(&str, &str)]) -> CatalogRecord {
            let game_data = game_data_factory(&[&FILES, files].concat());
            CatalogRecord::try_from(Aggregation::from(game_data)).unwrap()
        }
    }

    #[test]
    fn a_unit_an_ability_an_upgrade_an_item_and_a_command_are_objects() {
        let files = [
            ("humanupgradestrings.txt", "[Rhde]\nName=Defend\n"),
            ("humanupgradefunc.txt", "[Rhde]\nArt=defend.blp\n"),
            ("commandfunc.txt", "[CmdMove]\nArt=CommandMove\n"),
        ];

        let catalog_record = fixture::catalog_record_factory(&files);

        let identities: Vec<&str> = (&catalog_record.objects)
            .into_iter()
            .map(|(identity, _)| identity.text())
            .collect();
        assert_eq!(
            identities,
            ["Adef", "AHbu", "CmdMove", "hfoo", "phea", "Rhde"]
        );
    }

    #[test]
    fn the_tiers_of_units_are_unique_and_in_the_order_of_their_text() {
        let table_text = "alias|code|levels|UnitID1|UnitID2|UnitID3\n\
                          AOsf|AOsf|2|osw1|osw2\n\
                          ACsf|AOsf|2|osw1|osw2\n\
                          ANal|ANal|2|Nalm|Nal2\n\
                          AHwe|AHwe|2|hwat|hwt2\n\
                          Amil|Amil|1|hmil";

        let catalog_record = fixture::catalog_record_factory(&[("abilitydata.slk", table_text)]);

        let expectation = [["Nalm", "Nal2"], ["hwat", "hwt2"], ["osw1", "osw2"]]
            .map(|texts| identity_list_factory(&texts));
        assert_eq!(catalog_record.unit_tiers, expectation);
    }

    #[test]
    fn a_catalog_contains_the_hotkeys_and_the_swaps_of_the_files() {
        let upgrade_table = "upgradeid|effect1|code1|code2\nRhde|rtma|hfoo|hkni";
        let files = [("upgradedata.slk", upgrade_table)];

        let catalog_record = fixture::catalog_record_factory(&files);

        let game_data = game_data_factory(&fixture::FILES);
        let hotkeys = game_data.localized_hotkeys.file_hotkeys().hotkeys();
        let expectation: Vec<SectionHotkeys> = hotkeys
            .maybe_entry("Adef")
            .cloned()
            .into_iter()
            .collect();
        assert_eq!(expectation.len(), 1);
        assert_eq!(catalog_record.localized_hotkeys, expectation);
        assert_eq!(catalog_record.unit_swaps.len(), 1);
    }

    #[test]
    fn a_game_without_units_items_abilities_or_constants_is_an_error() {
        let file_names = [
            "humanunitstrings.txt",
            "itemstrings.txt",
            "humanabilitystrings.txt",
            "miscgame.txt",
        ];

        let errors = file_names.map(|counterpart_name| {
            let mut files = fixture::FILES.to_vec();
            files.retain(|(file_name, _)| *file_name != counterpart_name);
            files.push(("orcunitstrings.txt", "[ogru]\nName=Grunt\n"));
            let game_data = game_data_factory(&files);
            CatalogRecord::try_from(Aggregation::from(game_data)).unwrap_err()
        });

        let expectation = [
            AggregationError::UnitAbsence,
            AggregationError::ItemAbsence,
            AggregationError::AbilityAbsence,
            AggregationError::ConstantAbsence,
        ];
        assert_eq!(errors, expectation);
    }
}
