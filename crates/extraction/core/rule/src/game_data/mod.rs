use crate::Rule;
use crate::ability::button::AbilityButton;
use crate::ability::hero::HeroAbilities;
use crate::ability::icons::AbilityIcons;
use crate::ability::mechanic::AbilityMechanic;
use crate::ability::text::AbilityText;
use crate::archive_path::ArchivePath;
use crate::command_button::CommandButton;
use crate::constants::ConstantsFile;
use crate::entries::Entries;
use crate::hotkey::default_hotkeys::DefaultHotkeys;
use crate::hotkey::localized_hotkeys::LocalizedHotkeys;
use crate::hotkey::system::SystemHotkeys;
use crate::item::icons::ItemIcons;
use crate::item::properties::ItemProperties;
use crate::object::cells::ObjectCells;
use crate::object::group::entries::GroupEntries;
use crate::object::position::ButtonPositions;
use crate::object::text::ObjectText;
use crate::source_file::SourceFile;
use crate::unit::balance::UnitBalance;
use crate::unit::icons::UnitIcons;
use crate::unit::production::UnitProduction;
use crate::unit::skills::UnitSkills;
use crate::unit::text::UnitText;
use crate::unit::visibility::UnitVisibility;
use crate::upgrade::icons::UpgradeIcons;
use crate::upgrade::names::UpgradeNames;
use crate::upgrade::swaps::UnitSwaps;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GameData {
    pub hero_abilities: HeroAbilities,
    pub ability_buttons: Entries<AbilityButton>,
    pub ability_icons: AbilityIcons,
    pub ability_mechanics: Entries<AbilityMechanic>,
    pub ability_texts: GroupEntries<AbilityText>,
    pub unit_balances: Entries<UnitBalance>,
    pub unit_icons: UnitIcons,
    pub unit_productions: Entries<UnitProduction>,
    pub unit_skills: Entries<UnitSkills>,
    pub unit_texts: GroupEntries<UnitText>,
    pub unit_visibilities: Entries<UnitVisibility>,
    pub item_icons: ItemIcons,
    pub item_properties: Entries<ItemProperties>,
    pub upgrade_icons: GroupEntries<UpgradeIcons>,
    pub upgrade_names: GroupEntries<UpgradeNames>,
    pub unit_swaps: UnitSwaps,
    pub command_buttons: Entries<CommandButton>,
    pub button_positions: Entries<ButtonPositions>,
    pub object_cells: Entries<ObjectCells>,
    pub object_texts: Entries<ObjectText>,
    pub default_hotkeys: DefaultHotkeys,
    pub localized_hotkeys: LocalizedHotkeys,
    pub system_hotkeys: SystemHotkeys,
    pub constants_file: ConstantsFile,
}

impl Layer for GameData {
    type Layer = DomainLayer;
}

impl ValueObject for GameData {}

