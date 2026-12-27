use domain_driven_design_core::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use extraction_core_record::CatalogRecord;
use extraction_core_record::identity::{IdentityList, RecordIdentity};
use extraction_core_record::objects::object;
use extraction_core_record::objects::object::definition;
use extraction_core_record::system_hotkey;
use extraction_core_record::talent::TalentRecord;
use extraction_core_record::unit_swap;
use warcraft_infrastructure_catalog_source_json::document::CatalogDocument;
use warcraft_infrastructure_catalog_source_json::document::coordinate::CoordinateRecord;
use warcraft_infrastructure_catalog_source_json::document::gameplay_constants::GameplayConstantsRecord;
use warcraft_infrastructure_catalog_source_json::document::hotkey::section::SectionHotkeysRecord;
use warcraft_infrastructure_catalog_source_json::document::hotkey::system::SystemHotkeyRecord;
use warcraft_infrastructure_catalog_source_json::document::identity::IdentityRecords;
use warcraft_infrastructure_catalog_source_json::document::object::ObjectRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::DefinitionRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::ability::AbilityRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::ability::off_state::OffStateRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::command::CommandRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::item::ItemRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::unit::UnitRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::unit::combat::CombatRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::unit::hero::HeroRecord;
use warcraft_infrastructure_catalog_source_json::document::object::definition::upgrade::UpgradeRecord;
use warcraft_infrastructure_catalog_source_json::document::object::race::RaceRecord;
use warcraft_infrastructure_catalog_source_json::document::talent_variant::TalentVariantRecord;
use warcraft_infrastructure_catalog_source_json::document::unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct CatalogTranslation<'record> {
    record: &'record CatalogRecord,
}

impl Layer for CatalogTranslation<'_> {
    type Layer = InfrastructureLayer;
}

impl AntiCorruptionLayer for CatalogTranslation<'_> {}

impl<'record> From<&'record CatalogRecord> for CatalogTranslation<'record> {
    fn from(record: &'record CatalogRecord) -> Self {
        Self { record }
    }
}

impl<'record> CatalogTranslation<'record> {
    fn translate_identities(identities: &'record IdentityList) -> IdentityRecords<'record> {
        identities.into_iter().map(RecordIdentity::text).collect()
    }

    fn translate_unit(unit: &'record definition::unit::UnitRecord) -> UnitRecord<'record> {
        let definition::unit::UnitRecord {
            kind,
            construction_time,
            level,
            gold_cost,
            abilities,
            hero_abilities,
            researches,
            structures,
            trained_units,
            sold_items,
            sold_units,
            mode,
            editor_presence,
            editor_visibility,
            specialty,
            combat,
            hero_attributes,
        } = unit;
        UnitRecord {
            kind: *kind,
            construction_time: *construction_time,
            level: *level,
            gold_cost: *gold_cost,
            abilities: Self::translate_identities(abilities),
            hero_abilities: Self::translate_identities(hero_abilities),
            researches: Self::translate_identities(researches),
            structures: Self::translate_identities(structures),
            trained_units: Self::translate_identities(trained_units),
            sold_items: Self::translate_identities(sold_items),
            sold_units: Self::translate_identities(sold_units),
            mode: *mode,
            editor_presence: *editor_presence,
            editor_visibility: *editor_visibility,
            specialty: *specialty,
            combat: CombatRecord::from(*combat),
            hero_attributes: hero_attributes.map(HeroRecord::from),
        }
    }

    fn translate_ability(
        ability: &'record definition::ability::AbilityRecord,
    ) -> AbilityRecord<'record> {
        let definition::ability::AbilityRecord {
            maximum_level,
            class,
            cooldowns,
            evasion_chances,
            default_button_position,
            default_research_button_position,
            ubertip,
            research_ubertip,
            code,
            morph_unit,
            off_state,
        } = ability;
        AbilityRecord {
            maximum_level: *maximum_level,
            class: *class,
            cooldowns: cooldowns.map(|cooldown| cooldown.millisecond_count()),
            evasion_chances: evasion_chances.map(|evasion_chance| evasion_chance.permille()),
            default_button_position: default_button_position.map(CoordinateRecord::from),
            default_research_button_position: default_research_button_position
                .map(CoordinateRecord::from),
            ubertip: ubertip.clone(),
            research_ubertip: research_ubertip.clone(),
            code: code.as_ref().map(RecordIdentity::text),
            morph_unit: morph_unit.as_ref().map(RecordIdentity::text),
            off_state: OffStateRecord::from(off_state),
        }
    }

    fn translate_item(item: &'record definition::item::ItemRecord) -> ItemRecord<'record> {
        let definition::item::ItemRecord {
            class,
            abilities,
            cooldown_group,
        } = item;
        ItemRecord {
            class: *class,
            abilities: Self::translate_identities(abilities),
            cooldown_group: cooldown_group.as_ref().map(RecordIdentity::text),
        }
    }

    fn translate_definition(
        definition: &'record definition::DefinitionRecord,
    ) -> DefinitionRecord<'record> {
        match definition {
            definition::DefinitionRecord::Unit { unit } => {
                let unit_record = Self::translate_unit(unit);
                DefinitionRecord::from(unit_record)
            }
            definition::DefinitionRecord::Ability { ability } => {
                let ability_record = Self::translate_ability(ability);
                DefinitionRecord::from(ability_record)
            }
            definition::DefinitionRecord::Upgrade { upgrade } => {
                let upgrade_record = UpgradeRecord::from(*upgrade);
                DefinitionRecord::from(upgrade_record)
            }
            definition::DefinitionRecord::Item { item } => {
                let item_record = Self::translate_item(item);
                DefinitionRecord::from(item_record)
            }
            definition::DefinitionRecord::Command { command } => {
                let command_record = CommandRecord::from(command);
                DefinitionRecord::from(command_record)
            }
        }
    }

    fn translate_object(
        (identity, object): (&'record RecordIdentity, &'record object::ObjectRecord),
    ) -> ObjectRecord<'record> {
        let object::ObjectRecord {
            names,
            icons,
            race,
            definition,
            tips,
            ubertips,
            off_tip,
            off_ubertip,
            default_button_position,
            default_research_button_position,
        } = object;
        ObjectRecord {
            identity: identity.text(),
            names: names.clone(),
            icons: icons.clone(),
            race: race.map(RaceRecord::from),
            default_button_position: default_button_position.map(CoordinateRecord::from),
            default_research_button_position: default_research_button_position
                .map(CoordinateRecord::from),
            tip_levels: tips.clone(),
            ubertip_levels: ubertips.clone(),
            off_tip: off_tip.clone(),
            off_ubertip: off_ubertip.clone(),
            definition: Self::translate_definition(definition),
        }
    }

