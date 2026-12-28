use crate::icon_path::IconPath;
use crate::object::ObjectDraft;
use crate::source::ObjectSource;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::objects::object::definition::DefinitionRecord;
use extraction_core_record::objects::object::definition::upgrade::UpgradeRecord;
use extraction_core_record::race::Race;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::object::group::ObjectGroup;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct UpgradeObjects {
    records: ObjectRecords,
}

impl Layer for UpgradeObjects {
    type Layer = DomainLayer;
}

impl ValueObject for UpgradeObjects {}

impl UpgradeObjects {
    pub(crate) fn records(self) -> ObjectRecords {
        self.records
    }

    fn compose_upgrades(game_data: &GameData, race: Race) -> impl Iterator<Item = ObjectDraft<'_>> {
        let group = ObjectGroup::Race { race };
        let names = game_data.upgrade_names.maybe_entries(group);
        let icons = game_data.upgrade_icons.maybe_entries(group);
        icons
            .into_iter()
            .flatten()
            .filter_map(move |(identity_text, upgrade_icons)| {
                let upgrade_names = names.and_then(|names| names.maybe_entry(identity_text))?;
                let names: Vec<String> = upgrade_names.names.clone().into_iter().collect();
                let icons: Vec<String> = upgrade_icons
                    .icons
                    .clone()
                    .into_iter()
                    .map(|icon| String::from(IconPath::from(icon.as_str())))
                    .collect();
                let maximum_level = icons.len().min(names.len());
                let upgrade = UpgradeRecord { maximum_level };
                Some(ObjectDraft {
                    source: ObjectSource {
                        game_data,
                        identity_text,
                    },
                    names,
                    icons,
                    race: Some(race),
                    definition: DefinitionRecord::from(upgrade),
                })
            })
    }
}

impl From<&GameData> for UpgradeObjects {
    fn from(game_data: &GameData) -> Self {
        let records = Race::RACES
            .into_iter()
            .flat_map(|race| Self::compose_upgrades(game_data, race))
            .collect();
        Self { records }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use extraction_core_record::identity::RecordIdentity;
    use extraction_core_record::objects::object::ObjectRecord;

    #[test]
    fn an_upgrade_has_as_many_levels_as_names_with_an_icon() {
        let icon_text = "[Rhme]\nArt=A.blp,B.blp,C.blp\n[Rhde]\nArt=D.blp\n";
        let game_data = game_data_factory(&[
            ("humanupgradefunc.txt", icon_text),
            ("humanupgradestrings.txt", "[Rhme]\nName=Iron,Steel\n"),
        ]);

        let records = UpgradeObjects::from(&game_data).records();

        let upgrade = UpgradeRecord { maximum_level: 2 };
        let expectation = ObjectRecord {
            names: ["Iron", "Steel"].map(String::from).to_vec(),
            icons: ["a.blp", "b.blp", "c.blp"].map(String::from).to_vec(),
            race: Some(Race::Human),
            definition: DefinitionRecord::from(upgrade),
            tips: Vec::new(),
            ubertips: Vec::new(),
            off_tip: None,
            off_ubertip: None,
            default_button_position: None,
            default_research_button_position: None,
        };
        let identity = RecordIdentity::from("Rhme");
        assert_eq!(records, ObjectRecords::from_iter([(identity, expectation)]));
    }

    #[test]
    fn a_race_without_names_has_no_upgrades() {
        let icon_text = "[Rhde]\nArt=D.blp\n";
        let game_data = game_data_factory(&[("humanupgradefunc.txt", icon_text)]);

        let records = UpgradeObjects::from(&game_data).records();

        assert_eq!(records, ObjectRecords::default());
    }
}
