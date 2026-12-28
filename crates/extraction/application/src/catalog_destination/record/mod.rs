pub mod coordinate;
pub mod gameplay_constants;
pub mod object;
pub mod race;
pub mod section_hotkeys;
pub mod system_hotkey;
pub mod talent;
pub mod unit_swap;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use gameplay_constants::GameplayConstants;
use object::ObjectRecord;
use section_hotkeys::SectionHotkeys;
use system_hotkey::SystemHotkeyRecord;
use talent::TalentRecord;
use unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatalogRecord {
    pub objects: Vec<ObjectRecord>,
    pub default_hotkeys: Vec<SectionHotkeys>,
    pub localized_hotkeys: Vec<SectionHotkeys>,
    pub system_hotkeys: Vec<SystemHotkeyRecord>,
    pub talents: Vec<TalentRecord>,
    pub unit_tiers: Vec<Vec<String>>,
    pub unit_swaps: Vec<UnitSwapRecord>,
    pub gameplay_constants: GameplayConstants,
}

impl Layer for CatalogRecord {
    type Layer = ApplicationLayer;
}

impl From<extraction_core_record::CatalogRecord> for CatalogRecord {
    fn from(record: extraction_core_record::CatalogRecord) -> Self {
        let extraction_core_record::CatalogRecord {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talents,
            unit_tiers,
            unit_swaps,
            gameplay_constants,
        } = record;
        let unit_tiers = unit_tiers
            .into_iter()
            .map(|identities| identities.into_iter().map(String::from).collect());
        Self {
            objects: objects.into_iter().map(ObjectRecord::from).collect(),
            default_hotkeys: default_hotkeys
                .into_iter()
                .map(SectionHotkeys::from)
                .collect(),
            localized_hotkeys: localized_hotkeys
                .into_iter()
                .map(SectionHotkeys::from)
                .collect(),
            system_hotkeys: system_hotkeys
                .into_iter()
                .map(SystemHotkeyRecord::from)
                .collect(),
            talents: talents.into_iter().map(TalentRecord::from).collect(),
            unit_tiers: unit_tiers.collect(),
            unit_swaps: unit_swaps.into_iter().map(UnitSwapRecord::from).collect(),
            gameplay_constants: GameplayConstants::from(gameplay_constants),
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use extraction_core_record::tests::fixture::catalog_record_factory as content_factory;

    pub mod fixture {
        use crate::catalog_destination::record::CatalogRecord;
        use crate::catalog_destination::record::coordinate::Coordinate;
        use crate::catalog_destination::record::coordinate::column::Column;
        use crate::catalog_destination::record::coordinate::row::Row;
        use crate::catalog_destination::record::gameplay_constants::GameplayConstants;
        use crate::catalog_destination::record::gameplay_constants::bonuses::agility::AgilityBonuses;
        use crate::catalog_destination::record::gameplay_constants::bonuses::intelligence::IntelligenceBonuses;
        use crate::catalog_destination::record::gameplay_constants::bonuses::strength::StrengthBonuses;
        use crate::catalog_destination::record::gameplay_constants::damage_matrix::DamageMatrix;
        use crate::catalog_destination::record::object::ObjectRecord;
        use crate::catalog_destination::record::object::definition::DefinitionRecord;
        use crate::catalog_destination::record::object::definition::ability::AbilityRecord;
        use crate::catalog_destination::record::object::definition::ability::class::AbilityClass;
        use crate::catalog_destination::record::object::definition::ability::off_state::OffState;
        use crate::catalog_destination::record::object::definition::command::CommandRecord;
        use crate::catalog_destination::record::object::definition::item::ItemRecord;
        use crate::catalog_destination::record::object::definition::item::class::ItemClass;
        use crate::catalog_destination::record::object::definition::unit::UnitRecord;
        use crate::catalog_destination::record::object::definition::unit::combat::UnitCombat;
        use crate::catalog_destination::record::object::definition::unit::combat::attack::UnitAttack;
        use crate::catalog_destination::record::object::definition::unit::combat::attack::attack_type::AttackType;
        use crate::catalog_destination::record::object::definition::unit::combat::attack::weapon_type::WeaponType;
        use crate::catalog_destination::record::object::definition::unit::combat::defense_type::DefenseType;
        use crate::catalog_destination::record::object::definition::unit::combat::regeneration_type::RegenerationType;
        use crate::catalog_destination::record::object::definition::unit::editor::presence::EditorPresence;
        use crate::catalog_destination::record::object::definition::unit::editor::visibility::EditorVisibility;
        use crate::catalog_destination::record::object::definition::unit::hero::HeroAttributes;
        use crate::catalog_destination::record::object::definition::unit::hero::base::AttributeBase;
        use crate::catalog_destination::record::object::definition::unit::hero::growth::AttributeGrowth;
        use crate::catalog_destination::record::object::definition::unit::hero::primary_attribute::PrimaryAttribute;
        use crate::catalog_destination::record::object::definition::unit::kind::UnitKind;
        use crate::catalog_destination::record::object::definition::unit::mana_pool::ManaPool;
        use crate::catalog_destination::record::object::definition::unit::mode::UnitMode;
        use crate::catalog_destination::record::object::definition::unit::specialty::UnitSpecialty;
        use crate::catalog_destination::record::object::definition::upgrade::UpgradeRecord;
        use crate::catalog_destination::record::race::Race;
        use crate::catalog_destination::record::section_hotkeys::SectionHotkeys;
        use crate::catalog_destination::record::system_hotkey::SystemHotkeyRecord;
        use crate::catalog_destination::record::system_hotkey::class::SystemHotkeyClass;
        use crate::catalog_destination::record::system_hotkey::modifier::HotkeyModifier;
        use crate::catalog_destination::record::talent::TalentRecord;
        use crate::catalog_destination::record::unit_swap::UnitSwapRecord;

        pub fn catalog_record_factory() -> CatalogRecord {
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
            CatalogRecord {
                objects: definitions.map(object_factory).to_vec(),
                default_hotkeys: vec![section_hotkeys_factory("F")],
                localized_hotkeys: vec![section_hotkeys_factory("G")],
                system_hotkeys: vec![SystemHotkeyRecord {
                    section: String::from("itm1"),
                    comment: String::from("Item slot 1"),
                    default_key_code: 103,
                    default_modifier: HotkeyModifier::Alt,
                    class: SystemHotkeyClass::Game,
                }],
                talents: vec![TalentRecord {
                    talent: String::from("AHa1"),
                    base_ability: String::from("AHas"),
                }],
                unit_tiers: vec![vec![String::from("hwat"), String::from("hwt2")]],
                unit_swaps: vec![UnitSwapRecord {
                    former_unit: String::from("hmtt"),
                    replacement_unit: String::from("hrtt"),
                }],
                gameplay_constants: gameplay_constants_factory(),
            }
        }

        fn object_factory((identity_text, definition): (&str, DefinitionRecord)) -> ObjectRecord {
            ObjectRecord {
                identity: String::from(identity_text),
                names: vec![String::from("Footman")],
                icons: vec![String::from("commandbuttons/btnfootman.blp")],
                race: Some(Race::Human),
                definition,
                tips: vec![String::from("Train")],
                ubertips: vec![String::from("Trains.")],
                off_tip: Some(String::from("Stop")),
                off_ubertip: Some(String::from("Stops.")),
                default_button_position: Some(Coordinate {
                    column: Column::LeftEdge,
                    row: Row::Bottom,
                }),
                default_research_button_position: Some(Coordinate {
                    column: Column::RightEdge,
                    row: Row::Middle,
                }),
            }
        }

        fn section_hotkeys_factory(hotkey: &str) -> SectionHotkeys {
            SectionHotkeys {
                section: String::from("hfoo"),
                hotkey: Some(String::from(hotkey)),
                off_hotkey: Some(String::from("U")),
                research_hotkey: Some(String::from("R")),
            }
        }

        fn unit_factory() -> UnitRecord {
            UnitRecord {
                kind: UnitKind::Structure,
                construction_time: 60,
                level: 2,
                gold_cost: 135,
                abilities: vec![String::from("Adef")],
                hero_abilities: vec![String::from("AHhb")],
                researches: vec![String::from("Rhme")],
                structures: vec![String::from("hbar")],
                trained_units: vec![String::from("hkni")],
                sold_items: vec![String::from("afac")],
                sold_units: vec![String::from("nmer")],
                mode: UnitMode::Campaign,
                editor_presence: EditorPresence::Absence,
                editor_visibility: EditorVisibility::Concealment,
                specialty: UnitSpecialty::Specialty,
                combat: UnitCombat {
                    hit_points: 420,
                    hit_point_regeneration: 250,
                    regeneration_type: RegenerationType::Night,
                    armor: -2000,
                    defense_type: DefenseType::HeavyArmor,
                    attack: Some(UnitAttack {
                        minimum_damage: 12,
                        maximum_damage: 13,
                        range: 90,
                        cooldown: 1350,
                        attack_type: AttackType::NormalAttack,
                        weapon_type: WeaponType::Missile,
                    }),
                    mana_pool: Some(ManaPool {
                        mana: 200,
                        regeneration: 667,
                    }),
                },
                hero_attributes: Some(HeroAttributes {
                    mana_pool: ManaPool {
                        mana: 255,
                        regeneration: 10,
                    },
                    base: AttributeBase {
                        strength: 22,
                        agility: 13,
                        intelligence: 17,
                    },
                    growth: AttributeGrowth {
                        strength: 2700,
                        agility: 1500,
                        intelligence: 1800,
                    },
                    primary_attribute: PrimaryAttribute::Agility,
                }),
            }
        }

        fn ability_factory() -> AbilityRecord {
            AbilityRecord {
                maximum_level: 1,
                class: AbilityClass::Ultimate,
                cooldowns: [9000, 0, 0, 0, 0],
                evasion_chances: [100, 0, 0, 0, 0],
                default_button_position: Some(Coordinate {
                    column: Column::LeftCenter,
                    row: Row::Top,
                }),
                default_research_button_position: Some(Coordinate {
                    column: Column::RightCenter,
                    row: Row::Top,
                }),
                ubertip: Some(String::from("Defends.")),
                research_ubertip: Some(String::from("Teaches defense.")),
                code: Some(String::from("Adfn")),
                morph_unit: Some(String::from("hfoo")),
                off_state: OffState {
                    button_position: Some(Coordinate::default()),
                    tip: Some(String::from("Stop")),
                    ubertip: Some(String::from("Ends.")),
                    icon: Some(String::from("off.blp")),
                },
            }
        }

        fn item_factory() -> ItemRecord {
            ItemRecord {
                class: ItemClass::Artifact,
                abilities: vec![String::from("AIar")],
                cooldown_group: Some(String::from("AEar")),
            }
        }

        fn command_factory() -> CommandRecord {
            CommandRecord {
                default_button_position: Some(Coordinate::default()),
                tip: Some(String::from("Attack")),
                ubertip: Some(String::from("Attacks.")),
            }
        }

        fn gameplay_constants_factory() -> GameplayConstants {
            GameplayConstants {
                strength_bonuses: StrengthBonuses {
                    attack_bonus: 1,
                    hit_point_bonus: 2,
                    regeneration_bonus: 3,
                },
                intelligence_bonuses: IntelligenceBonuses {
                    mana_bonus: 4,
                    regeneration_bonus: 5,
                },
                agility_bonuses: AgilityBonuses {
                    defense_bonus: 6,
                    attack_speed_bonus: 7,
                },
                maximum_hero_level: 8,
                damage_matrix: DamageMatrix {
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
    fn a_record_contains_every_value_of_the_record_of_the_core() {
        let content = content_factory();

        let record = CatalogRecord::from(content);

        assert_eq!(record, fixture::catalog_record_factory());
    }
}
