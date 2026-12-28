pub(crate) mod coordinate;
pub(crate) mod gameplay_constants;
pub(crate) mod object;
pub(crate) mod system_hotkey;

use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::catalog_destination::record::CatalogRecord;
use extraction_application::catalog_destination::record::section_hotkeys::SectionHotkeys;
use extraction_application::catalog_destination::record::{talent, unit_swap};
use gameplay_constants::GameplayConstantsTranslation;
use object::ObjectTranslation;
use system_hotkey::SystemHotkeyTranslation;
use warcraft_application::catalog;
use warcraft_application::catalog::record::gameplay_constants::GameplayConstantsRecord;
use warcraft_application::catalog::record::hotkey::section::SectionHotkeysRecord;
use warcraft_application::catalog::record::hotkey::system::SystemHotkeyRecord;
use warcraft_application::catalog::record::object::ObjectRecord;
use warcraft_application::catalog::record::talent_variant::TalentVariantRecord;
use warcraft_application::catalog::record::unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CatalogTranslation<'record> {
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
    fn translate_section_hotkeys(section_hotkeys: &SectionHotkeys) -> SectionHotkeysRecord {
        let SectionHotkeys {
            section,
            hotkey,
            off_hotkey,
            research_hotkey,
        } = section_hotkeys;
        SectionHotkeysRecord {
            section: section.clone(),
            hotkey: hotkey.clone(),
            off_hotkey: off_hotkey.clone(),
            research_hotkey: research_hotkey.clone(),
        }
    }

    fn translate_talent(
        talent_record: &'record talent::TalentRecord,
    ) -> TalentVariantRecord<'record> {
        let talent::TalentRecord {
            talent,
            base_ability,
        } = talent_record;
        TalentVariantRecord {
            talent,
            base_ability,
        }
    }

    fn translate_unit_tier(unit_tier: &'record [String]) -> Vec<&'record str> {
        unit_tier.iter().map(String::as_str).collect()
    }

    fn translate_unit_swap(
        unit_swap: &'record unit_swap::UnitSwapRecord,
    ) -> UnitSwapRecord<'record> {
        let unit_swap::UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = unit_swap;
        UnitSwapRecord {
            former_unit,
            replacement_unit,
        }
    }
}