    fn translate_system_hotkey(
        system_hotkey: &'record system_hotkey::SystemHotkeyRecord,
    ) -> SystemHotkeyRecord<'record> {
        let system_hotkey::SystemHotkeyRecord {
            section,
            comment,
            default_key_code,
            default_modifier,
            class,
        } = system_hotkey;
        SystemHotkeyRecord {
            section: section.text(),
            comment: comment.clone(),
            default_key_code: *default_key_code,
            default_modifier: *default_modifier,
            class: *class,
        }
    }

    fn translate_talent(talent_record: &'record TalentRecord) -> TalentVariantRecord<'record> {
        let TalentRecord {
            talent,
            base_ability,
        } = talent_record;
        TalentVariantRecord {
            talent: talent.text(),
            base_ability: base_ability.text(),
        }
    }

    fn translate_unit_swap(
        unit_swap: &'record unit_swap::UnitSwapRecord,
    ) -> UnitSwapRecord<'record> {
        let unit_swap::UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = unit_swap;
        UnitSwapRecord {
            former_unit: former_unit.text(),
            replacement_unit: replacement_unit.text(),
        }
    }
}

impl<'record> From<CatalogTranslation<'record>> for CatalogDocument<'record> {
    fn from(translation: CatalogTranslation<'record>) -> Self {
        let CatalogRecord {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talents,
            unit_tiers,
            unit_swaps,
            gameplay_constants,
        } = translation.record;
        let object_records = objects
            .into_iter()
            .map(CatalogTranslation::translate_object);
        let default_records = default_hotkeys.iter().map(SectionHotkeysRecord::from);
        let localized_records = localized_hotkeys.iter().map(SectionHotkeysRecord::from);
        let system_records = system_hotkeys
            .iter()
            .map(CatalogTranslation::translate_system_hotkey);
        let talent_records = talents.iter().map(CatalogTranslation::translate_talent);
        let tier_records = unit_tiers
            .iter()
            .map(CatalogTranslation::translate_identities);
        let swap_records = unit_swaps
            .iter()
            .map(CatalogTranslation::translate_unit_swap);
        Self {
            objects: object_records.collect(),
            default_hotkeys: default_records.collect(),
            localized_hotkeys: localized_records.collect(),
            system_hotkeys: system_records.collect(),
            talent_variants: talent_records.collect(),
            unit_tiers: tier_records.collect(),
            unit_swaps: swap_records.collect(),
            gameplay_constants: GameplayConstantsRecord::from(gameplay_constants),
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use extraction_core_record::CatalogRecord;
        use extraction_core_record::identity::{IdentityList, RecordIdentity};
        use extraction_core_record::objects::ObjectRecords;
        use extraction_core_record::objects::object::ObjectRecord;
        use extraction_core_record::objects::object::definition::DefinitionRecord;
        use extraction_core_record::objects::object::definition::ability::AbilityRecord;
        use extraction_core_record::objects::object::definition::item::ItemRecord;
        use extraction_core_record::objects::object::definition::unit::UnitRecord;
        use extraction_core_record::system_hotkey::SystemHotkeyRecord;
        use extraction_core_record::talent::TalentRecord;
        use extraction_core_record::unit_swap::UnitSwapRecord;
        use warcraft_core_ability::{AbilityClass, OffState, OffStateBlueprint};
        use warcraft_core_command::{CommandBlueprint, CommandDefinition};
        use warcraft_core_hotkey::{
            HotkeyModifier, SectionHotkeys, SectionHotkeysBlueprint, SystemHotkeyClass,
        };
        use warcraft_core_item::ItemClass;
        use warcraft_core_quantity::{Chance, Cooldown};
        use warcraft_core_race::Race;
        use warcraft_core_unit::{
            EditorPresence, EditorVisibility, HeroAttributes, UnitCombat, UnitCombatBlueprint,
            UnitKind, UnitMode, UnitSpecialty,
        };
        use warcraft_core_upgrade::UpgradeDefinition;

        fn object_factory(
            (identity_text, definition): (&str, DefinitionRecord),
        ) -> (RecordIdentity, ObjectRecord) {
            let object = ObjectRecord {
                names: vec![String::from("Footman")],
                icons: vec![String::from("commandbuttons/btnfootman.blp")],
                race: Some(Race::Human),
                definition,
                tips: vec![String::from("Train")],
                ubertips: vec![String::from("Trains.")],
                off_tip: Some(String::from("Stop")),
                off_ubertip: Some(String::from("Stops.")),
                default_button_position: "0,0".parse().ok(),
                default_research_button_position: "1,0".parse().ok(),
            };
            (RecordIdentity::from(identity_text), object)
        }

        fn identities_factory(identity_text: &str) -> IdentityList {
            let identity = RecordIdentity::from(identity_text);
            IdentityList::from_iter([identity])
        }

        pub(crate) fn catalog_record_factory() -> CatalogRecord {
            let unit = UnitRecord {
                kind: UnitKind::Structure,
                construction_time: 60,
                level: 2,
                gold_cost: 135,
                abilities: identities_factory("Adef"),
                hero_abilities: identities_factory("AHhb"),
                researches: identities_factory("Rhme"),
                structures: identities_factory("hbar"),
                trained_units: identities_factory("hkni"),
                sold_items: identities_factory("afac"),
                sold_units: identities_factory("nmer"),
                mode: UnitMode::Campaign,
                editor_presence: EditorPresence::Absence,
                editor_visibility: EditorVisibility::Concealment,
                specialty: UnitSpecialty::Specialty,
                combat: UnitCombat::from(UnitCombatBlueprint {
                    hit_points: 420,
                    ..UnitCombatBlueprint::default()
                }),
                hero_attributes: Some(HeroAttributes::default()),
            };
            let ability = AbilityRecord {
                maximum_level: 1,
                class: AbilityClass::Ultimate,
                cooldowns: [9000, 0, 0, 0, 0].map(Cooldown::from),
                evasion_chances: [100, 0, 0, 0, 0].map(Chance::from),
                default_button_position: "0,2".parse().ok(),
                default_research_button_position: "1,2".parse().ok(),
                ubertip: Some(String::from("Defends.")),
                research_ubertip: Some(String::from("Teaches defense.")),
                code: Some(RecordIdentity::from("Adef")),
                morph_unit: Some(RecordIdentity::from("hfoo")),
                off_state: OffState::from(OffStateBlueprint {
                    tip: Some(String::from("Stop")),
                    ..OffStateBlueprint::default()
                }),
            };
            let item = ItemRecord {
                class: ItemClass::Artifact,
                abilities: identities_factory("AIar"),
                cooldown_group: Some(RecordIdentity::from("AEar")),
            };
            let upgrade = UpgradeDefinition::from(3);
            let command = CommandDefinition::from(CommandBlueprint {
                tip: Some(String::from("Attack")),
                ..CommandBlueprint::default()
            });
            let objects = [
                ("hfoo", DefinitionRecord::from(unit)),
                ("Adef", DefinitionRecord::from(ability)),
                ("afac", DefinitionRecord::from(item)),
                ("Rhme", DefinitionRecord::from(upgrade)),
                ("CmdAttack", DefinitionRecord::from(command)),
            ];
            let hotkeys = SectionHotkeys::from(SectionHotkeysBlueprint {
                section: String::from("hfoo"),
                hotkey: Some(String::from("F")),
                ..SectionHotkeysBlueprint::default()
            });
            CatalogRecord {
                objects: ObjectRecords::from_iter(objects.map(object_factory)),
                default_hotkeys: vec![hotkeys.clone()],
                localized_hotkeys: vec![hotkeys],
                system_hotkeys: vec![SystemHotkeyRecord {
                    section: RecordIdentity::from("itm1"),
                    comment: String::from("Item slot 1"),
                    default_key_code: 103,
                    default_modifier: HotkeyModifier::Alt,
                    class: SystemHotkeyClass::Game,
                }],
                talents: vec![TalentRecord {
                    talent: RecordIdentity::from("AHa1"),
                    base_ability: RecordIdentity::from("AHas"),
                }],
                unit_tiers: vec![identities_factory("hwat")],
                unit_swaps: vec![UnitSwapRecord {
                    former_unit: RecordIdentity::from("hmtt"),
                    replacement_unit: RecordIdentity::from("hrtt"),
                }],
                ..CatalogRecord::default()
            }
        }
    }

    #[test]
    fn every_part_of_the_record_is_in_the_document() {
        let record = fixture::catalog_record_factory();
        let translation = CatalogTranslation::from(&record);

        let document = CatalogDocument::from(translation);

        let mut bytes: Vec<u8> = Vec::new();
        document.try_serialize_document(&mut bytes).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let fields = r#""names":["Footman"],"icons":["commandbuttons/btnfootman.blp"],"race":"human","default_button_position":"0,0","default_research_button_position":"1,0","tip_levels":["Train"],"ubertip_levels":["Trains."],"off_tip":"Stop","off_ubertip":"Stops.""#;
        let ability = r#"{"ability":{"maximum_level":1,"class":"ultimate","cooldowns":[9000,0,0,0,0],"evasion_chances":[100,0,0,0,0],"default_button_position":"0,2","default_research_button_position":"1,2","ubertip":"Defends.","research_ubertip":"Teaches defense.","code":"Adef","morph_unit":"hfoo","off_state":{"tip":"Stop"}}}"#;
        let item = r#"{"item":{"class":"artifact","abilities":["AIar"],"cooldown_group":"AEar"}}"#;
        let command = r#"{"command":{"tip":"Attack"}}"#;
        let unit = r#"{"unit":{"kind":"structure","construction_time":60,"level":2,"gold_cost":135,"abilities":["Adef"],"hero_abilities":["AHhb"],"researches":["Rhme"],"structures":["hbar"],"trained_units":["hkni"],"sold_items":["afac"],"sold_units":["nmer"],"mode":"campaign","editor_presence":"absence","editor_visibility":"concealment","specialty":"specialty","combat":{"hit_points":420},"hero_attributes":{"primary_attribute":"strength"}}}"#;
        let upgrade = r#"{"upgrade":{"maximum_level":3}}"#;
        let expectation = [
            String::from("{"),
            String::from(r#""objects":["#),
            format!(r#"{{"identity":"Adef",{fields},"definition":{ability}}},"#),
            format!(r#"{{"identity":"afac",{fields},"definition":{item}}},"#),
            format!(r#"{{"identity":"CmdAttack",{fields},"definition":{command}}},"#),
            format!(r#"{{"identity":"hfoo",{fields},"definition":{unit}}},"#),
            format!(r#"{{"identity":"Rhme",{fields},"definition":{upgrade}}}"#),
            String::from("],"),
            String::from(r#""default_hotkeys":["#),
            String::from(r#"{"section":"hfoo","hotkey":"F"}"#),
            String::from("],"),
            String::from(r#""localized_hotkeys":["#),
            String::from(r#"{"section":"hfoo","hotkey":"F"}"#),
            String::from("],"),
            String::from(r#""system_hotkeys":["#),
            String::from(
                r#"{"section":"itm1","comment":"Item slot 1","default_key_code":103,"default_modifier":"alt","class":"game"}"#,
            ),
            String::from("],"),
            String::from(r#""talent_variants":["#),
            String::from(r#"{"talent":"AHa1","base_ability":"AHas"}"#),
            String::from("],"),
            String::from(r#""unit_tiers":["#),
            String::from(r#"["hwat"]"#),
            String::from("],"),
            String::from(r#""unit_swaps":["#),
            String::from(r#"{"former_unit":"hmtt","replacement_unit":"hrtt"}"#),
            String::from("],"),
        ];
        let lines: Vec<&str> = text.lines().take(expectation.len()).collect();
        assert_eq!(lines, expectation);
    }
}