impl Rule for GameData {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let Self {
            hero_abilities,
            ability_buttons,
            ability_icons,
            ability_mechanics,
            ability_texts,
            unit_balances,
            unit_icons,
            unit_productions,
            unit_skills,
            unit_texts,
            unit_visibilities,
            item_icons,
            item_properties,
            upgrade_icons,
            upgrade_names,
            unit_swaps,
            command_buttons,
            button_positions,
            object_cells,
            object_texts,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            constants_file,
        } = Self::default();
        hero_abilities.accepts_path(path)
            || ability_buttons.accepts_path(path)
            || ability_icons.accepts_path(path)
            || ability_mechanics.accepts_path(path)
            || ability_texts.accepts_path(path)
            || unit_balances.accepts_path(path)
            || unit_icons.accepts_path(path)
            || unit_productions.accepts_path(path)
            || unit_skills.accepts_path(path)
            || unit_texts.accepts_path(path)
            || unit_visibilities.accepts_path(path)
            || item_icons.accepts_path(path)
            || item_properties.accepts_path(path)
            || upgrade_icons.accepts_path(path)
            || upgrade_names.accepts_path(path)
            || unit_swaps.accepts_path(path)
            || command_buttons.accepts_path(path)
            || button_positions.accepts_path(path)
            || object_cells.accepts_path(path)
            || object_texts.accepts_path(path)
            || default_hotkeys.accepts_path(path)
            || localized_hotkeys.accepts_path(path)
            || system_hotkeys.accepts_path(path)
            || constants_file.accepts_path(path)
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        Self::default().append_file(source_file)
    }

    fn merge_file(self, supplement: Self) -> Self {
        Self {
            hero_abilities: self.hero_abilities.merge_file(supplement.hero_abilities),
            ability_buttons: self.ability_buttons.merge_file(supplement.ability_buttons),
            ability_icons: self.ability_icons.merge_file(supplement.ability_icons),
            ability_mechanics: self
                .ability_mechanics
                .merge_file(supplement.ability_mechanics),
            ability_texts: self.ability_texts.merge_file(supplement.ability_texts),
            unit_balances: self.unit_balances.merge_file(supplement.unit_balances),
            unit_icons: self.unit_icons.merge_file(supplement.unit_icons),
            unit_productions: self
                .unit_productions
                .merge_file(supplement.unit_productions),
            unit_skills: self.unit_skills.merge_file(supplement.unit_skills),
            unit_texts: self.unit_texts.merge_file(supplement.unit_texts),
            unit_visibilities: self
                .unit_visibilities
                .merge_file(supplement.unit_visibilities),
            item_icons: self.item_icons.merge_file(supplement.item_icons),
            item_properties: self.item_properties.merge_file(supplement.item_properties),
            upgrade_icons: self.upgrade_icons.merge_file(supplement.upgrade_icons),
            upgrade_names: self.upgrade_names.merge_file(supplement.upgrade_names),
            unit_swaps: self.unit_swaps.merge_file(supplement.unit_swaps),
            command_buttons: self.command_buttons.merge_file(supplement.command_buttons),
            button_positions: self
                .button_positions
                .merge_file(supplement.button_positions),
            object_cells: self.object_cells.merge_file(supplement.object_cells),
            object_texts: self.object_texts.merge_file(supplement.object_texts),
            default_hotkeys: self.default_hotkeys.merge_file(supplement.default_hotkeys),
            localized_hotkeys: self
                .localized_hotkeys
                .merge_file(supplement.localized_hotkeys),
            system_hotkeys: self.system_hotkeys.merge_file(supplement.system_hotkeys),
            constants_file: self.constants_file.merge_file(supplement.constants_file),
        }
    }

    fn append_file(self, source_file: &SourceFile) -> Self {
        Self {
            hero_abilities: self.hero_abilities.append_file(source_file),
            ability_buttons: self.ability_buttons.append_file(source_file),
            ability_icons: self.ability_icons.append_file(source_file),
            ability_mechanics: self.ability_mechanics.append_file(source_file),
            ability_texts: self.ability_texts.append_file(source_file),
            unit_balances: self.unit_balances.append_file(source_file),
            unit_icons: self.unit_icons.append_file(source_file),
            unit_productions: self.unit_productions.append_file(source_file),
            unit_skills: self.unit_skills.append_file(source_file),
            unit_texts: self.unit_texts.append_file(source_file),
            unit_visibilities: self.unit_visibilities.append_file(source_file),
            item_icons: self.item_icons.append_file(source_file),
            item_properties: self.item_properties.append_file(source_file),
            upgrade_icons: self.upgrade_icons.append_file(source_file),
            upgrade_names: self.upgrade_names.append_file(source_file),
            unit_swaps: self.unit_swaps.append_file(source_file),
            command_buttons: self.command_buttons.append_file(source_file),
            button_positions: self.button_positions.append_file(source_file),
            object_cells: self.object_cells.append_file(source_file),
            object_texts: self.object_texts.append_file(source_file),
            default_hotkeys: self.default_hotkeys.append_file(source_file),
            localized_hotkeys: self.localized_hotkeys.append_file(source_file),
            system_hotkeys: self.system_hotkeys.append_file(source_file),
            constants_file: self.constants_file.append_file(source_file),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;

    #[test]
    fn the_paths_of_every_rule_are_recognized() {
        let paths = [
            "war3.w3mod:units/abilitydata.slk",
            "war3.w3mod:units/humanabilityfunc.txt",
            "war3.w3mod:units/abilityskin.txt",
            "x/enus.w3mod:units/humanabilitystrings.txt",
            "war3.w3mod:units/unitbalance.slk",
            "war3.w3mod:units/unitskin.txt",
            "war3.w3mod:units/humanunitfunc.txt",
            "war3.w3mod:units/unitabilities.slk",
            "x/enus.w3mod:units/commonstrings.txt",
            "war3.w3mod:units/unitui.slk",
            "war3.w3mod:units/itemfunc.txt",
            "war3.w3mod:units/itemdata.slk",
            "war3.w3mod:units/humanupgradefunc.txt",
            "x/enus.w3mod:units/humanupgradestrings.txt",
            "war3.w3mod:units/upgradedata.slk",
            "war3.w3mod:units/commandfunc.txt",
            "war3.w3mod:units/abilitybuffdata.slk",
            "war3.w3mod:customkeys.txt",
            "war3.w3mod:_locales/enus.w3mod:units/readmestrings.txt",
            "war3.w3mod:units/miscgame.txt",
        ];

        let results = paths
            .iter()
            .copied()
            .map(ArchivePath::from)
            .all(|path| GameData::recognizes_path(&path));

        assert!(results);
    }

    #[test]
    fn a_path_of_no_rule_is_not_recognized() {
        let path = ArchivePath::from("war3.w3mod:scripts/common.j");

        let flag = GameData::recognizes_path(&path);

        assert!(!flag);
    }

    #[test]
    fn every_rule_that_recognizes_a_file_parses_it() {
        let text = "[ogru]\nTrains=ohun\nButtonpos=0,2\n";
        let source_file = source_file_factory("war3.w3mod:units/orcunitfunc.txt", text);

        let game_data = GameData::parse_file(&source_file);

        let expectation = GameData {
            unit_productions: Entries::parse_file(&source_file),
            button_positions: Entries::parse_file(&source_file),
            ..GameData::default()
        };
        assert_eq!(game_data, expectation);
        assert_eq!(game_data.unit_productions.entry_count(), 1);
        assert_eq!(game_data.button_positions.entry_count(), 1);
    }

    #[test]
    fn a_supplement_adds_what_the_game_data_lacks() {
        let command_file = source_file_factory("war3.w3mod:units/commandfunc.txt", "[a]\nTip=b\n");
        let item_file = source_file_factory("war3.w3mod:units/itemfunc.txt", "[c]\nArt=d\n");
        let game_data = GameData::parse_file(&command_file);
        let supplement = GameData::parse_file(&item_file);

        let result = game_data.clone().merge_file(supplement);

        let expectation = game_data.append_file(&item_file);
        assert_eq!(result, expectation);
        assert_eq!(result.command_buttons.entry_count(), 1);
    }
}