impl<'record> From<CatalogTranslation<'record>> for catalog::record::CatalogRecord<'record> {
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
            .iter()
            .map(ObjectTranslation::from)
            .map(ObjectRecord::from);
        let default_records = default_hotkeys
            .iter()
            .map(CatalogTranslation::translate_section_hotkeys);
        let localized_records = localized_hotkeys
            .iter()
            .map(CatalogTranslation::translate_section_hotkeys);
        let system_records = system_hotkeys
            .iter()
            .map(SystemHotkeyTranslation::from)
            .map(SystemHotkeyRecord::from);
        let talent_records = talents.iter().map(CatalogTranslation::translate_talent);
        let tier_records = unit_tiers
            .iter()
            .map(Vec::as_slice)
            .map(CatalogTranslation::translate_unit_tier);
        let swap_records = unit_swaps
            .iter()
            .map(CatalogTranslation::translate_unit_swap);
        let constants = GameplayConstantsTranslation::from(*gameplay_constants);
        Self {
            objects: object_records.collect(),
            default_hotkeys: default_records.collect(),
            localized_hotkeys: localized_records.collect(),
            system_hotkeys: system_records.collect(),
            talent_variants: talent_records.collect(),
            unit_tiers: tier_records.collect(),
            unit_swaps: swap_records.collect(),
            gameplay_constants: GameplayConstantsRecord::from(constants),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use extraction_application::catalog_destination::record::tests::fixture::catalog_record_factory;
    use warcraft_application::ability::AbilityClass;
    use warcraft_application::catalog::record::gameplay_constants::bonus::agility::AgilityBonusesRecord;
    use warcraft_application::catalog::record::gameplay_constants::bonus::intelligence::IntelligenceBonusesRecord;
    use warcraft_application::catalog::record::gameplay_constants::bonus::strength::StrengthBonusesRecord;
    use warcraft_application::catalog::record::gameplay_constants::damage_matrix::DamageMatrixRecord;
    use warcraft_application::catalog::record::object::definition::DefinitionRecord;
    use warcraft_application::catalog::record::object::definition::ability::AbilityRecord;
    use warcraft_application::catalog::record::object::definition::ability::off_state::OffStateRecord;
    use warcraft_application::catalog::record::object::definition::command::CommandRecord;
    use warcraft_application::catalog::record::object::definition::item::ItemRecord;
    use warcraft_application::catalog::record::object::definition::unit::UnitRecord;
    use warcraft_application::catalog::record::object::definition::unit::combat::CombatRecord;
    use warcraft_application::catalog::record::object::definition::unit::combat::attack::AttackRecord;
    use warcraft_application::catalog::record::object::definition::unit::hero::HeroRecord;
    use warcraft_application::catalog::record::object::definition::unit::hero::base::AttributeBaseRecord;
    use warcraft_application::catalog::record::object::definition::unit::hero::growth::AttributeGrowthRecord;
    use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
    use warcraft_application::catalog::record::object::definition::upgrade::UpgradeRecord;
    use warcraft_application::combat::{AttackType, DefenseType, WeaponType};
    use warcraft_application::grid::{Column, Coordinate, Row};
    use warcraft_application::hotkey::{HotkeyModifier, SystemHotkeyClass};
    use warcraft_application::item::ItemClass;
    use warcraft_application::race::Race;
    use warcraft_application::unit::editor::{EditorPresence, EditorVisibility};
    use warcraft_application::unit::{
        PrimaryAttribute, RegenerationType, UnitKind, UnitMode, UnitSpecialty,
    };

    mod fixture {
        use super::*;

        pub(super) fn catalog_factory() -> catalog::record::CatalogRecord<'static> {
            let definitions = [
                ("Adef", DefinitionRecord::from(ability_factory())),
                ("afac", DefinitionRecord::from(item_factory())),
                ("CmdAttack", DefinitionRecord::from(command_factory())),
                ("hfoo", DefinitionRecord::from(unit_factory())),
                (
                    "Rhme",
                    DefinitionRecord::from(UpgradeRecord { maximum_level: 3 }),
                ),
            ];
            catalog::record::CatalogRecord {
                objects: definitions.map(object_factory).to_vec(),
                default_hotkeys: vec![section_hotkeys_factory("F")],
                localized_hotkeys: vec![section_hotkeys_factory("G")],
                system_hotkeys: vec![SystemHotkeyRecord {
                    section: "itm1",
                    comment: String::from("Item slot 1"),
                    default_key_code: 103,
                    default_modifier: HotkeyModifier::Alt,
                    class: SystemHotkeyClass::Game,
                }],
                talent_variants: vec![TalentVariantRecord {
                    talent: "AHa1",
                    base_ability: "AHas",
                }],
                unit_tiers: vec![vec!["hwat", "hwt2"]],
                unit_swaps: vec![UnitSwapRecord {
                    former_unit: "hmtt",
                    replacement_unit: "hrtt",
                }],
                gameplay_constants: gameplay_constants_factory(),
            }
        }

        fn object_factory(
            (identity, definition): (&'static str, DefinitionRecord<'static>),
        ) -> ObjectRecord<'static> {
            ObjectRecord {
                identity,
                names: vec![String::from("Footman")],
                icons: vec![String::from("commandbuttons/btnfootman.blp")],
                race: Some(Race::Human),
                default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Bottom))),
                default_research_button_position: Some(Coordinate::from((
                    Column::RightEdge,
                    Row::Middle,
                ))),
                tip_levels: vec![String::from("Train")],
                ubertip_levels: vec![String::from("Trains.")],
                off_tip: Some(String::from("Stop")),
                off_ubertip: Some(String::from("Stops.")),
                definition,
            }
        }

        fn section_hotkeys_factory(hotkey: &str) -> SectionHotkeysRecord {
            SectionHotkeysRecord {
                section: String::from("hfoo"),
                hotkey: Some(String::from(hotkey)),
                off_hotkey: Some(String::from("U")),
                research_hotkey: Some(String::from("R")),
            }
        }

        fn unit_factory() -> UnitRecord<'static> {
            UnitRecord {
                kind: UnitKind::Structure,
                construction_time: 60,
                level: 2,
                gold_cost: 135,
                abilities: vec!["Adef"],
                hero_abilities: vec!["AHhb"],
                researches: vec!["Rhme"],
                structures: vec!["hbar"],
                trained_units: vec!["hkni"],
                sold_items: vec!["afac"],
                sold_units: vec!["nmer"],
                mode: UnitMode::Campaign,
                editor_presence: EditorPresence::Absence,
                editor_visibility: EditorVisibility::Concealment,
                specialty: UnitSpecialty::Specialty,
                combat: CombatRecord {
                    hit_points: 420,
                    hit_point_regeneration: 250,
                    regeneration_type: RegenerationType::Night,
                    armor: -2000,
                    defense_type: DefenseType::HeavyArmor,
                    attack: Some(AttackRecord {
                        minimum_damage: 12,
                        maximum_damage: 13,
                        range: 90,
                        cooldown: 1350,
                        attack_type: AttackType::NormalAttack,
                        weapon_type: WeaponType::Missile,
                    }),
                    mana_pool: Some(ManaPoolRecord {
                        mana: 200,
                        regeneration: 667,
                    }),
                },
                hero_attributes: Some(HeroRecord {
                    primary_attribute: PrimaryAttribute::Agility,
                    base: AttributeBaseRecord {
                        strength: 22,
                        agility: 13,
                        intelligence: 17,
                    },
                    growth: AttributeGrowthRecord {
                        strength: 2700,
                        agility: 1500,
                        intelligence: 1800,
                    },
                    mana_pool: ManaPoolRecord {
                        mana: 255,
                        regeneration: 10,
                    },
                }),
            }
        }

        fn ability_factory() -> AbilityRecord<'static> {
            AbilityRecord {
                maximum_level: 1,
                class: AbilityClass::Ultimate,
                cooldowns: [9000, 0, 0, 0, 0],
                evasion_chances: [100, 0, 0, 0, 0],
                default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                default_research_button_position: Some(Coordinate::from((
                    Column::RightCenter,
                    Row::Top,
                ))),
                ubertip: Some(String::from("Defends.")),
                research_ubertip: Some(String::from("Teaches defense.")),
                code: Some("Adfn"),
                morph_unit: Some("hfoo"),
                off_state: OffStateRecord {
                    button_position: Some(Coordinate::default()),
                    tip: Some(String::from("Stop")),
                    ubertip: Some(String::from("Ends.")),
                    icon: Some(String::from("off.blp")),
                },
            }
        }

        fn item_factory() -> ItemRecord<'static> {
            ItemRecord {
                class: ItemClass::Artifact,
                abilities: vec!["AIar"],
                cooldown_group: Some("AEar"),
            }
        }

        fn command_factory() -> CommandRecord {
            CommandRecord {
                default_button_position: Some(Coordinate::default()),
                tip: Some(String::from("Attack")),
                ubertip: Some(String::from("Attacks.")),
            }
        }

        fn gameplay_constants_factory() -> GameplayConstantsRecord {
            GameplayConstantsRecord {
                strength_bonuses: StrengthBonusesRecord {
                    attack_bonus: 1,
                    hit_point_bonus: 2,
                    regeneration_bonus: 3,
                },
                intelligence_bonuses: IntelligenceBonusesRecord {
                    mana_bonus: 4,
                    regeneration_bonus: 5,
                },
                agility_bonuses: AgilityBonusesRecord {
                    defense_bonus: 6,
                    attack_speed_bonus: 7,
                },
                maximum_hero_level: 8,
                damage_matrix: DamageMatrixRecord {
                    normal_attack: [11; 8],
                    pierce_attack: [12; 8],
                    siege_attack: [13; 8],
                    magic_attack: [14; 8],
                    chaos_attack: [15; 8],
                    spell_attack: [16; 8],
                    hero_attack: [17; 8],
                },
            }
        }
    }

    #[test]
    fn every_part_of_the_record_is_in_the_translation() {
        let record = catalog_record_factory();
        let translation = CatalogTranslation::from(&record);

        let catalog_record = catalog::record::CatalogRecord::from(translation);

        assert_eq!(catalog_record, fixture::catalog_factory());
    }
}
