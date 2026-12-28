pub mod object;
pub mod section_hotkeys;
pub mod system_hotkey;
pub mod talent_variant;
pub mod unit_swap;

use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::TalentVariant;
use keybind_core_catalog::CatalogBlueprint;
use keybind_core_object::Object;
use keybind_core_system_hotkey::{SectionHotkeys, SystemHotkey};
use keybind_core_upgrade::UnitSwap;
use object::ObjectRecord;
use section_hotkeys::SectionHotkeysRecord;
use system_hotkey::SystemHotkeyRecord;
use talent_variant::TalentVariantRecord;
use unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GameRecord {
    pub objects: Vec<ObjectRecord>,
    pub default_hotkeys: Vec<SectionHotkeysRecord>,
    pub localized_hotkeys: Vec<SectionHotkeysRecord>,
    pub system_hotkeys: Vec<SystemHotkeyRecord>,
    pub talent_variants: Vec<TalentVariantRecord>,
    pub unit_swaps: Vec<UnitSwapRecord>,
    pub mobile_commands: Vec<ObjectIdentity>,
}

impl Layer for GameRecord {
    type Layer = ApplicationLayer;
}

impl From<GameRecord> for CatalogBlueprint {
    fn from(game_record: GameRecord) -> Self {
        let GameRecord {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talent_variants,
            unit_swaps,
            mobile_commands,
        } = game_record;
        let default_hotkeys = default_hotkeys.into_iter().map(SectionHotkeys::from);
        let localized_hotkeys = localized_hotkeys.into_iter().map(SectionHotkeys::from);
        let system_hotkeys = system_hotkeys.into_iter().map(SystemHotkey::from);
        let talent_variants = talent_variants.into_iter().map(TalentVariant::from);
        let mobile_commands = mobile_commands
            .into_iter()
            .map(keybind_core_identity::ObjectIdentity::from);
        Self {
            objects: objects.into_iter().map(Object::from).collect(),
            default_hotkeys: default_hotkeys.collect(),
            localized_hotkeys: localized_hotkeys.collect(),
            system_hotkeys: system_hotkeys.collect(),
            talent_variants: talent_variants.collect(),
            unit_swaps: unit_swaps.into_iter().map(UnitSwap::from).collect(),
            mobile_commands: mobile_commands.collect(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::coordinate::Coordinate;
    use crate::game::record::object::definition::DefinitionRecord;
    use crate::game::record::object::definition::ability::{
        AbilityClass, AbilityRecord, OffStateRecord,
    };
    use crate::game::record::object::definition::command::CommandRecord;
    use crate::game::record::object::definition::unit::{UnitKind, UnitRecord};
    use crate::game::record::object::definition::upgrade::UpgradeRecord;
    use crate::system_hotkey::{HotkeyModifier, SystemHotkeyClass};

    pub(crate) mod fixture {
        use super::*;

        fn object_record_factory(
            identity: &'static str,
            definition: DefinitionRecord,
        ) -> ObjectRecord {
            ObjectRecord {
                identity: ObjectIdentity::new(identity),
                names: vec![String::from("Name")],
                icons: vec![String::from("icon.blp")],
                default_button_position: Some(Coordinate::default()),
                tip_levels: vec![String::from("Tip")],
                ubertip_levels: vec![String::from("Ubertip")],
                definition,
                ..ObjectRecord::default()
            }
        }

        fn ability_record_factory() -> AbilityRecord {
            AbilityRecord {
                maximum_level: 3,
                class: AbilityClass::Ultimate,
                default_research_button_position: Some(Coordinate::default()),
                code: Some(ObjectIdentity::new("Adef")),
                morph_unit: Some(ObjectIdentity::new("hmil")),
                counterparts: vec![ObjectIdentity::new("Acdf")],
                off_state: OffStateRecord {
                    button_position: Some(Coordinate::default()),
                    ..OffStateRecord::default()
                },
                ..AbilityRecord::default()
            }
        }

        pub(crate) fn game_record_factory() -> GameRecord {
            let unit = UnitRecord {
                kind: UnitKind::Worker,
                abilities: vec![ObjectIdentity::new("Adef")],
                commands: vec![ObjectIdentity::new("CmdStop")],
                ..UnitRecord::default()
            };
            let ability = Box::new(ability_record_factory());
            let upgrade = UpgradeRecord { maximum_level: 3 };
            let command = CommandRecord {
                default_button_position: Some(Coordinate::default()),
                ..CommandRecord::default()
            };
            let section_record = SectionHotkeysRecord {
                section: String::from("hfoo"),
                hotkey: Some(String::from("F")),
                ..SectionHotkeysRecord::default()
            };
            GameRecord {
                objects: vec![
                    object_record_factory("hfoo", DefinitionRecord::Unit { unit }),
                    object_record_factory("Adef", DefinitionRecord::Ability { ability }),
                    object_record_factory("Rhde", DefinitionRecord::Upgrade { upgrade }),
                    object_record_factory("stwp", DefinitionRecord::Item),
                    object_record_factory("CmdStop", DefinitionRecord::Command { command }),
                    ObjectRecord::default(),
                ],
                default_hotkeys: vec![section_record.clone()],
                localized_hotkeys: vec![section_record],
                system_hotkeys: vec![SystemHotkeyRecord {
                    section: ObjectIdentity::new("itm1"),
                    comment: String::from("Item 1"),
                    default_key_code: 49,
                    default_modifier: HotkeyModifier::Control,
                    class: SystemHotkeyClass::Game,
                }],
                talent_variants: vec![TalentVariantRecord {
                    talent: ObjectIdentity::new("AHhb"),
                    base_ability: ObjectIdentity::new("Adef"),
                }],
                unit_swaps: vec![UnitSwapRecord {
                    former_unit: ObjectIdentity::new("hmtt"),
                    replacement_unit: ObjectIdentity::new("hrtt"),
                }],
                mobile_commands: vec![ObjectIdentity::new("CmdStop")],
            }
        }
    }

    #[test]
    fn every_object_of_a_game_has_the_definition_of_its_kind() {
        let game_record = fixture::game_record_factory();

        let blueprint = CatalogBlueprint::from(game_record);

        let definitions = blueprint.objects.iter().map(Object::definition);
        let definitions: Vec<_> = definitions.collect();
        let core_kind = definitions[0].maybe_unit().map(|unit| unit.kind());
        let ability = definitions[1].maybe_ability().unwrap();
        let maximum_level = definitions[2]
            .maybe_upgrade()
            .map(|upgrade| upgrade.maximum_level());
        assert_eq!(core_kind, Some(keybind_core_unit::UnitKind::Worker));
        assert_eq!(ability.maximum_level(), 3);
        assert_eq!(ability.counterparts().len(), 1);
        assert!(ability.has_off_state());
        assert_eq!(maximum_level, Some(3));
        assert!(definitions[4].maybe_command().is_some());
        assert_eq!(
            *definitions[5],
            keybind_core_object::ObjectDefinition::default()
        );
    }

    #[test]
    fn a_game_contains_its_hotkeys_its_variants_and_its_swaps() {
        let game_record = fixture::game_record_factory();

        let blueprint = CatalogBlueprint::from(game_record);

        let replacement_unit = blueprint.unit_swaps[0].replacement_unit();
        assert_eq!(blueprint.default_hotkeys, blueprint.localized_hotkeys);
        assert_eq!(blueprint.default_hotkeys[0].maybe_hotkey(), Some("F"));
        assert_eq!(blueprint.system_hotkeys[0].default_key_code(), 49);
        assert_eq!(blueprint.talent_variants[0].base_ability().text(), "Adef");
        assert_eq!(replacement_unit.text(), "hrtt");
        assert_eq!(blueprint.mobile_commands[0].text(), "CmdStop");
    }
}
