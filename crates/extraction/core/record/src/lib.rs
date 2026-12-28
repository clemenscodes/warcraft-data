#![no_std]

extern crate alloc;

pub mod coordinate;
pub mod gameplay_constants;
pub mod identity;
pub mod objects;
pub mod quantity;
pub mod race;
pub mod section_hotkeys;
pub mod system_hotkey;
pub mod talent;
pub mod unit_swap;

use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use gameplay_constants::GameplayConstants;
use identity::IdentityList;
use objects::ObjectRecords;
use section_hotkeys::SectionHotkeys;
use system_hotkey::SystemHotkeyRecord;
use talent::TalentRecord;
use unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CatalogRecord {
    pub objects: ObjectRecords,
    pub default_hotkeys: Vec<SectionHotkeys>,
    pub localized_hotkeys: Vec<SectionHotkeys>,
    pub system_hotkeys: Vec<SystemHotkeyRecord>,
    pub talents: Vec<TalentRecord>,
    pub unit_tiers: Vec<IdentityList>,
    pub unit_swaps: Vec<UnitSwapRecord>,
    pub gameplay_constants: GameplayConstants,
}

impl Layer for CatalogRecord {
    type Layer = DomainLayer;
}

impl ValueObject for CatalogRecord {}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        use crate::CatalogRecord;
        use crate::gameplay_constants::GameplayConstants;
        use crate::gameplay_constants::bonuses::{
            AgilityBonuses, IntelligenceBonuses, StrengthBonuses,
        };
        use crate::gameplay_constants::damage_matrix::{DamageEffectiveness, DamageMatrix};
        use crate::identity::{IdentityList, RecordIdentity};
        use crate::objects::ObjectRecords;
        use crate::objects::object::ObjectRecord;
        use crate::objects::object::definition::DefinitionRecord;
        use crate::objects::object::definition::ability::{AbilityClass, AbilityRecord, OffState};
        use crate::objects::object::definition::command::CommandRecord;
        use crate::objects::object::definition::item::ItemRecord;
        use crate::objects::object::definition::item::class::ItemClass;
        use crate::objects::object::definition::unit::combat::attack::{
            AttackType, UnitAttack, WeaponType,
        };
        use crate::objects::object::definition::unit::combat::{
            DefenseType, RegenerationType, UnitCombat,
        };
        use crate::objects::object::definition::unit::editor::{EditorPresence, EditorVisibility};
        use crate::objects::object::definition::unit::hero::primary_attribute::PrimaryAttribute;
        use crate::objects::object::definition::unit::hero::{
            AttributeBase, AttributeGrowth, HeroAttributes,
        };
        use crate::objects::object::definition::unit::{
            ManaPool, UnitKind, UnitMode, UnitRecord, UnitSpecialty,
        };
        use crate::objects::object::definition::upgrade::UpgradeRecord;
        use crate::quantity::{Armor, Chance, Cooldown, GrowthRate, Multiplier, RegenerationRate};
        use crate::race::Race;
        use crate::section_hotkeys::SectionHotkeys;
        use crate::system_hotkey::modifier::HotkeyModifier;
        use crate::system_hotkey::{SystemHotkeyClass, SystemHotkeyRecord};
        use crate::talent::TalentRecord;
        use crate::unit_swap::UnitSwapRecord;
        use alloc::string::String;
        use alloc::vec;

        pub fn catalog_record_factory() -> CatalogRecord {
            let definitions = [
                ("hfoo", DefinitionRecord::from(unit_factory())),
                ("Adef", DefinitionRecord::from(ability_factory())),
                ("afac", DefinitionRecord::from(item_factory())),
                (
                    "Rhme",
                    DefinitionRecord::from(UpgradeRecord { maximum_level: 3 }),
                ),
                ("CmdAttack", DefinitionRecord::from(command_factory())),
            ];
            CatalogRecord {
                objects: ObjectRecords::from_iter(definitions.map(object_factory)),
                default_hotkeys: vec![section_hotkeys_factory("F")],
                localized_hotkeys: vec![section_hotkeys_factory("G")],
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
                unit_tiers: vec![identities_factory(&["hwat", "hwt2"])],
                unit_swaps: vec![UnitSwapRecord {
                    former_unit: RecordIdentity::from("hmtt"),
                    replacement_unit: RecordIdentity::from("hrtt"),
                }],
                gameplay_constants: gameplay_constants_factory(),
            }
        }

        fn identities_factory(identity_texts: &[&str]) -> IdentityList {
            identity_texts
                .iter()
                .copied()
                .map(RecordIdentity::from)
                .collect()
        }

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
                default_button_position: "0,2".parse().ok(),
                default_research_button_position: "3,1".parse().ok(),
            };
            (RecordIdentity::from(identity_text), object)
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
            let [strength, agility, intelligence] = [2700, 1500, 1800].map(GrowthRate::from);
            UnitRecord {
                kind: UnitKind::Structure,
                construction_time: 60,
                level: 2,
                gold_cost: 135,
                abilities: identities_factory(&["Adef"]),
                hero_abilities: identities_factory(&["AHhb"]),
                researches: identities_factory(&["Rhme"]),
                structures: identities_factory(&["hbar"]),
                trained_units: identities_factory(&["hkni"]),
                sold_items: identities_factory(&["afac"]),
                sold_units: identities_factory(&["nmer"]),
                mode: UnitMode::Campaign,
                editor_presence: EditorPresence::Absence,
                editor_visibility: EditorVisibility::Concealment,
                specialty: UnitSpecialty::Specialty,
                combat: UnitCombat {
                    hit_points: 420,
                    hit_point_regeneration: RegenerationRate::from(250),
                    regeneration_type: RegenerationType::Night,
                    armor: Armor::from(-2000),
                    defense_type: DefenseType::HeavyArmor,
                    attack: Some(UnitAttack {
                        minimum_damage: 12,
                        maximum_damage: 13,
                        range: 90,
                        cooldown: Cooldown::from(1350),
                        attack_type: AttackType::NormalAttack,
                        weapon_type: WeaponType::Missile,
                    }),
                    mana_pool: Some(ManaPool {
                        mana: 200,
                        regeneration: RegenerationRate::from(667),
                    }),
                },
                hero_attributes: Some(HeroAttributes {
                    mana_pool: ManaPool {
                        mana: 255,
                        regeneration: RegenerationRate::from(10),
                    },
                    base: AttributeBase {
                        strength: 22,
                        agility: 13,
                        intelligence: 17,
                    },
                    growth: AttributeGrowth {
                        strength,
                        agility,
                        intelligence,
                    },
                    primary_attribute: PrimaryAttribute::Agility,
                }),
            }
        }

        fn ability_factory() -> AbilityRecord {
            AbilityRecord {
                maximum_level: 1,
                class: AbilityClass::Ultimate,
                cooldowns: [9000, 0, 0, 0, 0].map(Cooldown::from),
                evasion_chances: [100, 0, 0, 0, 0].map(Chance::from),
                default_button_position: "1,0".parse().ok(),
                default_research_button_position: "2,0".parse().ok(),
                ubertip: Some(String::from("Defends.")),
                research_ubertip: Some(String::from("Teaches defense.")),
                code: Some(RecordIdentity::from("Adfn")),
                morph_unit: Some(RecordIdentity::from("hfoo")),
                off_state: OffState {
                    button_position: "0,0".parse().ok(),
                    tip: Some(String::from("Stop")),
                    ubertip: Some(String::from("Ends.")),
                    icon: Some(String::from("off.blp")),
                },
            }
        }

        fn item_factory() -> ItemRecord {
            ItemRecord {
                class: ItemClass::Artifact,
                abilities: identities_factory(&["AIar"]),
                cooldown_group: Some(RecordIdentity::from("AEar")),
            }
        }

        fn command_factory() -> CommandRecord {
            CommandRecord {
                default_button_position: "0,0".parse().ok(),
                tip: Some(String::from("Attack")),
                ubertip: Some(String::from("Attacks.")),
            }
        }

        fn effectiveness_factory(thousandth_count: u32) -> DamageEffectiveness {
            DamageEffectiveness {
                multipliers: [Multiplier::from(thousandth_count); 8],
            }
        }

        fn gameplay_constants_factory() -> GameplayConstants {
            GameplayConstants {
                strength_bonuses: StrengthBonuses {
                    attack_bonus: Multiplier::from(1),
                    hit_point_bonus: 2,
                    regeneration_bonus: Multiplier::from(3),
                },
                intelligence_bonuses: IntelligenceBonuses {
                    mana_bonus: 4,
                    regeneration_bonus: Multiplier::from(5),
                },
                agility_bonuses: AgilityBonuses {
                    defense_bonus: Multiplier::from(6),
                    attack_speed_bonus: Multiplier::from(7),
                },
                maximum_hero_level: 8,
                damage_matrix: DamageMatrix {
                    normal_attack: effectiveness_factory(11),
                    pierce_attack: effectiveness_factory(12),
                    siege_attack: effectiveness_factory(13),
                    magic_attack: effectiveness_factory(14),
                    chaos_attack: effectiveness_factory(15),
                    spell_attack: effectiveness_factory(16),
                    hero_attack: effectiveness_factory(17),
                },
            }
        }
    }
}
