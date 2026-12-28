pub(crate) mod coordinate;
pub(crate) mod object;
pub(crate) mod system_hotkey;

use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use keybind_application::game::record::GameRecord;
use keybind_application::game::record::object::ObjectRecord;
use keybind_application::game::record::section_hotkeys::SectionHotkeysRecord;
use keybind_application::game::record::system_hotkey::SystemHotkeyRecord;
use keybind_application::game::record::talent_variant::TalentVariantRecord;
use keybind_application::game::record::unit_swap::UnitSwapRecord;
use keybind_application::identity::ObjectIdentity;
use object::ObjectTranslation;
use system_hotkey::SystemHotkeyTranslation;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::CatalogRecord;
use warcraft_application::catalog::record::hotkey::section;
use warcraft_application::catalog::record::{talent_variant, unit_swap};
use warcraft_application::identity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct GameTranslation<'catalog> {
    catalog: &'catalog Catalog,
    catalog_record: CatalogRecord<'static>,
}

impl Layer for GameTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for GameTranslation<'_> {}

impl<'catalog> From<(&'catalog Catalog, CatalogRecord<'static>)> for GameTranslation<'catalog> {
    fn from((catalog, catalog_record): (&'catalog Catalog, CatalogRecord<'static>)) -> Self {
        Self {
            catalog,
            catalog_record,
        }
    }
}

impl GameTranslation<'_> {
    pub(crate) fn translate_identities(
        identities: impl IntoIterator<Item = identity::ObjectIdentity>,
    ) -> Vec<ObjectIdentity> {
        let texts = identities.into_iter().map(|identity| identity.text());
        texts.map(ObjectIdentity::from).collect()
    }

    fn translate_section_hotkeys(
        section_hotkeys: section::SectionHotkeysRecord,
    ) -> SectionHotkeysRecord {
        let section::SectionHotkeysRecord {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = section_hotkeys;
        SectionHotkeysRecord {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        }
    }

    fn translate_talent_variant(
        talent_variant: talent_variant::TalentVariantRecord<'static>,
    ) -> TalentVariantRecord {
        let talent_variant::TalentVariantRecord {
            talent,
            base_ability,
        } = talent_variant;
        TalentVariantRecord {
            talent: ObjectIdentity::from(talent),
            base_ability: ObjectIdentity::from(base_ability),
        }
    }

    fn translate_unit_swap(unit_swap: unit_swap::UnitSwapRecord<'static>) -> UnitSwapRecord {
        let unit_swap::UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = unit_swap;
        UnitSwapRecord {
            former_unit: ObjectIdentity::from(former_unit),
            replacement_unit: ObjectIdentity::from(replacement_unit),
        }
    }
}

impl From<GameTranslation<'_>> for GameRecord {
    fn from(translation: GameTranslation<'_>) -> Self {
        let GameTranslation {
            catalog,
            catalog_record,
        } = translation;
        let CatalogRecord {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talent_variants,
            unit_tiers: _,
            unit_swaps,
            gameplay_constants: _,
        } = catalog_record;
        let object_records = objects.into_iter().map(|object_record| {
            let object_translation = ObjectTranslation::from((catalog, object_record));
            ObjectRecord::from(object_translation)
        });
        let default_records = default_hotkeys
            .into_iter()
            .map(GameTranslation::translate_section_hotkeys);
        let localized_records = localized_hotkeys
            .into_iter()
            .map(GameTranslation::translate_section_hotkeys);
        let system_records = system_hotkeys
            .into_iter()
            .map(SystemHotkeyTranslation::from)
            .map(SystemHotkeyRecord::from);
        let variant_records = talent_variants
            .into_iter()
            .map(GameTranslation::translate_talent_variant);
        let swap_records = unit_swaps
            .into_iter()
            .map(GameTranslation::translate_unit_swap);
        Self {
            objects: object_records.collect(),
            default_hotkeys: default_records.collect(),
            localized_hotkeys: localized_records.collect(),
            system_hotkeys: system_records.collect(),
            talent_variants: variant_records.collect(),
            unit_swaps: swap_records.collect(),
            mobile_commands: GameTranslation::translate_identities(catalog.mobile_commands()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;
        use warcraft_application::catalog::record::object;
        use warcraft_application::catalog::record::object::definition::DefinitionRecord;
        use warcraft_application::catalog::record::object::definition::command::CommandRecord;

        pub(super) fn catalog_record_factory() -> CatalogRecord<'static> {
            let command = CommandRecord::default();
            let section_hotkeys = section::SectionHotkeysRecord {
                section: String::from("hfoo"),
                hotkey: Some(String::from("F")),
                ..section::SectionHotkeysRecord::default()
            };
            CatalogRecord {
                objects: vec![object::ObjectRecord {
                    identity: "CmdMove",
                    definition: DefinitionRecord::Command { command },
                    ..object::ObjectRecord::default()
                }],
                default_hotkeys: vec![section_hotkeys.clone()],
                localized_hotkeys: vec![section_hotkeys],
                talent_variants: vec![talent_variant::TalentVariantRecord {
                    talent: "AHta",
                    base_ability: "AHtb",
                }],
                unit_swaps: vec![unit_swap::UnitSwapRecord {
                    former_unit: "ohun",
                    replacement_unit: "otbk",
                }],
                ..CatalogRecord::default()
            }
        }
    }

    #[test]
    fn a_game_contains_what_the_catalog_answers_about_its_objects() {
        let catalog_record = fixture::catalog_record_factory();

        let catalog = Catalog::from(catalog_record.clone());
        let game_translation = GameTranslation::from((&catalog, catalog_record));
        let game_record = GameRecord::from(game_translation);

        let talent_variant = TalentVariantRecord {
            talent: ObjectIdentity::new("AHta"),
            base_ability: ObjectIdentity::new("AHtb"),
        };
        let unit_swap = UnitSwapRecord {
            former_unit: ObjectIdentity::new("ohun"),
            replacement_unit: ObjectIdentity::new("otbk"),
        };
        let move_command = ObjectIdentity::new("CmdMove");
        assert_eq!(game_record.objects[0].identity, move_command);
        assert_eq!(game_record.default_hotkeys[0].section, "hfoo");
        assert_eq!(game_record.localized_hotkeys, game_record.default_hotkeys);
        assert_eq!(game_record.talent_variants, [talent_variant]);
        assert_eq!(game_record.unit_swaps, [unit_swap]);
        assert!(game_record.mobile_commands.contains(&move_command));
    }
}
