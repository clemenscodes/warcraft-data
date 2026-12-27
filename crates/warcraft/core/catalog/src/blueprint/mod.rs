use crate::tier::UnitTiers;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_ability::TalentVariant;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_hotkey::{SectionHotkeys, SystemHotkey};
use warcraft_core_object::Object;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CatalogBlueprint {
    pub objects: Vec<Object>,
    pub default_hotkeys: Vec<SectionHotkeys>,
    pub localized_hotkeys: Vec<SectionHotkeys>,
    pub system_hotkeys: Vec<SystemHotkey>,
    pub talent_variants: Vec<TalentVariant>,
    pub unit_tiers: Vec<UnitTiers>,
    pub unit_swaps: Vec<UnitSwap>,
    pub gameplay_constants: GameplayConstants,
}

impl Layer for CatalogBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for CatalogBlueprint {}

#[cfg(any(test, feature = "fixture"))]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::blueprint::CatalogBlueprint;
        use crate::tier::UnitTiers;
        use warcraft_core_ability::{
            AbilityBlueprint, AbilityClass, AbilityDefinition, OffState, OffStateBlueprint,
            TalentVariant,
        };
        use warcraft_core_balance::{
            AgilityBonuses, DamageEffectiveness, DamageMatrix, DamageMatrixBlueprint,
            GameplayConstants, GameplayConstantsBlueprint, IntelligenceBonuses, StrengthBonuses,
        };
        use warcraft_core_combat::{AttackType, DefenseType, WeaponType};
        use warcraft_core_command::{CommandBlueprint, CommandDefinition};
        use warcraft_core_grid::{Column, Coordinate, Row};
        use warcraft_core_hotkey::{
            HotkeyModifier, SectionHotkeys, SectionHotkeysBlueprint, SystemHotkey,
            SystemHotkeyBlueprint, SystemHotkeyClass,
        };
        use warcraft_core_identity::ObjectIdentity;
        use warcraft_core_item::{ItemClass, ItemDefinition};
        use warcraft_core_object::{
            Object, ObjectBlueprint, ObjectDefinition, ObjectText, ObjectTextBlueprint,
        };
        use warcraft_core_quantity::{
            Armor, Chance, Cooldown, GrowthRate, Multiplier, RegenerationRate,
        };
        use warcraft_core_race::Race;
        use warcraft_core_unit::{
            AttributeBase, AttributeGrowth, EditorPresence, HeroAttributes, ManaPool,
            PrimaryAttribute, RegenerationType, UnitAttack, UnitAttackBlueprint, UnitBlueprint,
            UnitCombat, UnitCombatBlueprint, UnitDefinition, UnitKind, UnitMode, UnitSpecialty,
        };
        use warcraft_core_upgrade::{UnitSwap, UpgradeDefinition};

        pub(crate) fn catalog_blueprint_factory() -> CatalogBlueprint {
            let objects = [
                unit_objects_factory(),
                ability_objects_factory(),
                upgrade_objects_factory(),
                item_objects_factory(),
                command_objects_factory(),
            ]
            .concat();
            let talent_variants = [("AHg1", "AHgr"), ("AHh1", "AHhr")].map(|(talent, ability)| {
                TalentVariant::from((ObjectIdentity::new(talent), ObjectIdentity::new(ability)))
            });
            let unit_tiers = [
                &["ndr1", "ndr2", "ndr3"][..],
                &["Nalm", "Nal2", "Nal3"][..],
                &["Rguv", "Reuv"][..],
                &["osw1", "osw2", "osw3"][..],
                &["nqb1", "nqb2", "nqb3"][..],
                &["nqb1", "nqb2", "nqb3", "nqb4"][..],
                &["osp1", "osp2", "osp3"][..],
                &["osp1", "osp2", "osp3", "osp4"][..],
            ]
            .map(|units| {
                let units: Vec<ObjectIdentity> = units
                    .iter()
                    .copied()
                    .map(ObjectIdentity::new)
                    .collect();
                UnitTiers::from(units)
            });
            let unit_swaps = [("hmtt", "hrtt"), ("ohun", "otbk")].map(
                |(former_unit, replacement_unit)| {
                    UnitSwap::from((
                        ObjectIdentity::new(former_unit),
                        ObjectIdentity::new(replacement_unit),
                    ))
                },
            );
            CatalogBlueprint {
                objects,
                default_hotkeys: default_hotkeys_factory(),
                localized_hotkeys: localized_hotkeys_factory(),
                system_hotkeys: system_hotkeys_factory(),
                talent_variants: talent_variants.to_vec(),
                unit_tiers: unit_tiers.to_vec(),
                unit_swaps: unit_swaps.to_vec(),
                gameplay_constants: gameplay_constants_factory(),
            }
        }

        fn gameplay_constants_factory() -> GameplayConstants {
            let damage_matrix = DamageMatrix::from(DamageMatrixBlueprint {
                normal_attack: DamageEffectiveness::from(
                    [1000, 1500, 1000, 700, 1000, 1000, 50, 1000].map(Multiplier::from),
                ),
                pierce_attack: DamageEffectiveness::from(
                    [2000, 750, 900, 350, 1000, 500, 50, 1500].map(Multiplier::from),
                ),
                siege_attack: DamageEffectiveness::from(
                    [1000, 500, 1000, 1500, 1000, 500, 50, 1500].map(Multiplier::from),
                ),
                magic_attack: DamageEffectiveness::from(
                    [1250, 750, 2000, 350, 1000, 500, 50, 1000].map(Multiplier::from),
                ),
                chaos_attack: DamageEffectiveness::from(
                    [1000, 1000, 1000, 1000, 1000, 1000, 1000, 1000].map(Multiplier::from),
                ),
                spell_attack: DamageEffectiveness::from(
                    [1000, 1000, 1000, 1000, 1000, 700, 50, 1000].map(Multiplier::from),
                ),
                hero_attack: DamageEffectiveness::from(
                    [1000, 1000, 1000, 500, 1000, 1000, 50, 1000].map(Multiplier::from),
                ),
            });
            GameplayConstants::from(GameplayConstantsBlueprint {
                strength_bonuses: StrengthBonuses::from((
                    Multiplier::from(1000),
                    25,
                    Multiplier::from(50),
                )),
                intelligence_bonuses: IntelligenceBonuses::from((15, Multiplier::from(50))),
                agility_bonuses: AgilityBonuses::from((
                    Multiplier::from(300),
                    Multiplier::from(20),
                )),
                maximum_hero_level: 10,
                damage_matrix,
            })
        }

        fn identities<const COUNT: usize>(texts: [&'static str; COUNT]) -> Vec<ObjectIdentity> {
            texts.map(ObjectIdentity::new).to_vec()
        }

        fn texts<const COUNT: usize>(texts: [&str; COUNT]) -> Vec<String> {
            texts.map(String::from).to_vec()
        }

        fn unit_objects_factory() -> Vec<Object> {
            vec![
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hpea"),
                    names: texts(["Peasant"]),
                    icons: texts(["commandbuttons/btnpeasant.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Worker,
                        construction_time: 15,
                        level: 1,
                        gold_cost: 75,
                        abilities: identities(["Ahar", "Amil", "Ahrp", "Ahlh"]),
                        structures: identities([
                            "htow", "hhou", "hbar", "hbla", "hwtw", "halt", "harm", "hars", "hlum",
                            "hgra", "hvlt",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 240,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 5,
                                maximum_damage: 6,
                                range: 90,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Peasant"]),
                        ubertip_levels: texts([
                            "Basic worker unit. Can harvest gold and lumber, build structures and Repair. Can become Militia. Attacks land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hfoo"),
                    names: texts(["Footman"]),
                    icons: texts(["commandbuttons/btnfootman.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 2,
                        gold_cost: 135,
                        abilities: identities(["Adef", "Aihn"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 420,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 12,
                                maximum_damage: 13,
                                range: 90,
                                cooldown: Cooldown::from(1350),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Footman"]),
                        ubertip_levels: texts([
                            "Versatile foot soldier. Can learn the Defend ability. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Hpal"),
                    names: texts(["Paladin"]),
                    icons: texts(["commandbuttons/btnheropaladin.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 400,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities(["AHhb", "AHds", "AHre", "AHad"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 650,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(3900),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 24,
                                maximum_damage: 34,
                                range: 100,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((255, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((255, RegenerationRate::from(10))),
                            AttributeBase::from((22, 13, 17)),
                            AttributeGrowth::from((
                                GrowthRate::from(2700),
                                GrowthRate::from(1500),
                                GrowthRate::from(1800),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Paladin"]),
                        ubertip_levels: texts([
                            "Warrior Hero, exceptional at defense and augmenting nearby friendly troops. Can learn Holy Light, Divine Shield, Devotion Aura and Resurrection. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hbar"),
                    names: texts(["Barracks"]),
                    icons: texts(["commandbuttons/btnhumanbarracks.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 60,
                        gold_cost: 160,
                        abilities: identities(["Abds"]),
                        researches: identities(["Rhde", "Rhan", "Rhri", "Rhsb"]),
                        trained_units: identities(["hfoo", "hrif", "hkni"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Barracks"]),
                        ubertip_levels: texts([
                            "Primary troop production building. Trains Footmen, Riflemen and Knights. Also contains the Defend, Long Rifles, Animal War Training, and Sundering Blades upgrades.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("htow"),
                    names: texts(["Town Hall"]),
                    icons: texts(["commandbuttons/btntownhall.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 180,
                        gold_cost: 385,
                        abilities: identities(["Abdl", "Amic", "Argl"]),
                        researches: identities(["Rhpm", "hkee"]),
                        trained_units: identities(["hpea"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Town Hall"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hkee"),
                    icons: texts(["commandbuttons/btnkeep.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 140,
                        gold_cost: 705,
                        abilities: identities(["Abdl", "Amic", "Argl"]),
                        researches: identities(["Rhpm", "hcas"]),
                        trained_units: identities(["hpea"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 2000,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hcas"),
                    names: texts(["Castle"]),
                    icons: texts(["commandbuttons/btncastle.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 140,
                        gold_cost: 1025,
                        abilities: identities(["Abdl", "Amic", "Argl"]),
                        researches: identities(["Rhpm"]),
                        trained_units: identities(["hpea"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 2500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Castle"]),
                        ubertip_levels: texts([
                            "Upgrade to Castle to enable the production of additional types of structures and units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hhou"),
                    names: texts(["Farm"]),
                    icons: texts(["commandbuttons/btnfarm.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 35,
                        gold_cost: 80,
                        abilities: identities(["Abds"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Farm"]),
                        ubertip_levels: texts([
                            "Provides food, which increases the maximum number of units that can be trained.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hgtw"),
                    names: texts(["Guard Tower"]),
                    icons: texts(["commandbuttons/btnguardtower.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 50,
                        level: 1,
                        gold_cost: 100,
                        abilities: identities(["Abds", "Adts"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 23,
                                maximum_damage: 27,
                                range: 700,
                                cooldown: Cooldown::from(900),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Guard Tower"]),
                        ubertip_levels: texts([
                            "Primary defensive structure. Can learn the Magic Sentry ability. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hmil"),
                    names: texts(["Militia"]),
                    icons: texts(["commandbuttons/btnmilitia.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Worker,
                        construction_time: 15,
                        level: 1,
                        gold_cost: 75,
                        abilities: identities(["Amil"]),
                        structures: identities([
                            "htow", "hhou", "hbar", "hbla", "hwtw", "halt", "harm", "hars", "hlum",
                            "hgra", "hvlt",
                        ]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 240,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(3000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 12,
                                maximum_damage: 13,
                                range: 90,
                                cooldown: Cooldown::from(1200),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hmtm"),
                    names: texts(["Mortar Team"]),
                    icons: texts(["commandbuttons/btnmortarteam.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 32,
                        level: 2,
                        gold_cost: 180,
                        abilities: identities(["Afla", "Afsh"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 360,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 52,
                                maximum_damage: 64,
                                range: 1150,
                                cooldown: Cooldown::from(3500),
                                attack_type: AttackType::SiegeAttack,
                                weapon_type: WeaponType::Artillery,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Mortar Team"]),
                        ubertip_levels: texts([
                            "Long-range siege weaponry. Exceptional damage versus buildings, but slow and vulnerable. Can learn the Fragmentation Shards and Flare abilities. Attacks land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hmtt"),
                    names: texts(["Siege Engine"]),
                    icons: texts(["commandbuttons/btnseigeengine.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 55,
                        level: 4,
                        gold_cost: 195,
                        abilities: identities(["Srtt"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 700,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 45,
                                maximum_damage: 55,
                                range: 192,
                                cooldown: Cooldown::from(2100),
                                attack_type: AttackType::SiegeAttack,
                                weapon_type: WeaponType::InstantWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Siege Engine"]),
                        ubertip_levels: texts([
                            "Heavily armored vehicle, effective at destroying buildings. Can be upgraded with the Barrage ability. Attacks buildings.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Top,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hrtt"),
                    names: texts(["Siege Engine"]),
                    icons: texts(["commandbuttons/btnseigeenginewithmissles.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 55,
                        level: 4,
                        gold_cost: 195,
                        abilities: identities(["Aroc"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 700,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 45,
                                maximum_damage: 55,
                                range: 192,
                                cooldown: Cooldown::from(2100),
                                attack_type: AttackType::SiegeAttack,
                                weapon_type: WeaponType::InstantWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Siege Engine"]),
                        ubertip_levels: texts([
                            "Heavily armored vehicle, effective at destroying buildings. Has the Barrage ability, which fires rockets at nearby enemy air units. Attacks buildings.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Top,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hphx"),
                    names: texts(["Phoenix"]),
                    icons: texts(["commandbuttons/btnmarkoffire.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 45,
                        abilities: identities(["Aphx", "ACmi", "ACrk", "Apxf", "Ahpe"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1250,
                            armor: Armor::from(1000),
                            defense_type: DefenseType::LightArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 61,
                                maximum_damage: 75,
                                range: 600,
                                cooldown: Cooldown::from(1400),
                                attack_type: AttackType::MagicAttack,
                                weapon_type: WeaponType::MissileSplash,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("halt"),
                    names: texts(["Altar of Kings"]),
                    icons: texts(["commandbuttons/btnaltarofkings.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 60,
                        gold_cost: 180,
                        abilities: identities(["Abds"]),
                        trained_units: identities(["Hamg", "Hmkg", "Hpal", "Hblm"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 900,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Altar of Kings"]),
                        ubertip_levels: texts(["Summons Heroes. Revives slain Heroes."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftCenter,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hars"),
                    names: texts(["Arcane Sanctum"]),
                    icons: texts(["commandbuttons/btnarcanesanctum.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 70,
                        gold_cost: 150,
                        abilities: identities(["Abds"]),
                        researches: identities(["Rhpt", "Rhst", "Rhse", "Rhss"]),
                        trained_units: identities(["hmpr", "hsor", "hspt"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1050,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Arcane Sanctum"]),
                        ubertip_levels: texts([
                            "Trains Priests, Sorceresses, and Spellbreakers. Also contains spell upgrades for Priests and Sorceresses, Control Magic, and Magic Sentry.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hbla"),
                    names: texts(["Blacksmith"]),
                    icons: texts(["commandbuttons/btnblacksmith.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 70,
                        gold_cost: 140,
                        abilities: identities(["Abds"]),
                        researches: identities(["Rhme", "Rhar", "Rhla", "Rhra"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1200,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Blacksmith"]),
                        ubertip_levels: texts([
                            "Contains upgrades for improved armor, weaponry and gunpowder.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("opeo"),
                    names: texts(["Peon"]),
                    icons: texts(["commandbuttons/btnpeon.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Worker,
                        construction_time: 15,
                        level: 1,
                        gold_cost: 75,
                        abilities: identities(["Ahar", "Arep", "Asal"]),
                        structures: identities([
                            "ogre", "otrb", "orbr", "obar", "ofor", "oalt", "obea", "osld", "otto",
                            "owtw", "ovln",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 250,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 7,
                                maximum_damage: 8,
                                range: 90,
                                cooldown: Cooldown::from(3000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Peon"]),
                        ubertip_levels: texts([
                            "Basic worker unit. Can harvest gold and lumber, build structures, and Repair. Can also go inside Burrows to give it an attack. Attacks land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ohun"),
                    names: texts(["Headhunter"]),
                    icons: texts(["commandbuttons/btnheadhunter.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 22,
                        level: 2,
                        gold_cost: 140,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 375,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 23,
                                maximum_damage: 27,
                                range: 550,
                                cooldown: Cooldown::from(2310),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Headhunter"]),
                        ubertip_levels: texts([
                            "Versatile spear-thrower, effective against air units. Can learn Troll Regeneration. Can be upgraded to Berserker, which has the Berserk ability. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("otbk"),
                    names: texts(["Berserker"]),
                    icons: texts(["commandbuttons/btnheadhunterberserker.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 22,
                        level: 2,
                        gold_cost: 140,
                        abilities: identities(["Absk", "Aion", "Aobk", "Aotr"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 475,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 23,
                                maximum_damage: 27,
                                range: 550,
                                cooldown: Cooldown::from(2310),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Berserker"]),
                        ubertip_levels: texts([
                            "Versatile spear-thrower, effective against air units. Has the Berserk ability, which allows it to deal more damage, but take more damage when attacked. Can learn Troll Regeneration. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("otto"),
                    names: texts(["Tauren Totem"]),
                    icons: texts(["commandbuttons/btntaurentotem.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 70,
                        gold_cost: 135,
                        abilities: identities(["Abds", "Aspi"]),
                        researches: identities(["Rows", "Rowt"]),
                        trained_units: identities(["otau", "ospm"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 900,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Tauren Totem"]),
                        ubertip_levels: texts([
                            "Trains Spirit Walkers and Tauren. Also contains upgrades for Spirit Walkers and Tauren.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osw1"),
                    names: texts(["Spirit Wolf"]),
                    icons: texts(["commandbuttons/btnspiritwolf.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 2,
                        abilities: identities(["Asal"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 250,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 11,
                                maximum_damage: 12,
                                range: 90,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osw2"),
                    names: texts(["Dire Wolf"]),
                    icons: texts(["commandbuttons/btnspiritwolf.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 3,
                        abilities: identities(["ACct", "Asal"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 350,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 16,
                                maximum_damage: 17,
                                range: 90,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osw3"),
                    names: texts(["Shadow Wolf"]),
                    icons: texts(["commandbuttons/btnspiritwolf.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 4,
                        abilities: identities(["ACct", "Apiv", "Asal"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 500,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 21,
                                maximum_damage: 22,
                                range: 90,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("etol"),
                    names: texts(["Tree of Life"]),
                    icons: texts(["commandbuttons/btntreeoflife.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 120,
                        level: 1,
                        gold_cost: 340,
                        abilities: identities(["Aent", "Aeat", "Aro1", "Abdl", "Atol", "Arlm"]),
                        researches: identities(["Renb", "Repm", "etoa"]),
                        trained_units: identities(["ewsp"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1300,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 41,
                                maximum_damage: 50,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Tree of Life"]),
                        ubertip_levels: texts([
                            "Primary structure, used to train Wisps and entangle gold mines. Can be upgraded to Tree of Ages and then Tree of Eternity to enable the production of additional types of structures and units. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("etoa"),
                    names: texts(["Tree of Ages"]),
                    icons: texts(["commandbuttons/btntreeofages.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 140,
                        level: 2,
                        gold_cost: 660,
                        abilities: identities(["Aent", "Aeat", "Aro1", "Abdl", "Atol", "Arlm"]),
                        researches: identities(["Renb", "Repm", "etoe"]),
                        trained_units: identities(["ewsp"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1700,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 49,
                                maximum_damage: 60,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Tree of Ages"]),
                        ubertip_levels: texts([
                            "Upgrade to Tree of Ages to enable the production of additional types of structures and units. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("eaom"),
                    names: texts(["Ancient of War"]),
                    icons: texts(["commandbuttons/btnancientoftheearth.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 60,
                        level: 1,
                        gold_cost: 150,
                        abilities: identities(["Abds", "Aeat", "Aro1"]),
                        researches: identities(["Reib", "Remk", "Resc", "Remg", "Repb"]),
                        trained_units: identities(["earc", "esen", "ebal"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 900,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 37,
                                maximum_damage: 47,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Ancient of War"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ewsp"),
                    names: texts(["Wisp"]),
                    icons: texts(["commandbuttons/btnwisp.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Worker,
                        construction_time: 14,
                        level: 1,
                        gold_cost: 60,
                        abilities: identities(["Adtn", "Aren", "Awha", "Ault"]),
                        structures: identities([
                            "etol", "emow", "edos", "eaom", "eate", "eaow", "eaoe", "edob", "etrp",
                            "eden",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 125,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            defense_type: DefenseType::MediumArmor,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Wisp"]),
                        ubertip_levels: texts([
                            "Basic worker unit. Can harvest gold and lumber, create Night Elf buildings and Renew. Can Detonate to dispel magic, hurt summoned creatures and drain mana in an area.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("egol"),
                    names: texts(["Entangled Gold Mine"]),
                    icons: texts(["commandbuttons/btngoldmine.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 60,
                        abilities: identities(["Abds", "Aenc", "Slo2", "Adri", "Aegm"]),
                        editor_presence: EditorPresence::Absence,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 800,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Entangle Gold Mine"]),
                        ubertip_levels: texts([
                            "A cluster of roots that allows wisps to mine gold from goldmines.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Edem"),
                    names: texts(["Demon Hunter"]),
                    icons: texts(["commandbuttons/btnherodemonhunter.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 400,
                        abilities: identities(["AInv", "Ault"]),
                        hero_abilities: identities([
                            "AEmb", "AEim", "AEev", "AEme", "AIhm", "AIuv",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 575,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(4300),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 23,
                                maximum_damage: 45,
                                range: 100,
                                cooldown: Cooldown::from(1700),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((240, RegenerationRate::from(10)))),
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((240, RegenerationRate::from(10))),
                            AttributeBase::from((19, 21, 16)),
                            AttributeGrowth::from((
                                GrowthRate::from(2400),
                                GrowthRate::from(1500),
                                GrowthRate::from(2100),
                            )),
                            PrimaryAttribute::Agility,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Demon Hunter"]),
                        ubertip_levels: texts([
                            "Cunning Hero, adept at maneuvering through battles. Can learn Immolation, Evasion, Mana Burn, and Metamorphosis. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("etrp"),
                    names: texts(["Ancient Protector"]),
                    icons: texts(["commandbuttons/btntreant.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 55,
                        level: 3,
                        gold_cost: 135,
                        abilities: identities(["Abds", "Aeat", "Aro2"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 600,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(1000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 26,
                                maximum_damage: 33,
                                range: 128,
                                cooldown: Cooldown::from(1400),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Ancient Protector"]),
                        ubertip_levels: texts([
                            "Defensive Ancient. When rooted in the ground, can hurl enormous rocks at nearby enemy units. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("unpl"),
                    names: texts(["Necropolis"]),
                    icons: texts(["commandbuttons/btnnecropolis.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 90,
                        gold_cost: 225,
                        abilities: identities(["Abgl", "Arlm"]),
                        researches: identities(["Rupm", "unp1"]),
                        trained_units: identities(["uaco"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Necropolis"]),
                        ubertip_levels: texts([
                            "Primary structure, used to train Acolytes and receive lumber gathered by Ghouls. Can be upgraded to Halls of the Dead and then Black Citadel to enable the production of additional types of structures and units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("uaco"),
                    names: texts(["Acolyte"]),
                    icons: texts(["commandbuttons/btnacolyte.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Worker,
                        construction_time: 15,
                        level: 1,
                        gold_cost: 75,
                        abilities: identities(["Aaha", "Arst", "Alam", "Auns"]),
                        structures: identities([
                            "unpl", "uzig", "usep", "ugrv", "uaod", "utod", "uslh", "ubon", "usap",
                            "ugol", "utom",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 230,
                            hit_point_regeneration: RegenerationRate::from(3000),
                            regeneration_type: RegenerationType::Blight,
                            armor: Armor::from(1000),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 9,
                                maximum_damage: 10,
                                range: 90,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Acolyte"]),
                        ubertip_levels: texts([
                            "Basic worker. Can summon structures, harvest gold, and Restore. Acolytes may be sacrificed at a Sacrificial Pit to create Shades. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucry"),
                    names: texts(["Crypt Fiend"]),
                    icons: texts(["commandbuttons/btncryptfiend.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 30,
                        level: 3,
                        gold_cost: 215,
                        abilities: identities(["Aweb", "Aspa", "Abur", "Aiun"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 550,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            regeneration_type: RegenerationType::Blight,
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 26,
                                maximum_damage: 31,
                                range: 550,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Crypt Fiend"]),
                        ubertip_levels: texts([
                            "Ranged combat support creature. Can learn the Web, and Burrow abilities. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucrm"),
                    names: texts(["Burrowed Crypt Fiend"]),
                    icons: texts(["commandbuttons/btncryptfiend.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 30,
                        level: 3,
                        gold_cost: 215,
                        abilities: identities(["Abur"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 550,
                            hit_point_regeneration: RegenerationRate::from(5000),
                            defense_type: DefenseType::MediumArmor,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Crypt Fiend"]),
                        ubertip_levels: texts([
                            "Ranged combat support creature. Can learn the Web, and Burrow abilities. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("uobs"),
                    names: texts(["Obsidian Statue"]),
                    icons: texts(["commandbuttons/btnobsidianstatue.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 35,
                        level: 3,
                        gold_cost: 200,
                        abilities: identities(["Arpl", "Arpm", "Aave"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 500,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(4000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 7,
                                maximum_damage: 8,
                                range: 575,
                                cooldown: Cooldown::from(2100),
                                attack_type: AttackType::MagicAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            mana_pool: Some(ManaPool::from((600, RegenerationRate::from(1500)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Obsidian Statue"]),
                        ubertip_levels: texts([
                            "Fortified statue that can help replenish the life and mana of your army. Can initially cast Spirit Touch and Essence of Blight, and learn the Destroyer Form ability. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Top,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ubsp"),
                    names: texts(["Destroyer"]),
                    icons: texts(["commandbuttons/btndestroyer.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 1,
                        level: 5,
                        gold_cost: 300,
                        abilities: identities(["Advm", "Afak", "Aave", "Aabs", "ACmi"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 850,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            regeneration_type: RegenerationType::Blight,
                            armor: Armor::from(3000),
                            defense_type: DefenseType::LightArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 19,
                                maximum_damage: 21,
                                range: 450,
                                cooldown: Cooldown::from(1350),
                                attack_type: AttackType::MagicAttack,
                                weapon_type: WeaponType::MissileSplash,
                            })),
                            mana_pool: Some(ManaPool::from((400, RegenerationRate::from(0)))),
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Morph into Destroyer"]),
                        ubertip_levels: texts([
                            "Large flying unit that must consume magic to sustain its mana. Excellent at destroying enemy casters and clusters of ground forces. Destroyers have Magic and Spell Immunity, Devour Magic, Absorb Mana, and Orb of Annihilation. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucs1"),
                    names: texts(["Carrion Beetle"]),
                    icons: texts(["commandbuttons/btncarrionscarabs.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 1,
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 170,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            regeneration_type: RegenerationType::Blight,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 8,
                                maximum_damage: 9,
                                range: 90,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucs2"),
                    names: texts(["Carrion Beetle"]),
                    icons: texts(["commandbuttons/btncarrionscarabs.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 2,
                        abilities: identities(["Abu2"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 300,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            regeneration_type: RegenerationType::Blight,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 15,
                                maximum_damage: 18,
                                range: 90,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucs3"),
                    names: texts(["Carrion Beetle"]),
                    icons: texts(["commandbuttons/btncarrionscarabs.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 3,
                        abilities: identities(["Abu3"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 440,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            regeneration_type: RegenerationType::Blight,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 22,
                                maximum_damage: 27,
                                range: 90,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucsB"),
                    names: texts(["Burrowed Carrion Beetle"]),
                    icons: texts(["commandbuttons/btncarrionscarabs.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 2,
                        abilities: identities(["Abu2"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 300,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ucsC"),
                    names: texts(["Burrowed Carrion Beetle"]),
                    icons: texts(["commandbuttons/btncarrionscarabs.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 3,
                        abilities: identities(["Abu3"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 440,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncg1"),
                    names: texts(["Clockwerk Goblin"]),
                    icons: texts(["commandbuttons/btnclockwerkgoblin.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        abilities: identities(["Asd2"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 80,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 12,
                                maximum_damage: 14,
                                range: 60,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Clockwerk Goblin"]),
                        ubertip_levels: texts([
                            "Poorly engineered mechanical goblin melee warrior. Detonates after a certain period of time. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncg2"),
                    names: texts(["Clockwerk Goblin"]),
                    icons: texts(["commandbuttons/btnclockwerkgoblin.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        abilities: identities(["Asd3"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 80,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 12,
                                maximum_damage: 14,
                                range: 60,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Clockwerk Goblin"]),
                        ubertip_levels: texts([
                            "Poorly engineered mechanical goblin melee warrior. Detonates after a certain period of time. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncg3"),
                    names: texts(["Clockwerk Goblin"]),
                    icons: texts(["commandbuttons/btnclockwerkgoblin.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        abilities: identities(["Asd3"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 80,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 12,
                                maximum_damage: 14,
                                range: 60,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Clockwerk Goblin"]),
                        ubertip_levels: texts([
                            "Poorly engineered mechanical goblin melee warrior. Detonates after a certain period of time. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncgb"),
                    names: texts(["Clockwerk Goblin"]),
                    icons: texts(["commandbuttons/btnclockwerkgoblin.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        abilities: identities(["Asdg"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 80,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 12,
                                maximum_damage: 14,
                                range: 60,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Clockwerk Goblin"]),
                        ubertip_levels: texts([
                            "Poorly engineered mechanical goblin melee warrior. Detonates after a certain period of time. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Nalc"),
                    names: texts(["Alchemist"]),
                    icons: texts(["commandbuttons/btnheroalchemist.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities([
                            "ANhs", "ANab", "ANcr", "ANtm", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 725,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 28,
                                maximum_damage: 55,
                                range: 100,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((270, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((270, RegenerationRate::from(10))),
                            AttributeBase::from((25, 10, 18)),
                            AttributeGrowth::from((
                                GrowthRate::from(3300),
                                GrowthRate::from(1000),
                                GrowthRate::from(2000),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Alchemist"]),
                        ubertip_levels: texts([
                            "Warrior Hero, known for offensive and defensive versatility. Can learn Healing Spray, Chemical Rage, Acid Bomb and Transmute. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Nal2"),
                    names: texts(["Alchemist"]),
                    icons: texts(["commandbuttons/btnheroalchemist.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities([
                            "ANhs", "ANab", "ANcr", "ANtm", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 725,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 28,
                                maximum_damage: 55,
                                range: 100,
                                cooldown: Cooldown::from(1420),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((270, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((270, RegenerationRate::from(10))),
                            AttributeBase::from((25, 10, 18)),
                            AttributeGrowth::from((
                                GrowthRate::from(3300),
                                GrowthRate::from(1000),
                                GrowthRate::from(2000),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Alchemist"]),
                        ubertip_levels: texts([
                            "Warrior Hero, known for offensive and defensive versatility. Can learn Healing Spray, Chemical Rage, Acid Bomb and Transmute. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Nal3"),
                    names: texts(["Alchemist"]),
                    icons: texts(["commandbuttons/btnheroalchemist.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities([
                            "ANhs", "ANab", "ANcr", "ANtm", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 725,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 28,
                                maximum_damage: 55,
                                range: 100,
                                cooldown: Cooldown::from(1110),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((270, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((270, RegenerationRate::from(10))),
                            AttributeBase::from((25, 10, 18)),
                            AttributeGrowth::from((
                                GrowthRate::from(3300),
                                GrowthRate::from(1000),
                                GrowthRate::from(2000),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Alchemist"]),
                        ubertip_levels: texts([
                            "Warrior Hero, known for offensive and defensive versatility. Can learn Healing Spray, Chemical Rage, Acid Bomb and Transmute. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Nalm"),
                    names: texts(["Alchemist"]),
                    icons: texts(["commandbuttons/btnheroalchemist.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities([
                            "ANhs", "ANab", "ANcr", "ANtm", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 725,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 28,
                                maximum_damage: 55,
                                range: 100,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((270, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((270, RegenerationRate::from(10))),
                            AttributeBase::from((25, 10, 18)),
                            AttributeGrowth::from((
                                GrowthRate::from(3300),
                                GrowthRate::from(1000),
                                GrowthRate::from(2000),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Alchemist"]),
                        ubertip_levels: texts([
                            "Warrior Hero, known for offensive and defensive versatility. Can learn Healing Spray, Chemical Rage, Acid Bomb and Transmute. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ngme"),
                    names: texts(["Goblin Merchant"]),
                    icons: texts(["commandbuttons/btnmerchant.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 3,
                        gold_cost: 50,
                        abilities: identities(["Aneu", "Avul", "Apit", "Anei"]),
                        sold_items: identities([
                            "stwp", "bspd", "dust", "tret", "prvt", "cnob", "stel", "pnvl", "shea",
                            "spro", "pinv",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 150000,
                            regeneration_type: RegenerationType::Absence,
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Goblin Merchant"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nogm"),
                    names: texts(["Ogre Mauler"]),
                    icons: texts(["commandbuttons/btnogre.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 50,
                        level: 5,
                        gold_cost: 300,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 850,
                            hit_point_regeneration: RegenerationRate::from(500),
                            armor: Armor::from(3000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 24,
                                maximum_damage: 27,
                                range: 100,
                                cooldown: Cooldown::from(1350),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Ogre Mauler"]),
                        ubertip_levels: texts([
                            "Large brutal warrior of the Ogre Legion. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nmer"),
                    names: texts(["Mercenary Camp"]),
                    icons: texts(["commandbuttons/btnmercenarycamp.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 3,
                        gold_cost: 50,
                        abilities: identities(["Avul", "Ane2"]),
                        sold_units: identities(["nftb", "nfsp", "ngrk", "nogm"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 150000,
                            regeneration_type: RegenerationType::Absence,
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Mercenary Camp"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nqb1"),
                    names: texts(["Quilbeast"]),
                    icons: texts(["commandbuttons/btnquillbeast.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 3,
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 425,
                            hit_point_regeneration: RegenerationRate::from(500),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 13,
                                maximum_damage: 15,
                                range: 550,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nqb2"),
                    names: texts(["Dire Quilbeast"]),
                    icons: texts(["commandbuttons/btnquillbeast.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 4,
                        abilities: identities(["Afzy"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 515,
                            hit_point_regeneration: RegenerationRate::from(1000),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 26,
                                maximum_damage: 30,
                                range: 550,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nqb3"),
                    names: texts(["Raging Quilbeast"]),
                    icons: texts(["commandbuttons/btnquillbeast.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 5,
                        abilities: identities(["Afzy"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 600,
                            hit_point_regeneration: RegenerationRate::from(1500),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 39,
                                maximum_damage: 45,
                                range: 550,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::MissileSplash,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nqb4"),
                    names: texts(["Berserk Quilbeast"]),
                    icons: texts(["commandbuttons/btnquillbeast.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 6,
                        abilities: identities(["Afzy"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 700,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 52,
                                maximum_damage: 60,
                                range: 550,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::MissileSplash,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osp1"),
                    names: texts(["Serpent Ward"]),
                    icons: texts(["commandbuttons/btnserpentward.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 1,
                        abilities: identities(["ACmi"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 90,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 14,
                                maximum_damage: 16,
                                range: 600,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osp2"),
                    names: texts(["Serpent Ward"]),
                    icons: texts(["commandbuttons/btnserpentward.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 3,
                        abilities: identities(["ACmi"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 165,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 27,
                                maximum_damage: 30,
                                range: 600,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osp3"),
                    names: texts(["Serpent Ward"]),
                    icons: texts(["commandbuttons/btnserpentward.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 4,
                        abilities: identities(["ACmi"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 200,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 46,
                                maximum_damage: 50,
                                range: 600,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("osp4"),
                    names: texts(["Serpent Ward"]),
                    icons: texts(["commandbuttons/btnserpentward.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 20,
                        level: 4,
                        abilities: identities(["ACmi"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 135,
                            hit_point_regeneration: RegenerationRate::from(250),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 41,
                                maximum_damage: 45,
                                range: 600,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::MissileSplash,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Nrob"),
                    names: texts(["Tinker"]),
                    icons: texts(["commandbuttons/btnherotinker.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv", "ANde"]),
                        hero_abilities: identities([
                            "ANsy", "ANcs", "ANeg", "ANrg", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 650,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(3500),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 22,
                                maximum_damage: 28,
                                range: 128,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((300, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((300, RegenerationRate::from(10))),
                            AttributeBase::from((22, 15, 20)),
                            AttributeGrowth::from((
                                GrowthRate::from(2400),
                                GrowthRate::from(1000),
                                GrowthRate::from(2600),
                            )),
                            PrimaryAttribute::Intelligence,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Tinker"]),
                        ubertip_levels: texts([
                            "Cunning Hero, exceptional at disrupting battles and enduring damage. Can learn Pocket Factory, Cluster Rockets, Engineering Upgrade and Robo-Goblin. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Ntin"),
                    names: texts(["Tinker"]),
                    icons: texts(["commandbuttons/btnherotinker.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities([
                            "ANsy", "ANcs", "ANeg", "ANrg", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 650,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(3500),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 22,
                                maximum_damage: 28,
                                range: 128,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((300, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((300, RegenerationRate::from(10))),
                            AttributeBase::from((22, 15, 20)),
                            AttributeGrowth::from((
                                GrowthRate::from(2400),
                                GrowthRate::from(1000),
                                GrowthRate::from(2600),
                            )),
                            PrimaryAttribute::Intelligence,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Tinker"]),
                        ubertip_levels: texts([
                            "Cunning Hero, exceptional at disrupting battles and enduring damage. Can learn Pocket Factory, Cluster Rockets, Engineering Upgrade and Robo-Goblin. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Huth"),
                    names: texts(["Paladin"]),
                    icons: texts(["commandbuttons/btnheropaladin.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities(["AHhb", "AHds", "AHre", "AHad"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 650,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(3900),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 24,
                                maximum_damage: 34,
                                range: 100,
                                cooldown: Cooldown::from(2200),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((255, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((255, RegenerationRate::from(10))),
                            AttributeBase::from((22, 13, 17)),
                            AttributeGrowth::from((
                                GrowthRate::from(2700),
                                GrowthRate::from(1500),
                                GrowthRate::from(1800),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        ubertip_levels: texts([
                            "Warrior Hero, exceptional at defense and augmenting nearby friendly troops. Can learn Holy Light, Divine Shield, Devotion Aura and Resurrection. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ntav"),
                    names: texts(["Tavern"]),
                    icons: texts(["commandbuttons/btntavern.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 3,
                        gold_cost: 50,
                        abilities: identities(["Ane2", "Avul", "Aawa"]),
                        sold_units: identities([
                            "Nalc", "Ntin", "Nfir", "Nngs", "Nbrn", "Npbm", "Nplh", "Nbst", "Npal",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 150000,
                            regeneration_type: RegenerationType::Absence,
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Tavern"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ocat"),
                    names: texts(["Demolisher"]),
                    icons: texts(["commandbuttons/btndemolisher.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        level: 2,
                        gold_cost: 220,
                        abilities: identities(["Abof"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 425,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 72,
                                maximum_damage: 89,
                                range: 1150,
                                cooldown: Cooldown::from(4500),
                                attack_type: AttackType::SiegeAttack,
                                weapon_type: WeaponType::Artillery,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Demolisher"]),
                        ubertip_levels: texts([
                            "Long-range siege weaponry. Effective against buildings but slow and vulnerable. Can learn the Burning Oil ability. Attacks land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("hctw"),
                    names: texts(["Cannon Tower"]),
                    icons: texts(["commandbuttons/btncannontower.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 65,
                        level: 1,
                        gold_cost: 150,
                        abilities: identities(["Abds", "Adts", "Afsh"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 600,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 90,
                                maximum_damage: 111,
                                range: 800,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::SiegeAttack,
                                weapon_type: WeaponType::Artillery,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Cannon Tower"]),
                        ubertip_levels: texts([
                            "Heavy defensive structure. Particularly effective against clusters of troops. Can learn Fragmentation Shards and Magic Sentry ability. Attacks land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftCenter,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nctl"),
                    names: texts(["Corrupted Tree of Life"]),
                    icons: texts(["commandbuttons/btncorruptedtreeoflife.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 110,
                        level: 1,
                        gold_cost: 385,
                        abilities: identities(["Aent", "Aeat", "Aro1", "Atol"]),
                        researches: identities(["ncta"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1500,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 41,
                                maximum_damage: 50,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Corrupted Tree of Life"]),
                        ubertip_levels: texts([
                            "Primary structure, used to train Wisps and entangle gold mines. Can be upgraded to Corrupted Tree of Ages and then Corrupted Tree of Eternity to enable the production of additional types of structures and units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncta"),
                    names: texts(["Corrupted Tree of Ages"]),
                    icons: texts(["commandbuttons/btntreeofages.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 60,
                        level: 1,
                        gold_cost: 270,
                        abilities: identities(["Aent", "Aeat", "Aro1", "Atol"]),
                        researches: identities(["ncte"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 2000,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 49,
                                maximum_damage: 60,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Corrupted Tree of Ages"]),
                        ubertip_levels: texts([
                            "Upgrade to Corrupted Tree of Ages to enable the production of additional types of structures and units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncte"),
                    names: texts(["Corrupted Tree of Eternity"]),
                    icons: texts(["commandbuttons/btntreeofeternity.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 80,
                        level: 1,
                        gold_cost: 995,
                        abilities: identities(["Aent", "Aeat", "Aro1", "Atol"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 2500,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 60,
                                maximum_damage: 74,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Corrupted Tree of Eternity"]),
                        ubertip_levels: texts([
                            "Upgrade to Corrupted Tree of Eternity to enable the production of additional types of structures and units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncaw"),
                    names: texts(["Corrupted Ancient of War"]),
                    icons: texts(["commandbuttons/btncorruptedancientofwar.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 70,
                        level: 1,
                        gold_cost: 255,
                        abilities: identities(["Aeat", "Aro1"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 800,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 45,
                                maximum_damage: 55,
                                range: 128,
                                cooldown: Cooldown::from(2500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Corrupted Ancient of War"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ncap"),
                    names: texts(["Corrupted Ancient Protector"]),
                    icons: texts(["commandbuttons/btncorruptedancientprotector.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 70,
                        level: 3,
                        gold_cost: 240,
                        abilities: identities(["Aeat", "Aro2"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 500,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(2000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 34,
                                maximum_damage: 41,
                                range: 128,
                                cooldown: Cooldown::from(1500),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Corrupted Ancient Protector"]),
                        ubertip_levels: texts([
                            "Defensive Ancient. When rooted in the ground, can hurl enormous rocks at nearby enemy units. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Hleo"),
                    names: texts(["Warrior"]),
                    icons: texts(["commandbuttons/btnleonid.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities(["AHhr", "AHhc", "AHgr", "AHgh", "Aaml"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 700,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(4600),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 26,
                                maximum_damage: 36,
                                range: 100,
                                cooldown: Cooldown::from(2200),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((240, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((240, RegenerationRate::from(10))),
                            AttributeBase::from((24, 12, 16)),
                            AttributeGrowth::from((
                                GrowthRate::from(3000),
                                GrowthRate::from(1300),
                                GrowthRate::from(1700),
                            )),
                            PrimaryAttribute::Strength,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        ubertip_levels: texts([""]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ngad"),
                    names: texts(["Goblin Laboratory"]),
                    icons: texts(["commandbuttons/btnammodump.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 3,
                        gold_cost: 50,
                        abilities: identities(["Andt", "Avul", "Ane2"]),
                        sold_units: identities(["ngsp", "nzep", "ngir"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 150000,
                            regeneration_type: RegenerationType::Absence,
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Goblin Laboratory"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ngsp"),
                    names: texts(["Sapper"]),
                    icons: texts(["commandbuttons/btngoblinsapper.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 25,
                        level: 4,
                        gold_cost: 215,
                        abilities: identities(["Asds"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 100,
                            hit_point_regeneration: RegenerationRate::from(500),
                            defense_type: DefenseType::HeavyArmor,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Sapper"]),
                        ubertip_levels: texts([
                            "Explosive team of goblin sappers. Particularly effective against buildings. Can Kaboom land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nzep"),
                    names: texts(["Zeppelin"]),
                    icons: texts(["commandbuttons/btngoblinzeppelin.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 30,
                        level: 1,
                        gold_cost: 240,
                        abilities: identities(["Sch3", "Achd", "Aloa", "Adro"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 575,
                            regeneration_type: RegenerationType::Absence,
                            defense_type: DefenseType::LightArmor,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Zeppelin"]),
                        ubertip_levels: texts(["Flying air-transport."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ngir"),
                    names: texts(["Shredder"]),
                    icons: texts(["commandbuttons/btnjunkgolem.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 50,
                        level: 4,
                        gold_cost: 375,
                        abilities: identities(["Ahr3"]),
                        specialty: UnitSpecialty::Specialty,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 600,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(3000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 34,
                                maximum_damage: 61,
                                range: 128,
                                cooldown: Cooldown::from(1400),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Shredder"]),
                        ubertip_levels: texts([
                            "Medium melee unit made of iron. Excellent at harvesting large amounts of lumber. Attacks land units and trees.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ugar"),
                    names: texts(["Gargoyle"]),
                    icons: texts(["commandbuttons/btngargoyle.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 35,
                        level: 2,
                        gold_cost: 175,
                        abilities: identities(["Astn", "Aatp"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 410,
                            hit_point_regeneration: RegenerationRate::from(2000),
                            regeneration_type: RegenerationType::Blight,
                            armor: Armor::from(3000),
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 61,
                                maximum_damage: 70,
                                range: 128,
                                cooldown: Cooldown::from(1400),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Gargoyle"]),
                        ubertip_levels: texts([
                            "Flying attack creature. Can learn the Stone Form ability. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Top,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nfsh"),
                    names: texts(["Forest Troll High Priest"]),
                    icons: texts(["commandbuttons/btnforesttrollshadowpriest.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        level: 4,
                        gold_cost: 305,
                        abilities: identities(["Anh2", "ACif", "ACd2"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 450,
                            hit_point_regeneration: RegenerationRate::from(500),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 25,
                                maximum_damage: 32,
                                range: 600,
                                cooldown: Cooldown::from(1800),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            mana_pool: Some(ManaPool::from((300, RegenerationRate::from(750)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Forest Troll High Priest"]),
                        ubertip_levels: texts([
                            "High Priest of healing magic. Hurls fiery missiles. Can cast Abolish Magic and Inner Fire. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nith"),
                    names: texts(["Ice Troll High Priest"]),
                    icons: texts(["commandbuttons/btnicetrollshaman.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        level: 4,
                        gold_cost: 255,
                        abilities: identities(["Anh2", "ACf2", "ACd2"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 450,
                            hit_point_regeneration: RegenerationRate::from(500),
                            defense_type: DefenseType::MediumArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 25,
                                maximum_damage: 32,
                                range: 600,
                                cooldown: Cooldown::from(1800),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            mana_pool: Some(ManaPool::from((300, RegenerationRate::from(750)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Ice Troll High Priest"]),
                        ubertip_levels: texts([
                            "High Priest of healing magic. Can cast Abolish Magic and Frost Armor. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("obar"),
                    names: texts(["Barracks"]),
                    icons: texts(["commandbuttons/btnbarracks.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 60,
                        gold_cost: 180,
                        abilities: identities(["Abds", "Aspi"]),
                        researches: identities(["Robs", "Rotr", "Robk", "Robf"]),
                        trained_units: identities(["ogru", "ohun", "otbk", "ocat"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1200,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Barracks"]),
                        ubertip_levels: texts([
                            "Primary troop production building. Trains Grunts, Headhunters and Demolishers. Also contains the Brute Strength, Berserker, Troll Regeneration, and Burning Oil upgrades.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ogru"),
                    names: texts(["Grunt"]),
                    icons: texts(["commandbuttons/btngrunt.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 30,
                        level: 3,
                        gold_cost: 200,
                        abilities: identities(["Asal", "Aion", "Aobs"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 700,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(1000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 18,
                                maximum_damage: 21,
                                range: 100,
                                cooldown: Cooldown::from(1600),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Train Grunt"]),
                        ubertip_levels: texts([
                            "Brutish Orc warrior. Can learn Brute Strength. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("unp1"),
                    names: texts(["Halls of the Dead"]),
                    icons: texts(["commandbuttons/btnhallofthedead.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 140,
                        level: 2,
                        gold_cost: 545,
                        abilities: identities(["Abgl", "Arlm", "Afr2"]),
                        researches: identities(["Rupm", "unp2"]),
                        trained_units: identities(["uaco"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1750,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 11,
                                maximum_damage: 12,
                                range: 800,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Halls of the Dead"]),
                        ubertip_levels: texts([
                            "Upgrade to Halls of the Dead to enable the production of additional types of structures and units. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("unp2"),
                    names: texts(["Black Citadel"]),
                    icons: texts(["commandbuttons/btnblackcitadel.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 140,
                        level: 3,
                        gold_cost: 870,
                        abilities: identities(["Abgl", "Arlm", "Afr2"]),
                        researches: identities(["Rupm"]),
                        trained_units: identities(["uaco"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 2000,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 13,
                                maximum_damage: 15,
                                range: 800,
                                cooldown: Cooldown::from(1000),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Black Citadel"]),
                        ubertip_levels: texts([
                            "Upgrade to Black Citadel to enable the production of additional types of structures and units. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Nfir"),
                    names: texts(["Firelord"]),
                    icons: texts(["commandbuttons/btnheroavatarofflame.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 55,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv"]),
                        hero_abilities: identities([
                            "ANic", "ANso", "ANlm", "ANvc", "ANia", "AHDq", "AHDw", "AUDq", "AUDw",
                        ]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 475,
                            hit_point_regeneration: RegenerationRate::from(250),
                            armor: Armor::from(4000),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 22,
                                maximum_damage: 28,
                                range: 550,
                                cooldown: Cooldown::from(1800),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            mana_pool: Some(ManaPool::from((270, RegenerationRate::from(10)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((270, RegenerationRate::from(10))),
                            AttributeBase::from((15, 20, 18)),
                            AttributeGrowth::from((
                                GrowthRate::from(2000),
                                GrowthRate::from(1600),
                                GrowthRate::from(2500),
                            )),
                            PrimaryAttribute::Agility,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Firelord"]),
                        ubertip_levels: texts([
                            "Mystical Hero, adept at disrupting spells and dealing large amounts of fire damage. Can learn Soul Burn, Summon Lava Spawn, Incinerate and Volcano. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightEdge,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Eevi"),
                    names: texts(["Demon Hunter"]),
                    icons: texts(["commandbuttons/btnevilillidan.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Hero,
                        construction_time: 40,
                        level: 5,
                        gold_cost: 425,
                        abilities: identities(["AInv", "Ault", "ANcl"]),
                        hero_abilities: identities([
                            "AEmb", "AEim", "AEev", "AEvi", "AIhm", "AIuv",
                        ]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 625,
                            hit_point_regeneration: RegenerationRate::from(500),
                            regeneration_type: RegenerationType::Night,
                            armor: Armor::from(4600),
                            defense_type: DefenseType::HeroArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 24,
                                maximum_damage: 46,
                                range: 100,
                                cooldown: Cooldown::from(1700),
                                attack_type: AttackType::HeroAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            mana_pool: Some(ManaPool::from((240, RegenerationRate::from(10)))),
                        }),
                        hero_attributes: Some(HeroAttributes::from((
                            ManaPool::from((240, RegenerationRate::from(10))),
                            AttributeBase::from((21, 22, 16)),
                            AttributeGrowth::from((
                                GrowthRate::from(2400),
                                GrowthRate::from(1500),
                                GrowthRate::from(2100),
                            )),
                            PrimaryAttribute::Agility,
                        ))),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        ubertip_levels: texts([
                            "Cunning Hero, adept at maneuvering through battles. Can learn Immolation, Evasion, Mana Burn, and Metamorphosis. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ndmg"),
                    names: texts(["Demon Gate"]),
                    icons: texts(["commandbuttons/btndemongate.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        kind: UnitKind::Structure,
                        construction_time: 3,
                        gold_cost: 50,
                        trained_units: identities(["nfel", "ninf", "nbal"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 2000,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::Fortification,
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("nanc"),
                    names: texts(["Crystal Arachnathid"]),
                    icons: texts(["commandbuttons/btnarachnathidgreen.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 40,
                        level: 1,
                        gold_cost: 105,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 200,
                            hit_point_regeneration: RegenerationRate::from(500),
                            armor: Armor::from(2000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 10,
                                maximum_damage: 11,
                                range: 100,
                                cooldown: Cooldown::from(1350),
                                attack_type: AttackType::NormalAttack,
                                weapon_type: WeaponType::NormalWeapon,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Crystal Arachnathid"]),
                        ubertip_levels: texts(["Light melee unit. Attacks land units."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ebsh"),
                    names: texts(["Night Elf Battleship"]),
                    icons: texts(["commandbuttons/btnnightelfbattlecruiser.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 35,
                        level: 6,
                        gold_cost: 500,
                        abilities: identities(["Ault"]),
                        mode: UnitMode::Campaign,
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 1000,
                            regeneration_type: RegenerationType::Absence,
                            armor: Armor::from(5000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 78,
                                maximum_damage: 105,
                                range: 900,
                                cooldown: Cooldown::from(2000),
                                attack_type: AttackType::SiegeAttack,
                                weapon_type: WeaponType::Artillery,
                            })),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Battleship"]),
                        ubertip_levels: texts([
                            "Massive battleship good at destroying enemy ships and bombarding buildings from the sea. Attacks land units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Top,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ndrs"),
                    names: texts(["Draenei Seer"]),
                    icons: texts(["commandbuttons/btndranaimage.blp"]),
                    race: Some(Race::Neutral),
                    definition: ObjectDefinition::from(UnitDefinition::from(UnitBlueprint {
                        construction_time: 30,
                        level: 6,
                        gold_cost: 210,
                        abilities: identities(["ACba", "AChv", "ACsw"]),
                        combat: UnitCombat::from(UnitCombatBlueprint {
                            hit_points: 775,
                            hit_point_regeneration: RegenerationRate::from(1000),
                            defense_type: DefenseType::HeavyArmor,
                            attack: Some(UnitAttack::from(UnitAttackBlueprint {
                                minimum_damage: 36,
                                maximum_damage: 42,
                                range: 600,
                                cooldown: Cooldown::from(1800),
                                attack_type: AttackType::PierceAttack,
                                weapon_type: WeaponType::Missile,
                            })),
                            mana_pool: Some(ManaPool::from((500, RegenerationRate::from(1500)))),
                            ..UnitCombatBlueprint::default()
                        }),
                        ..UnitBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hire Draenei Seer"]),
                        ubertip_levels: texts([
                            "Heavy ranged unit with Brilliance Aura. Can cast Slow and Healing Wave. Attacks land and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
            ]
        }

        fn ability_objects_factory() -> Vec<Object> {
            vec![
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aatp"),
                    names: texts(["Prioritize"]),
                    icons: texts(["commandbuttons/btnairattackon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        ubertip: Some(String::from(
                            "Engages enemy flying units first unless ordered otherwise.",
                        )),
                        code: Some(ObjectIdentity::new("Aatp")),
                        off_state: OffState::from(OffStateBlueprint {
                            icon: Some(String::from("commandbuttons/btnairattackoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Prioritize"]),
                        ubertip_levels: texts([
                            "Engages enemy flying units first unless ordered otherwise.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbff|cffc3dbffClick to Deactivate Prioritize.|r|r",
                        )),
                        off_ubertip: Some(String::from("Returns to default attack behavior.")),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Ahpe"),
                    names: texts(["Phoenix"]),
                    icons: texts(["passivebuttons/pasbtnmarkoffire.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "The Phoenix spreads enchanted flames to nearby enemies, dealing 20 damage on impact and burning them for 2 per second over 10 seconds. Its flames burn with such intensity that the Phoenix damages itself as well. When it dies, it creates an egg that will hatch into a Phoenix.",
                        )),
                        code: Some(ObjectIdentity::new("APai")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Phoenix"]),
                        ubertip_levels: texts([
                            "The Phoenix spreads enchanted flames to nearby enemies, dealing 20 damage on impact and burning them for 2 per second over 10 seconds. Its flames burn with such intensity that the Phoenix damages itself as well. When it dies, it creates an egg that will hatch into a Phoenix.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Adri"),
                    names: texts(["Unload Instant"]),
                    icons: texts(["commandbuttons/btnunload.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from("Unloads all units.")),
                        code: Some(ObjectIdentity::new("Adri")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Unload All"]),
                        ubertip_levels: texts(["Unloads all units."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ACd2"),
                    names: texts(["Abolish Magic"]),
                    icons: texts(["commandbuttons/btndryaddispelmagicon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Dispels positive buffs from enemy units, and negative buffs from friendly units. |n|cffffcc00Deals 150 damage to summoned units.|r",
                        )),
                        code: Some(ObjectIdentity::new("Aadm")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btndryaddispelmagicoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Abolish Magic"]),
                        ubertip_levels: texts([
                            "Dispels positive buffs from enemy units, and negative buffs from friendly units. Deals 150 damage to summoned units.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbffRight-click to activate auto-casting.|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbffRight-click to deactivate auto-casting.|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ACf2"),
                    names: texts(["Frost Armor"]),
                    icons: texts(["commandbuttons/btnfrostarmoron.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Creates a shield of frost around a target friendly unit. The shield adds 3 armor and slows melee units that attack it for 3 seconds. |nLasts 45 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("AUfu")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnfrostarmoroff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Frost Armor"]),
                        ubertip_levels: texts([
                            "Creates a shield of frost around a target friendly unit. The shield adds 3 armor and slows melee units that attack it for 3 seconds. Lasts 45 seconds.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbffRight-click to activate auto-casting.|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbffRight-click to deactivate auto-casting.|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ANso"),
                    names: texts(["Soul Burn"]),
                    icons: texts(["commandbuttons/btnsoulburn.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [12000, 12000, 12000, 12000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Wreaths an enemy unit in magical flames which cause 5 damage per second, prevent the casting of spells, and reduce attack damage by 75%.|nLasts 16 seconds.",
                        )),
                        research_ubertip: Some(String::from(
                            "Wreaths an enemy unit in magical flames which cause damage over time, prevent the casting of spells, and reduce attack damage by 75%.|n|n|cffffcc00Level 1|r - 80 damage over 16 seconds.|n|cffffcc00Level 2|r - 200 damage over 18 seconds.|n|cffffcc00Level 3|r - 340 damage over 20 seconds.|n|nSoul Burn lasts roughly half as long on Heroes.",
                        )),
                        code: Some(ObjectIdentity::new("ANso")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Soul Burn - [Level 1]",
                            "Soul Burn - [Level 2]",
                            "Soul Burn - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Wreaths an enemy unit in magical flames which cause 5 damage per second, prevent the casting of spells, and reduce attack damage by 75%. Lasts 16 seconds.",
                            "Wreaths an enemy unit in magical flames which cause 11.11 damage per second, prevent the casting of spells, and reduce attack damage by 75%. Lasts 18 seconds.",
                            "Wreaths an enemy unit in magical flames which cause 17 damage per second, prevent the casting of spells, and reduce attack damage by 75%. Lasts 20 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ANlm"),
                    names: texts(["Summon Lava Spawn"]),
                    icons: texts(["commandbuttons/btnlavaspawn.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [32000, 32000, 32000, 35000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Summons a Lava Spawn, a resilient and deadly fire creature. As a Lava Spawn deals damage, it consumes the flesh of its target, thereby fueling its fires and eventually splitting into two healthy Lava Spawns.|n|nHas 425 hit points and deals 11 - 27 damage.|nLasts 70 seconds.|n|n|cffffcc00Attacks ground and air units.|r",
                        )),
                        research_ubertip: Some(String::from(
                            "Summons a Lava Spawn, a resilient and deadly fire creature. As a Lava Spawn deals damage, it consumes the flesh of its target, eventually splitting into two healthy Lava Spawns.|nLasts 70 seconds.|n|n|cffffcc00Level 1|r - 425 hit points, 11 - 27 damage.|n|cffffcc00Level 2|r - 550 hit points, 21 - 45 damage.|n|cffffcc00Level 3|r - 700 hit points, 32 - 56 damage.|n|n|cffffcc00Attacks ground and air units.|r",
                        )),
                        code: Some(ObjectIdentity::new("ANlm")),
                        morph_unit: Some(ObjectIdentity::new("nlv1")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Summon Lava Spawn - [Level 1]",
                            "Summon Lava Spawn - [Level 2]",
                            "Summon Lava Spawn - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Summons a Lava Spawn, a resilient and deadly fire creature. As a Lava Spawn deals damage, it consumes the flesh of its target, thereby fueling its fires and eventually splitting into two healthy Lava Spawns. Has 425 hit points and deals 11 - 27 damage. Lasts 70 seconds. Attacks ground and air units.",
                            "Summons a Lava Spawn, a resilient and deadly fire creature. As a Lava Spawn deals damage, it consumes the flesh of its target, thereby fueling its fires and eventually splitting into two healthy Lava Spawns. Has 550 hit points and deals 21 - 45 damage. Lasts 70 seconds. Attacks ground and air units.",
                            "Summons a Lava Spawn, a resilient and deadly fire creature. As a Lava Spawn deals damage, it consumes the flesh of its target, thereby fueling its fires and eventually splitting into two healthy Lava Spawns. Has 700 hit points and deals 32 - 56 damage. Lasts 70 seconds. Attacks ground and air units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ANia"),
                    names: texts(["Incinerate"]),
                    icons: texts(["commandbuttons/btnincinerateon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 2 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc.|n|nIf a unit dies while under this effect, it is incinerated, causing up to 30 damage to all nearby hostile units.",
                        )),
                        research_ubertip: Some(String::from(
                            "Each attack made is enhanced with living flames that cling to the target. These flames add a small amount of damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc.|n|nIf a unit dies while under this effect, it is incinerated, causing significant damage to all nearby hostile units.|n|n|cffffcc00Level 1|r - 2 bonus damage, 30 incineration damage.|n|cffffcc00Level 2|r - 3 bonus damage, 45 incineration damage.|n|cffffcc00Level 3|r - 4 bonus damage, 60 incineration damage.",
                        )),
                        code: Some(ObjectIdentity::new("ANia")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnincinerateoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Incinerate - [Level 1]",
                            "Incinerate - [Level 2]",
                            "Incinerate - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 2 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc. If a unit dies while under this effect, it is incinerated, causing up to 30 damage to all nearby hostile units.",
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 3 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc. If a unit dies while under this effect, it is incinerated, causing up to 45 damage to all nearby hostile units.",
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 4 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc. If a unit dies while under this effect, it is incinerated, causing up to 60 damage to all nearby hostile units.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbffRight-click to activate auto-casting.|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbffRight-click to deactivate auto-casting.|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ANic"),
                    names: texts(["Incinerate"]),
                    icons: texts(["passivebuttons/pasbtnincinerate.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 2 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc.|n|nIf a unit dies while under this effect, it is incinerated, causing up to 30 damage to all nearby hostile units.",
                        )),
                        research_ubertip: Some(String::from(
                            "Each attack made is enhanced with living flames that cling to the target. These flames add a small amount of damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc.|n|nIf a unit dies while under this effect, it is incinerated, causing significant damage to all nearby hostile units.|n|n|cffffcc00Level 1|r - 2 bonus damage, 30 incineration damage.|n|cffffcc00Level 2|r - 3 bonus damage, 45 incineration damage.|n|cffffcc00Level 3|r - 4 bonus damage, 60 incineration damage.",
                        )),
                        code: Some(ObjectIdentity::new("ANic")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Incinerate - [Level 1]",
                            "Incinerate - [Level 2]",
                            "Incinerate - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 2 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc. If a unit dies while under this effect, it is incinerated, causing up to 30 damage to all nearby hostile units.",
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 3 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc. If a unit dies while under this effect, it is incinerated, causing up to 45 damage to all nearby hostile units.",
                            "Each attack made is enhanced with living flames that cling to the target. These flames add 4 damage on the first attack, twice as much on the second attack, three times as much on the third attack, etc. If a unit dies while under this effect, it is incinerated, causing up to 60 damage to all nearby hostile units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ANvc"),
                    names: texts(["Volcano"]),
                    icons: texts(["commandbuttons/btnvolcano.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        class: AbilityClass::Ultimate,
                        cooldowns: [180000, 180000, 180000, 180000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Causes the ground to erupt into a massive Volcano. Every 3 seconds, a wave of molten rocks is hurled from the Volcano at nearby ground units and buildings, causing 125 damage to each target and stunning it for 2 seconds. Buildings take 2 times more damage from molten rocks than units do.|nLasts 35 seconds.",
                        )),
                        research_ubertip: Some(String::from(
                            "Causes the ground to erupt into a massive Volcano. Every 3 seconds, a wave of molten rocks is hurled from the Volcano at nearby ground units and buildings, causing 125 damage to each target and stunning it for 2 seconds. Buildings take 2 times more damage from molten rocks than units do.|nLasts 35 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("ANvc")),
                        morph_unit: Some(ObjectIdentity::new("Volc")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Volcano"]),
                        ubertip_levels: texts([
                            "Causes the ground to erupt into a massive Volcano. Every 3 seconds, a wave of molten rocks is hurled from the Volcano at nearby ground units and buildings, causing 125 damage to each target and stunning it for 2 seconds. Buildings take 2 times more damage from molten rocks than units do. Lasts 35 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Amic"),
                    names: texts(["Call To Arms"]),
                    icons: texts(["commandbuttons/btncalltoarms.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Call all nearby Peasants to the Town Hall to be converted to Militia. |nLasts 42.5 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("Amic")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnbacktowork.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Call to Arms"]),
                        ubertip_levels: texts([
                            "Call all nearby Peasants to the Town Hall to be converted to Militia. Lasts 42.5 seconds.",
                        ]),
                        off_tip: Some(String::from("Back to Work")),
                        off_ubertip: Some(String::from(
                            "Call all nearby Militia to the Town Hall to be converted to Peasants.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ACsw"),
                    names: texts(["Slow"]),
                    icons: texts(["commandbuttons/btnslowon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Slows enemy unit's attack rate by 25% and movement speed by 60%. Lasts 20 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("Aslo")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnslowoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Slow"]),
                        ubertip_levels: texts([
                            "Slows enemy unit's attack rate by 25% and movement speed by 60%. Lasts 20 seconds.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbffRight-click to activate auto-casting.|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbffRight-click to deactivate auto-casting.|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Ault"),
                    names: texts(["Ultravision"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        code: Some(ObjectIdentity::new("Ault")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHgr"),
                    names: texts(["Grit"]),
                    icons: texts(["passivebuttons/pasbtngrit.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 5,
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Every attack against Leonid increases his armor by 0.25, to a maximum of 15. Resets after 5 seconds of not being attacked.",
                        )),
                        research_ubertip: Some(String::from(
                            "Every attack against Leonid increases his armor for a short duration.|n|n|cffffcc00Level 1|r - 0.25 bonus armor per stack, maximum of 15 armor. Resets after 5 seconds.|n|cffffcc00Level 2|r - 0.5 bonus armor per stack, maximum of 15 armor. Resets after 5 seconds. |n|cffffcc00Level 3|r - 0.75 bonus armor per stack, maximum of 15 armor. Resets after 5 seconds.|n|cffffcc00Level 4|r - 1 bonus armor per stack, maximum of 15 armor. Resets after 5 seconds. |n|cffffcc00Level 5|r - 1.25 bonus armor per stack, maximum of 15 armor. Resets after 5 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("AHgr")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Grit - [Level 1]",
                            "Grit - [Level 2]",
                            "Grit - [Level 3]",
                            "Grit - [Level 4]",
                            "Grit - [Level 5]",
                        ]),
                        ubertip_levels: texts([
                            "Every attack against Leonid increases his armor by 0.25, to a maximum of 15. Resets after 5 seconds of not being attacked.",
                            "Every attack against Leonid increases his armor by 0.5, to a maximum of 15. Resets after 5 seconds of not being attacked.",
                            "Every attack against Leonid increases his armor by 0.75, to a maximum of 15. Resets after 5 seconds of not being attacked.",
                            "Every attack against Leonid increases his armor by 1, to a maximum of 15. Resets after 5 seconds of not being attacked.",
                            "Every attack against Leonid increases his armor by 1.25, to a maximum of 15. Resets after 5 seconds of not being attacked.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHhr"),
                    names: texts(["Headsplitter"]),
                    icons: texts(["commandbuttons/btnheadsplitter.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 5,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Empower the next attack, dealing 100 bonus damage and stunning the target for 2 seconds.",
                        )),
                        research_ubertip: Some(String::from(
                            "Empower the next attack, dealing bonus damage and stunning the target.|n|n|cffffcc00Level 1|r - 100 bonus damage, 2 second stun duration.|n|cffffcc00Level 2|r - 150 bonus damage, 2.25 second stun duration. |n|cffffcc00Level 3|r - 200 bonus damage, 2.5 second stun duration.|n|cffffcc00Level 4|r - 250 bonus damage, 3 second stun duration. |n|cffffcc00Level 5|r - 300 bonus damage, 3.5 second stun duration.",
                        )),
                        code: Some(ObjectIdentity::new("AHhr")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Headsplitter - [Level 1]",
                            "Headsplitter - [Level 2]",
                            "Headsplitter - [Level 3]",
                            "Headsplitter - [Level 4]",
                            "Headsplitter - [Level 5]",
                        ]),
                        ubertip_levels: texts([
                            "Empower the next attack, dealing 100 bonus damage and stunning the target for 2 seconds.",
                            "Empower the next attack, dealing 150 bonus damage and stunning the target for 2.25 seconds.",
                            "Empower the next attack, dealing 200 bonus damage and stunning the target for 2.5 seconds.",
                            "Empower the next attack, dealing 250 bonus damage and stunning the target for 3 seconds.",
                            "Empower the next attack, dealing 300 bonus damage and stunning the target for 3.5 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Asal"),
                    names: texts(["Pillage"]),
                    icons: texts(["passivebuttons/pasbtnpillage.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Each attack that does damage to an enemy building also gains resources.",
                        )),
                        code: Some(ObjectIdentity::new("Asal")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Pillage"]),
                        ubertip_levels: texts([
                            "Each attack that does damage to an enemy building also gains resources.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("ACct"),
                    names: texts(["Critical Strike"]),
                    icons: texts(["passivebuttons/pasbtncriticalstrike.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Gives a 20% chance to do 2 times total damage on an attack.",
                        )),
                        code: Some(ObjectIdentity::new("AOcr")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Critical Strike"]),
                        ubertip_levels: texts([
                            "Gives a 20% chance to do 2 times total damage on an attack.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Ahar"),
                    names: texts(["Harvest"]),
                    icons: texts(["commandbuttons/btngathergold.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Middle,
                        ))),
                        ubertip: Some(String::from(
                            "Mines gold from gold mines and harvests lumber from trees.",
                        )),
                        code: Some(ObjectIdentity::new("Ahar")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Middle,
                            ))),
                            icon: Some(String::from("commandbuttons/btnreturngoods.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Gather"]),
                        ubertip_levels: texts([
                            "Mines gold from gold mines and harvests lumber from trees.",
                        ]),
                        off_tip: Some(String::from("Return Resources")),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Amil"),
                    names: texts(["Call to Arms"]),
                    icons: texts(["commandbuttons/btncalltoarms.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        code: Some(ObjectIdentity::new("Amil")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnbacktowork.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Call to Arms"]),
                        off_tip: Some(String::from("Back to Work")),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Ahrp"),
                    names: texts(["Repair"]),
                    icons: texts(["commandbuttons/btnrepairon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Middle,
                        ))),
                        ubertip: Some(String::from(
                            "Repairs mechanical units and structures at the cost of resources.",
                        )),
                        code: Some(ObjectIdentity::new("Arep")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftCenter,
                                Row::Middle,
                            ))),
                            icon: Some(String::from("commandbuttons/btnrepairoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Repair"]),
                        ubertip_levels: texts([
                            "Repairs mechanical units and structures at the cost of resources.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbffRight-click to activate auto-casting.|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbffRight-click to deactivate auto-casting.|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Ahlh"),
                    names: texts(["Improved Lumber Harvesting"]),
                    icons: texts(["passivebuttons/pasbtnhumanlumberupgrade1.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Middle,
                        ))),
                        code: Some(ObjectIdentity::new("APai")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Improved Lumber Harvesting",
                            "Improved Lumber Harvesting",
                            "Advanced Lumber Harvesting",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Adef"),
                    names: texts(["Defend"]),
                    icons: texts(["commandbuttons/btndefend.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Activate to have a 25% chance to reflect Piercing attacks upon the source, and to take only 50% of the damage from attacks that are not reflected. While Defend is active, move speed is reduced by 30%.",
                        )),
                        code: Some(ObjectIdentity::new("Adef")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btndefendstop.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Defend"]),
                        ubertip_levels: texts([
                            "Activate to have a 25% chance to reflect Piercing attacks upon the source, and to take only 50% of the damage from attacks that are not reflected. While Defend is active, move speed is reduced by 30%.",
                        ]),
                        off_tip: Some(String::from("Stop Defend")),
                        off_ubertip: Some(String::from(
                            "Deactivate to move at normal speed, but take regular damage from Piercing attacks.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Abds"),
                    names: texts(["Blight Dispel Small"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        code: Some(ObjectIdentity::new("Abli")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Abdl"),
                    names: texts(["Blight Dispel Large"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        code: Some(ObjectIdentity::new("Abli")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AInv"),
                    names: texts(["Inventory"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        code: Some(ObjectIdentity::new("AInv")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHhb"),
                    names: texts(["Holy Light"]),
                    icons: texts(["commandbuttons/btnholybolt.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [5500, 5500, 5500, 5500, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "A holy light that can heal a friendly living unit for 200 or deal half damage to an enemy Undead unit. Healing pierces spell immunity.",
                        )),
                        research_ubertip: Some(String::from(
                            "A holy light that can heal a friendly living unit or damage an enemy Undead unit. Healing pierces spell immunity. |n|n|cffffcc00Level 1|r - Heals for 200 hit points. |n|cffffcc00Level 2|r - Heals for 400 hit points. |n|cffffcc00Level 3|r - Heals for 600 hit points. ",
                        )),
                        code: Some(ObjectIdentity::new("AHhb")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Holy Light - [Level 1]",
                            "Holy Light - [Level 2]",
                            "Holy Light - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "A holy light that can heal a friendly living unit for 200 or deal half damage to an enemy Undead unit. Healing pierces spell immunity.",
                            "A holy light that can heal a friendly living unit for 400 or deal half damage to an enemy Undead unit. Healing pierces spell immunity.",
                            "A holy light that can heal a friendly living unit for 600 or deal half damage to an enemy Undead unit. Healing pierces spell immunity.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHds"),
                    names: texts(["Divine Shield"]),
                    icons: texts(["commandbuttons/btndivineintervention.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [35000, 50000, 65000, 65000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "An impenetrable shield surrounds this unit, protecting it from all damage and spells for 15 seconds.",
                        )),
                        research_ubertip: Some(String::from(
                            "An impenetrable shield surrounds the Paladin, protecting him from all damage and spells for a set amount of time. |n|n|cffffcc00Level 1|r - Lasts 15 seconds. |n|cffffcc00Level 2|r - Lasts 25 seconds. |n|cffffcc00Level 3|r - Lasts 35 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("AHds")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btndivineshieldoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Divine Shield - [Level 1]",
                            "Divine Shield - [Level 2]",
                            "Divine Shield - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "An impenetrable shield surrounds this unit, protecting it from all damage and spells for 15 seconds.",
                            "An impenetrable shield surrounds this unit, protecting it from all damage and spells for 25 seconds.",
                            "An impenetrable shield surrounds this unit, protecting it from all damage and spells for 35 seconds.",
                        ]),
                        off_tip: Some(String::from("Deactivate Divine Shield")),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHre"),
                    names: texts(["Resurrection"]),
                    icons: texts(["commandbuttons/btnresurrection.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        class: AbilityClass::Ultimate,
                        cooldowns: [240000, 240000, 240000, 240000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Brings back to life the corpses of 6 friendly nearby units.",
                        )),
                        research_ubertip: Some(String::from(
                            "Brings back to life the corpses of 6 friendly nearby units.",
                        )),
                        code: Some(ObjectIdentity::new("AHre")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Resurrection"]),
                        ubertip_levels: texts([
                            "Brings back to life the corpses of 6 friendly nearby units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHad"),
                    names: texts(["Devotion Aura"]),
                    icons: texts(["passivebuttons/pasbtndevotion.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Gives 2 additional armor to nearby friendly units.",
                        )),
                        research_ubertip: Some(String::from(
                            "Gives additional armor to nearby friendly units. |n|n|cffffcc00Level 1|r - Increases base armor by 2. |n|cffffcc00Level 2|r - Increases base armor by 3.5. |n|cffffcc00Level 3|r - Increases base armor by 5.",
                        )),
                        code: Some(ObjectIdentity::new("AHad")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Devotion Aura - [Level 1]",
                            "Devotion Aura - [Level 2]",
                            "Devotion Aura - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Gives 2 additional armor to nearby friendly units.",
                            "Gives 3.5 additional armor to nearby friendly units.",
                            "Gives 5 additional armor to nearby friendly units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHbu"),
                    names: texts(["Build (Human)"]),
                    icons: texts(["commandbuttons/btnhumanbuild.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        code: Some(ObjectIdentity::new("AHbu")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AObu"),
                    names: texts(["Build (Orc)"]),
                    icons: texts(["commandbuttons/btnbasicstruct.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        code: Some(ObjectIdentity::new("AObu")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AUbu"),
                    names: texts(["Build (Undead)"]),
                    icons: texts(["commandbuttons/btnscourgebuild.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        code: Some(ObjectIdentity::new("AUbu")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AEbu"),
                    names: texts(["Build (Night Elf)"]),
                    icons: texts(["commandbuttons/btnnightelfbuild.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        code: Some(ObjectIdentity::new("AEbu")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHtb"),
                    names: texts(["Storm Bolt"]),
                    icons: texts(["commandbuttons/btnstormbolt.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [9000, 9000, 9000, 9000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Throws a magical hammer at a target enemy unit, dealing 100 damage and stunning the target for 5 seconds.",
                        )),
                        research_ubertip: Some(String::from(
                            "A magical hammer that is thrown at an enemy unit, causing damage and stunning the target. |n|n|cffffcc00Level 1|r - 100 damage, 5 second stun. |n|cffffcc00Level 2|r - 200 damage, 5 second stun. |n|cffffcc00Level 3|r - 310 damage, 5 second stun.",
                        )),
                        code: Some(ObjectIdentity::new("AHtb")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Storm Bolt - [Level 1]",
                            "Storm Bolt - [Level 2]",
                            "Storm Bolt - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Throws a magical hammer at a target enemy unit, dealing 100 damage and stunning the target for 5 seconds.",
                            "Throws a magical hammer at a target enemy unit, dealing 200 damage and stunning the target for 5 seconds.",
                            "Throws a magical hammer at a target enemy unit, dealing 310 damage and stunning the target for 5 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aro1"),
                    names: texts(["Root"]),
                    icons: texts(["commandbuttons/btnroot.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Burrows the Ancient's roots into the ground, rendering it immobile, but allowing it to build units. For the Ancient Protector, this allows it to hurl enormous rocks through the air to damage enemy units. Also gives the Ancient Fortified armor.",
                        )),
                        code: Some(ObjectIdentity::new("Aroo")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnuproot.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Root"]),
                        ubertip_levels: texts([
                            "Burrows the Ancient's roots into the ground, rendering it immobile, but allowing it to build units. For the Ancient Protector, this allows it to hurl enormous rocks through the air to damage enemy units. Also gives the Ancient Fortified armor.",
                        ]),
                        off_tip: Some(String::from("Uproot")),
                        off_ubertip: Some(String::from(
                            "Allows the Ancient to pull itself up out of the ground so that it can move and engage units in melee combat. Also gives the Ancient Heavy armor.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aro2"),
                    names: texts(["Root"]),
                    icons: texts(["commandbuttons/btnroot.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Burrows the Ancient's roots into the ground, rendering it immobile, but allowing it to build units. For the Ancient Protector, this allows it to hurl enormous rocks through the air to damage enemy units. Also gives the Ancient Fortified armor.",
                        )),
                        code: Some(ObjectIdentity::new("Aroo")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnuproot.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Root"]),
                        ubertip_levels: texts([
                            "Burrows the Ancient's roots into the ground, rendering it immobile, but allowing it to build units. For the Ancient Protector, this allows it to hurl enormous rocks through the air to damage enemy units. Also gives the Ancient Fortified armor.",
                        ]),
                        off_tip: Some(String::from("Uproot")),
                        off_ubertip: Some(String::from(
                            "Allows the Ancient to pull itself up out of the ground so that it can move and engage units in melee combat. Also gives the Ancient Heavy armor.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aeat"),
                    names: texts(["Eat Tree"]),
                    icons: texts(["commandbuttons/btneattree.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Consume a tree to restore 500 hit points over 30 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("Aeat")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Eat Tree"]),
                        ubertip_levels: texts([
                            "Consume a tree to restore 500 hit points over 30 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Anei"),
                    names: texts(["Select User"]),
                    icons: texts(["commandbuttons/btnselectunit.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Select User"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aent"),
                    names: texts(["Entangle Gold Mine"]),
                    icons: texts(["commandbuttons/btngoldmine.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Entangles the gold mine, allowing Wisps to enter and mine the gold.",
                        )),
                        code: Some(ObjectIdentity::new("Aent")),
                        morph_unit: Some(ObjectIdentity::new("egol")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Entangle Gold Mine"]),
                        ubertip_levels: texts([
                            "Entangles the gold mine, allowing Wisps to enter and mine the gold.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aall"),
                    names: texts(["Shop Sharing, Allied Bldg."]),
                    icons: texts(["commandbuttons/btnselectheroon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        code: Some(ObjectIdentity::new("Aall")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnselectherooff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Apit"),
                    names: texts(["Shop Purchase Item"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        code: Some(ObjectIdentity::new("Apit")),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aneu"),
                    names: texts(["Select Hero"]),
                    icons: texts(["commandbuttons/btnselectheroon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        code: Some(ObjectIdentity::new("Aneu")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnselectherooff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Select Hero"]),
                        off_tip: Some(String::from("Deselect Hero")),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AEev"),
                    names: texts(["Evasion"]),
                    icons: texts(["passivebuttons/pasbtnevasion.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        evasion_chances: [100, 200, 300, 0, 0].map(Chance::from),
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from("Gives a 10% chance to avoid an attack.")),
                        research_ubertip: Some(String::from(
                            "Gives a percent chance to avoid attacks. |n|n|cffffcc00Level 1|r - 10% chance that an opponent misses. |n|cffffcc00Level 2|r - 20% chance that an opponent misses. |n|cffffcc00Level 3|r - 30% chance that an opponent misses.",
                        )),
                        code: Some(ObjectIdentity::new("AEev")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Evasion - [Level 1]",
                            "Evasion - [Level 2]",
                            "Evasion - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Gives a 10% chance to avoid an attack.",
                            "Gives a 20% chance to avoid an attack.",
                            "Gives a 30% chance to avoid an attack.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AEmb"),
                    names: texts(["Mana Burn"]),
                    icons: texts(["commandbuttons/btnmanaburn.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [7000, 6000, 5000, 5000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Sends a bolt of negative energy that burns up to 50 points of a target enemy unit's mana. The mana combusts, dealing damage equal to the amount of mana burned.",
                        )),
                        research_ubertip: Some(String::from(
                            "Sends a bolt of negative energy that burns a target enemy unit's mana. Burned mana combusts, dealing damage to the target equal to the amount of mana burned. |n|n|cffffcc00Level 1|r - Burns up to 50 mana. |n|cffffcc00Level 2|r - Burns up to 100 mana. |n|cffffcc00Level 3|r - Burns up to 150 mana.",
                        )),
                        code: Some(ObjectIdentity::new("AEmb")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Mana Burn - [Level 1]",
                            "Mana Burn - [Level 2]",
                            "Mana Burn - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Sends a bolt of negative energy that burns up to 50 points of a target enemy unit's mana. The mana combusts, dealing damage equal to the amount of mana burned.",
                            "Sends a bolt of negative energy that burns up to 100 points of a target enemy unit's mana. The mana combusts, dealing damage equal to the amount of mana burned.",
                            "Sends a bolt of negative energy that burns up to 150 points of a target enemy unit's mana. The mana combusts, dealing damage equal to the amount of mana burned.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AEim"),
                    names: texts(["Immolation"]),
                    icons: texts(["commandbuttons/btnimmolationon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Activate Immolation to engulf this unit in flames, causing 6 damage per 0.5 second to nearby enemy land units. |nDrains mana until deactivated.",
                        )),
                        research_ubertip: Some(String::from(
                            "Engulfs the Demon Hunter in flames, causing damage to nearby enemy land units. |nDrains mana until deactivated. |n|n|cffffcc00Level 1|r - 6 damage per 0.5 second. |n|cffffcc00Level 2|r - 11 damage per 0.5 second. |n|cffffcc00Level 3|r - 17 damage per 0.5 second.",
                        )),
                        code: Some(ObjectIdentity::new("AEim")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftCenter,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnimmolationoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Activate Immolation - [Level 1]",
                            "Activate Immolation - [Level 2]",
                            "Activate Immolation - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Activate Immolation to engulf this unit in flames, causing 6 damage per 0.5 second to nearby enemy land units. Drains mana until deactivated.",
                            "Activate Immolation to engulf this unit in flames, causing 11 damage per 0.5 second to nearby enemy land units. Drains mana until deactivated.",
                            "Activate Immolation to engulf this unit in flames, causing 17 damage per 0.5 second to nearby enemy land units. Drains mana until deactivated.",
                        ]),
                        off_tip: Some(String::from("Deactivate Immolation")),
                        off_ubertip: Some(String::from(
                            "Deactivate Immolation to stop draining mana.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AEme"),
                    names: texts(["Metamorphosis"]),
                    icons: texts(["commandbuttons/btnmetamorphosis.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        class: AbilityClass::Ultimate,
                        cooldowns: [180000, 180000, 180000, 180000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Transforms the Demon Hunter into a powerful Demon with a ranged attack and 500 bonus hit points. |nLasts 45 seconds.",
                        )),
                        research_ubertip: Some(String::from(
                            "Transforms the Demon Hunter into a powerful Demon with a ranged attack and 500 bonus hit points. |nLasts 45 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("AEme")),
                        morph_unit: Some(ObjectIdentity::new("Edmm")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Metamorphosis"]),
                        ubertip_levels: texts([
                            "Transforms the Demon Hunter into a powerful Demon with a ranged attack and 500 bonus hit points. Lasts 45 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Abur"),
                    names: texts(["Burrow"]),
                    icons: texts(["commandbuttons/btncryptfiendburrow.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "The Crypt Fiend digs into the ground, becomes invisible, and gains a regeneration rate of 5 hit points per second. |nThe Crypt Fiend cannot attack while burrowed.",
                        )),
                        code: Some(ObjectIdentity::new("Abur")),
                        morph_unit: Some(ObjectIdentity::new("ucrm")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btncryptfiendunburrow.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Burrow"]),
                        ubertip_levels: texts([
                            "The Crypt Fiend digs into the ground, becomes invisible, and gains a regeneration rate of 5 hit points per second. The Crypt Fiend cannot attack while burrowed.",
                        ]),
                        off_tip: Some(String::from("Unburrow")),
                        off_ubertip: Some(String::from(
                            "The Crypt Fiend pops out of the ground and becomes visible again.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Abu2"),
                    names: texts(["Burrow"]),
                    icons: texts(["commandbuttons/btncryptfiendburrow.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "The Carrion Beetle digs into the ground and becomes invisible.",
                        )),
                        code: Some(ObjectIdentity::new("Abur")),
                        morph_unit: Some(ObjectIdentity::new("ucsB")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btncryptfiendunburrow.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Burrow"]),
                        ubertip_levels: texts([
                            "The Carrion Beetle digs into the ground and becomes invisible.",
                        ]),
                        off_tip: Some(String::from("Unburrow")),
                        off_ubertip: Some(String::from(
                            "The Carrion Beetle pops out of the ground and becomes visible again.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Abu3"),
                    names: texts(["Burrow"]),
                    icons: texts(["commandbuttons/btncryptfiendburrow.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "The Carrion Beetle digs into the ground and becomes invisible.",
                        )),
                        code: Some(ObjectIdentity::new("Abur")),
                        morph_unit: Some(ObjectIdentity::new("ucsC")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btncryptfiendunburrow.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Burrow"]),
                        ubertip_levels: texts([
                            "The Carrion Beetle digs into the ground and becomes invisible.",
                        ]),
                        off_tip: Some(String::from("Unburrow")),
                        off_ubertip: Some(String::from(
                            "The Carrion Beetle pops out of the ground and becomes visible again.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Asd2"),
                    names: texts(["Kaboom!"]),
                    icons: texts(["commandbuttons/btnselfdestructon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from("Deals 60 damage in a small area.")),
                        code: Some(ObjectIdentity::new("Asds")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnselfdestructoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Kaboom!"]),
                        ubertip_levels: texts(["Deals 60 damage in a small area."]),
                        off_tip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to activate auto-casting.|r|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to deactivate auto-casting.|r|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Asd3"),
                    names: texts(["Kaboom!"]),
                    icons: texts(["commandbuttons/btnselfdestructon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from("Deals 80 damage in a small area.")),
                        code: Some(ObjectIdentity::new("Asds")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnselfdestructoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Kaboom!"]),
                        ubertip_levels: texts(["Deals 80 damage in a small area."]),
                        off_tip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to activate auto-casting.|r|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to deactivate auto-casting.|r|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Asdg"),
                    names: texts(["Kaboom!"]),
                    icons: texts(["commandbuttons/btnselfdestructon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from("Deals 30 damage in a small area.")),
                        code: Some(ObjectIdentity::new("Asds")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnselfdestructoff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Kaboom!"]),
                        ubertip_levels: texts(["Deals 30 damage in a small area."]),
                        off_tip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to activate auto-casting.|r|r",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to deactivate auto-casting.|r|r",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aave"),
                    names: texts(["Destroyer Form"]),
                    icons: texts(["commandbuttons/btndestroyer.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        code: Some(ObjectIdentity::new("Aave")),
                        morph_unit: Some(ObjectIdentity::new("ubsp")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::RightEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnobsidianstatue.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Apxf"),
                    names: texts(["Phoenix Fire"]),
                    icons: texts(["commandbuttons/btnmarkoffire.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Fires down streams of flame, lighting nearby enemies on fire.",
                        )),
                        code: Some(ObjectIdentity::new("Apxf")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Phoenix Fire"]),
                        ubertip_levels: texts([
                            "Fires down streams of flame, lighting nearby enemies on fire.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aenc"),
                    names: texts(["Load"]),
                    icons: texts(["commandbuttons/btnload.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from("Orders a Wisp to enter the gold mine.")),
                        code: Some(ObjectIdentity::new("Aenc")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnunload.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Load"]),
                        ubertip_levels: texts(["Orders a Wisp to enter the gold mine."]),
                        off_tip: Some(String::from("Unload All")),
                        off_ubertip: Some(String::from("Removes all Wisps from the gold mine.")),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Aweb"),
                    names: texts(["Web"]),
                    icons: texts(["commandbuttons/btnwebon.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Binds a target enemy air unit in webbing, forcing it to the ground. Webbed units can be hit as though they were land units. |nLasts 12 seconds.",
                        )),
                        code: Some(ObjectIdentity::new("Aweb")),
                        off_state: OffState::from(OffStateBlueprint {
                            button_position: Some(Coordinate::from((
                                Column::LeftEdge,
                                Row::Bottom,
                            ))),
                            icon: Some(String::from("commandbuttons/btnweboff.blp")),
                            ..OffStateBlueprint::default()
                        }),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Web"]),
                        ubertip_levels: texts([
                            "Binds a target enemy air unit in webbing, forcing it to the ground. Webbed units can be hit as though they were land units. Lasts 12 seconds.",
                        ]),
                        off_tip: Some(String::from(
                            "|cffc3dbff|cffc3dbffRight-click to activate auto-casting.",
                        )),
                        off_ubertip: Some(String::from(
                            "|cffc3dbffRight-click to deactivate auto-casting.",
                        )),
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Asth"),
                    names: texts(["Storm Hammers"]),
                    icons: texts(["passivebuttons/pasbtnstormhammer.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 1,
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        ubertip: Some(String::from(
                            "Causes a Gryphon Rider's attacks to damage multiple units.",
                        )),
                        code: Some(ObjectIdentity::new("Asth")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Storm Hammers"]),
                        ubertip_levels: texts([
                            "Causes a Gryphon Rider's attacks to damage multiple units.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("AHbz"),
                    names: texts(["Blizzard"]),
                    icons: texts(["commandbuttons/btnblizzard.blp"]),
                    definition: ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                        maximum_level: 3,
                        cooldowns: [6000, 6000, 6000, 6000, 0].map(Cooldown::from),
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        default_research_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        ubertip: Some(String::from(
                            "Calls down 6 freezing ice shard waves; each wave deals 30 damage to units in an area.",
                        )),
                        research_ubertip: Some(String::from(
                            "Calls down waves of freezing ice shards that damage units in a target area. |n|n|cffffcc00Level 1|r - 6 waves at 30 damage each. |n|cffffcc00Level 2|r - 8 waves at 40 damage each. |n|cffffcc00Level 3|r - 10 waves at 50 damage each.",
                        )),
                        code: Some(ObjectIdentity::new("AHbz")),
                        ..AbilityBlueprint::default()
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Blizzard - [Level 1]",
                            "Blizzard - [Level 2]",
                            "Blizzard - [Level 3]",
                        ]),
                        ubertip_levels: texts([
                            "Calls down 6 freezing ice shard waves; each wave deals 30 damage to units in an area.",
                            "Calls down 8 freezing ice shard waves; each wave deals 40 damage to units in an area.",
                            "Calls down 10 freezing ice shard waves; each wave deals 50 damage to units in an area.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
            ]
        }

        fn upgrade_objects_factory() -> Vec<Object> {
            vec![
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Rupm"),
                    names: texts(["Backpack"]),
                    icons: texts(["commandbuttons/btnpackbeast.blp"]),
                    race: Some(Race::Undead),
                    definition: ObjectDefinition::from(UpgradeDefinition::from(1)),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Research Backpack"]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Rhde"),
                    names: texts(["Defend"]),
                    icons: texts(["commandbuttons/btndefend.blp"]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UpgradeDefinition::from(1)),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Research Defend"]),
                        ubertip_levels: texts([
                            "Allows Footmen to use the Defend ability, which increases their defensive capabilities against Piercing attacks.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Rhme"),
                    names: texts([
                        "Iron Forged Swords",
                        "Steel Forged Swords",
                        "Mithril Forged Swords",
                    ]),
                    icons: texts([
                        "commandbuttons/btnsteelmelee.blp",
                        "commandbuttons/btnthoriummelee.blp",
                        "commandbuttons/btnarcanitemelee.blp",
                    ]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UpgradeDefinition::from(3)),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Upgrade to Iron Forged Swords",
                            "Upgrade to Steel Forged Swords",
                            "Upgrade to Mithril Forged Swords",
                        ]),
                        ubertip_levels: texts([
                            "Increases the attack damage of Militia, Footmen, Spellbreakers, Dragonhawk Riders, Gryphon Riders and Knights.",
                            "Further increases the attack damage of Militia, Footmen, Spellbreakers, Dragonhawk Riders, Gryphon Riders and Knights.",
                            "Further increases the attack damage of Militia, Footmen, Spellbreakers, Dragonhawk Riders, Gryphon Riders and Knights.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Rhar"),
                    names: texts(["Iron Plating", "Steel Plating", "Mithril Plating"]),
                    icons: texts([
                        "commandbuttons/btnhumanarmorupone.blp",
                        "commandbuttons/btnhumanarmoruptwo.blp",
                        "commandbuttons/btnhumanarmorupthree.blp",
                    ]),
                    race: Some(Race::Human),
                    definition: ObjectDefinition::from(UpgradeDefinition::from(3)),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts([
                            "Upgrade to Iron Plating",
                            "Upgrade to Steel Plating",
                            "Upgrade to Mithril Plating",
                        ]),
                        ubertip_levels: texts([
                            "Increases the armor of Militia, Footmen, Spellbreakers, Knights, Flying Machines and Siege Engines.",
                            "Further increases the armor of Militia, Footmen, Spellbreakers, Knights, Flying Machines and Siege Engines.",
                            "Further increases the armor of Militia, Footmen, Spellbreakers, Knights, Flying Machines and Siege Engines.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Reuv"),
                    names: texts(["Ultravision"]),
                    icons: texts(["commandbuttons/btnultravision.blp"]),
                    race: Some(Race::NightElf),
                    definition: ObjectDefinition::from(UpgradeDefinition::from(1)),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Upgrade to Ultravision"]),
                        ubertip_levels: texts([
                            "Gives Night Elves the ability to see as far at night as they do during the day.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Top,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("Robk"),
                    names: texts(["Berserker Upgrade"]),
                    icons: texts(["commandbuttons/btnheadhunterberserker.blp"]),
                    race: Some(Race::Orc),
                    definition: ObjectDefinition::from(UpgradeDefinition::from(1)),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Berserker Upgrade"]),
                        ubertip_levels: texts([
                            "Transforms Headhunters into Berserkers, giving them increased hit points and the Berserk ability.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftCenter,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
            ]
        }

        fn item_objects_factory() -> Vec<Object> {
            vec![
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("dust"),
                    names: texts(["Dust of Appearance"]),
                    icons: texts(["commandbuttons/btndustofappearance.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::MiscellaneousItem,
                        identities(["AItb"]),
                        Some(ObjectIdentity::new("AItb")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Dust of Appearance"]),
                        ubertip_levels: texts([
                            "Reveals enemy invisible units in an area around the Hero. Contains 2 charges. Lasts 20 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::RightEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("tret"),
                    names: texts(["Tome of Retraining"]),
                    icons: texts(["commandbuttons/btntomeofretraining.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["Aret"]),
                        Some(ObjectIdentity::new("Aret")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Tome of Retraining"]),
                        ubertip_levels: texts([
                            "Unlearns all of the Hero's spells, allowing the Hero to learn different skills.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("prvt"),
                    names: texts(["Periapt of Vitality"]),
                    icons: texts(["commandbuttons/btnperiapt.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PermanentItem,
                        identities(["AIlf"]),
                        Some(ObjectIdentity::new("AIml")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Periapt of Vitality"]),
                        ubertip_levels: texts([
                            "Increases the hit points of the Hero by 150 when worn.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftCenter, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("cnob"),
                    names: texts(["Circlet of Nobility"]),
                    icons: texts(["commandbuttons/btncirclet.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PermanentItem,
                        identities(["AIx2"]),
                        Some(ObjectIdentity::new("AIx2")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Circlet of Nobility"]),
                        ubertip_levels: texts([
                            "Increases the Strength, Agility and Intelligence of the Hero by 2 when worn.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((Column::LeftEdge, Row::Top))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("stel"),
                    names: texts(["Staff of Teleportation"]),
                    icons: texts(["commandbuttons/btnstaffofteleportation.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PermanentItem,
                        identities(["AImt"]),
                        Some(ObjectIdentity::new("AHmt")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Staff of Teleportation"]),
                        ubertip_levels: texts([
                            "Teleports the Hero to the targeted allied land unit or structure.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightEdge,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("pnvl"),
                    names: texts(["Potion of Lesser Invulnerability"]),
                    icons: texts(["commandbuttons/btnlesserinvulneralbility.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["AIvl"]),
                        Some(ObjectIdentity::new("AIvu")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Potion of Lesser Invulnerability"]),
                        ubertip_levels: texts([
                            "Makes the Hero invulnerable to damage for 7 seconds when used. An invulnerable Hero may not be the target of spells or effects.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("shea"),
                    names: texts(["Scroll of Healing"]),
                    icons: texts(["commandbuttons/btnscrolloftownportal.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["AIha"]),
                        Some(ObjectIdentity::new("AIha")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Scroll of Healing"]),
                        ubertip_levels: texts([
                            "Heals 150 hit points to all friendly non-mechanical units around the Hero when used.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftCenter,
                        Row::Bottom,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("spro"),
                    names: texts(["Scroll of Protection"]),
                    icons: texts(["commandbuttons/btnscroll.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["AIda"]),
                        Some(ObjectIdentity::new("AIda")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Scroll of Protection"]),
                        ubertip_levels: texts([
                            "Increases the armor of all friendly units in an area around your Hero by 2 for 30 seconds.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("pinv"),
                    names: texts(["Potion of Invisibility"]),
                    icons: texts(["commandbuttons/btnlesserinvisibility.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["AIv1"]),
                        Some(ObjectIdentity::new("AIvi")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Potion of Invisibility"]),
                        ubertip_levels: texts([
                            "Non-Combat Consumable Renders the Hero invisible for 120 seconds when used. An invisible Hero is untargetable by the enemy unless detected. If the Hero attacks, uses an ability, or casts a spell, the invisibility effect is lost.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("phea"),
                    names: texts(["Potion of Healing"]),
                    icons: texts(["commandbuttons/btnpotiongreensmall.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["AIh1"]),
                        Some(ObjectIdentity::new("AIhe")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Potion of Healing"]),
                        ubertip_levels: texts(["Heals 250 hit points when used."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::LeftEdge,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("bspd"),
                    names: texts(["Boots of Speed"]),
                    icons: texts(["commandbuttons/btnbootsofspeed.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PermanentItem,
                        identities(["AIms"]),
                        Some(ObjectIdentity::new("AIms")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Boots of Speed"]),
                        ubertip_levels: texts([
                            "Increases the movement speed of the Hero when worn.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("stwp"),
                    names: texts(["Scroll of Town Portal"]),
                    icons: texts(["commandbuttons/btnscrolluber.blp"]),
                    definition: ObjectDefinition::from(ItemDefinition::from((
                        ItemClass::PurchasableItem,
                        identities(["AItp"]),
                        Some(ObjectIdentity::new("AItp")),
                    ))),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Purchase Scroll of Town Portal"]),
                        ubertip_levels: texts([
                            "Teleports the Hero and any of its nearby troops to a target friendly town hall.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    default_button_position: Some(Coordinate::from((
                        Column::RightCenter,
                        Row::Middle,
                    ))),
                    ..ObjectBlueprint::default()
                }),
            ]
        }

        fn command_objects_factory() -> Vec<Object> {
            vec![
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdMove"),
                    names: texts(["Move"]),
                    icons: texts(["commandbuttons/btnmove.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Top,
                        ))),
                        tip: Some(String::from("Move")),
                        ubertip: Some(String::from(
                            "Orders your units to move to the target area while ignoring enemy units and attacks. Issuing a move order onto a target unit will cause your unit to follow the target using move orders.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Move"]),
                        ubertip_levels: texts([
                            "Orders your units to move to the target area while ignoring enemy units and attacks. Issuing a move order onto a target unit will cause your unit to follow the target using move orders.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdStop"),
                    names: texts(["Stop"]),
                    icons: texts(["commandbuttons/btnstop.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftCenter,
                            Row::Top,
                        ))),
                        tip: Some(String::from("Stop")),
                        ubertip: Some(String::from(
                            "Orders your units to stop whatever order they were previously given. Units that have been told to stop will attack enemy units and move to engage nearby enemies.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Stop"]),
                        ubertip_levels: texts([
                            "Orders your units to stop whatever order they were previously given. Units that have been told to stop will attack enemy units and move to engage nearby enemies.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdHoldPos"),
                    icons: texts(["commandbuttons/btnholdposition.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightCenter,
                            Row::Top,
                        ))),
                        ..CommandBlueprint::default()
                    })),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdAttack"),
                    names: texts(["Attack"]),
                    icons: texts(["commandbuttons/btnattack.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Top,
                        ))),
                        tip: Some(String::from("Attack")),
                        ubertip: Some(String::from(
                            "Orders your units to move to the target area and attack any enemy units they see on the way. If you order them to attack a specific unit, your units will ignore other enemy units and will attack the targeted unit until it is destroyed.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Attack"]),
                        ubertip_levels: texts([
                            "Orders your units to move to the target area and attack any enemy units they see on the way. If you order them to attack a specific unit, your units will ignore other enemy units and will attack the targeted unit until it is destroyed.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdPatrol"),
                    names: texts(["Patrol"]),
                    icons: texts(["commandbuttons/btnpatrol.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Middle,
                        ))),
                        tip: Some(String::from("Patrol")),
                        ubertip: Some(String::from(
                            "Orders your units to continually move from their current position to the targeted area until given another command. Units on patrol will move to engage enemy units that come within range. Issuing a patrol order onto a target unit will cause your unit to imitate the targeted unit's behavior.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Patrol"]),
                        ubertip_levels: texts([
                            "Orders your units to continually move from their current position to the targeted area until given another command. Units on patrol will move to engage enemy units that come within range. Issuing a patrol order onto a target unit will cause your unit to imitate the targeted unit's behavior.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdRally"),
                    names: texts(["Rally"]),
                    icons: texts(["commandbuttons/btnrallypoint.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Middle,
                        ))),
                        tip: Some(String::from("Set Rally Point")),
                        ubertip: Some(String::from(
                            "Orders units that pop out of the building to immediately attack move to the targeted area. You can rally point gold mines or trees to auto-harvest. You can rally point a unit to have new units follow it when they finish building.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Set Rally Point"]),
                        ubertip_levels: texts([
                            "Orders units that pop out of the building to immediately attack move to the targeted area. You can rally point gold mines or trees to auto-harvest. You can rally point a unit to have new units follow it when they finish building.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdBuild"),
                    names: texts(["Build"]),
                    icons: texts(["commandbuttons/btnbasicstruct.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Build Structure")),
                        ubertip: Some(String::from(
                            "Brings up a list of the available buildings that you may choose to construct.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Structure"]),
                        ubertip_levels: texts([
                            "Brings up a list of the available buildings that you may choose to construct.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdBuildHuman"),
                    names: texts(["Build Human"]),
                    icons: texts(["commandbuttons/btnhumanbuild.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Build Structure")),
                        ubertip: Some(String::from(
                            "Brings up a list of the available buildings that you may choose to construct.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Structure"]),
                        ubertip_levels: texts([
                            "Brings up a list of the available buildings that you may choose to construct.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdBuildOrc"),
                    names: texts(["Build Orc"]),
                    icons: texts(["commandbuttons/btnbasicstruct.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Build Structure")),
                        ubertip: Some(String::from(
                            "Brings up a list of the available buildings that you may choose to construct.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Build Structure"]),
                        ubertip_levels: texts([
                            "Brings up a list of the available buildings that you may choose to construct.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdBuildNightElf"),
                    names: texts(["Build Night Elf"]),
                    icons: texts(["commandbuttons/btnnightelfbuild.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Create Building")),
                        ubertip: Some(String::from(
                            "Brings up a list of the available buildings that you may choose to create.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Create Building"]),
                        ubertip_levels: texts([
                            "Brings up a list of the available buildings that you may choose to create.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdBuildUndead"),
                    names: texts(["Build Undead"]),
                    icons: texts(["commandbuttons/btnscourgebuild.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::LeftEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Summon Building")),
                        ubertip: Some(String::from(
                            "Brings up a list of the available buildings that you may choose to summon.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Summon Building"]),
                        ubertip_levels: texts([
                            "Brings up a list of the available buildings that you may choose to summon.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdCancel"),
                    names: texts(["Cancel"]),
                    icons: texts(["commandbuttons/btncancel.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Cancel")),
                        ubertip: Some(String::from(
                            "Drops the current un-issued order and allows you to select a different order.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Cancel"]),
                        ubertip_levels: texts([
                            "Drops the current un-issued order and allows you to select a different order.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdCancelBuild"),
                    names: texts(["Cancel Build"]),
                    icons: texts(["commandbuttons/btncancel.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Cancel")),
                        ubertip: Some(String::from(
                            "Drops the current un-issued order and allows you to select a different order.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Cancel"]),
                        ubertip_levels: texts([
                            "Drops the current un-issued order and allows you to select a different order.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdCancelTrain"),
                    names: texts(["Cancel Train"]),
                    icons: texts(["commandbuttons/btncancel.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Cancel")),
                        ubertip: Some(String::from("Stops training the current unit.")),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Cancel"]),
                        ubertip_levels: texts(["Stops training the current unit."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdCancelRevive"),
                    names: texts(["Cancel Revive"]),
                    icons: texts(["commandbuttons/btncancel.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Bottom,
                        ))),
                        tip: Some(String::from("Cancel")),
                        ubertip: Some(String::from("Stops reviving the current unit.")),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Cancel"]),
                        ubertip_levels: texts(["Stops reviving the current unit."]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdSelectSkill"),
                    names: texts(["Select Skill"]),
                    icons: texts(["commandbuttons/btnskillz.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Middle,
                        ))),
                        tip: Some(String::from("Hero Abilities")),
                        ubertip: Some(String::from(
                            "Opens the abilities menu and allows you to assign unused points to the Heroes' abilities.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Hero Abilities"]),
                        ubertip_levels: texts([
                            "Opens the abilities menu and allows you to assign unused points to the Heroes' abilities.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
                Object::from(ObjectBlueprint {
                    identity: ObjectIdentity::new("CmdAttackGround"),
                    names: texts(["Attack Ground"]),
                    icons: texts(["commandbuttons/btnattackground.blp"]),
                    definition: ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                        default_button_position: Some(Coordinate::from((
                            Column::RightEdge,
                            Row::Middle,
                        ))),
                        tip: Some(String::from("Attack Ground")),
                        ubertip: Some(String::from(
                            "Orders your units to fire at the targeted area of ground until they are told to stop or are given another order.",
                        )),
                    })),
                    text: ObjectText::from(ObjectTextBlueprint {
                        tip_levels: texts(["Attack Ground"]),
                        ubertip_levels: texts([
                            "Orders your units to fire at the targeted area of ground until they are told to stop or are given another order.",
                        ]),
                        ..ObjectTextBlueprint::default()
                    }),
                    ..ObjectBlueprint::default()
                }),
            ]
        }

        fn default_hotkeys_factory() -> Vec<SectionHotkeys> {
            vec![
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ACd2"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ACsw"),
                    hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEev"),
                    research_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEim"),
                    hotkey: Some(String::from("L")),
                    off_hotkey: Some(String::from("L")),
                    research_hotkey: Some(String::from("L")),
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEmb"),
                    hotkey: Some(String::from("B")),
                    research_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEme"),
                    hotkey: Some(String::from("T")),
                    research_hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHad"),
                    research_hotkey: Some(String::from("V")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHbz"),
                    hotkey: Some(String::from("B")),
                    research_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHds"),
                    hotkey: Some(String::from("D")),
                    off_hotkey: Some(String::from("D")),
                    research_hotkey: Some(String::from("D")),
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHg1"),
                    hotkey: Some(String::from("E")),
                    research_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHgr"),
                    hotkey: Some(String::from("E")),
                    research_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHh1"),
                    hotkey: Some(String::from("Q")),
                    research_hotkey: Some(String::from("Q")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHhb"),
                    hotkey: Some(String::from("T")),
                    research_hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHhr"),
                    hotkey: Some(String::from("Q")),
                    research_hotkey: Some(String::from("Q")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHre"),
                    hotkey: Some(String::from("R")),
                    research_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHtb"),
                    hotkey: Some(String::from("T")),
                    research_hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANia"),
                    hotkey: Some(String::from("C")),
                    research_hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANic"),
                    hotkey: Some(String::from("C")),
                    research_hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANlm"),
                    hotkey: Some(String::from("W")),
                    research_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANso"),
                    hotkey: Some(String::from("B")),
                    research_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANvc"),
                    hotkey: Some(String::from("V")),
                    research_hotkey: Some(String::from("V")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aatp"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aave"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Abu2"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Abu3"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Abur"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Adef"),
                    hotkey: Some(String::from("D")),
                    off_hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Adri"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aeat"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aenc"),
                    hotkey: Some(String::from("L")),
                    off_hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aent"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Ahar"),
                    hotkey: Some(String::from("G")),
                    off_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Ahrp"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Amic"),
                    hotkey: Some(String::from("C")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Amil"),
                    hotkey: Some(String::from("C")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Anei"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aro1"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aro2"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Asd2"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Asd3"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Asdg"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aweb"),
                    hotkey: Some(String::from("W")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdAttack"),
                    hotkey: Some(String::from("A")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdAttackGround"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuild"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildHuman"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildNightElf"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildOrc"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildUndead"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancel"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancelBuild"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancelRevive"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancelTrain"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdHoldPos"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdMove"),
                    hotkey: Some(String::from("M")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdPatrol"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdRally"),
                    hotkey: Some(String::from("Y")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdSelectSkill"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdStop"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Edem"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Hleo"),
                    hotkey: Some(String::from("L")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Hpal"),
                    hotkey: Some(String::from("L")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nal2"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nal3"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nalc"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nalm"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nfir"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nrob"),
                    hotkey: Some(String::from("Z")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Ntin"),
                    hotkey: Some(String::from("Z")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Reuv"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rhar"),
                    hotkey: Some(String::from("P,P,P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rhde"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rhme"),
                    hotkey: Some(String::from("S,S,S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Robk"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rupm"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("bspd"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("cnob"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("dust"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("eaom"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("etoa"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("etol"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("etrp"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ewsp"),
                    hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("halt"),
                    hotkey: Some(String::from("A")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hars"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hbar"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hbla"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hcas"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hctw"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hfoo"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hgtw"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hhou"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hkee"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hmil"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hmtm"),
                    hotkey: Some(String::from("M")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hmtt"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hpea"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hrtt"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("htow"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncg1"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncg2"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncg3"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncgb"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nfsh"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ngad"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ngir"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ngme"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ngsp"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nmer"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nogm"),
                    hotkey: Some(String::from("M")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nqb2"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ntav"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nzep"),
                    hotkey: Some(String::from("Z")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("obar"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ocat"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ogru"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ohun"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("opeo"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("otbk"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("otto"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("phea"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("pinv"),
                    hotkey: Some(String::from("I")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("pnvl"),
                    hotkey: Some(String::from("N")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("prvt"),
                    hotkey: Some(String::from("V")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("shea"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("spro"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("stel"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("stwp"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("tret"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("uaco"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ubsp"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ucry"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ucs2"),
                    hotkey: Some(String::from("")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ugar"),
                    hotkey: Some(String::from("A")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("unp1"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("unp2"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("unpl"),
                    hotkey: Some(String::from("N")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("uobs"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
            ]
        }

        fn localized_hotkeys_factory() -> Vec<SectionHotkeys> {
            vec![
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ACd2"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ACf2"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ACsw"),
                    hotkey: Some(String::from("W")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEev"),
                    research_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEim"),
                    hotkey: Some(String::from("L")),
                    off_hotkey: Some(String::from("L")),
                    research_hotkey: Some(String::from("L")),
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEmb"),
                    hotkey: Some(String::from("B")),
                    research_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AEme"),
                    hotkey: Some(String::from("T")),
                    research_hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHad"),
                    research_hotkey: Some(String::from("V")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHbz"),
                    hotkey: Some(String::from("B")),
                    research_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHds"),
                    hotkey: Some(String::from("D")),
                    off_hotkey: Some(String::from("D")),
                    research_hotkey: Some(String::from("D")),
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHg1"),
                    hotkey: Some(String::from("E")),
                    research_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHgr"),
                    hotkey: Some(String::from("E")),
                    research_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHh1"),
                    hotkey: Some(String::from("Q")),
                    research_hotkey: Some(String::from("Q")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHhb"),
                    hotkey: Some(String::from("T")),
                    research_hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHhr"),
                    hotkey: Some(String::from("Q")),
                    research_hotkey: Some(String::from("Q")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHre"),
                    hotkey: Some(String::from("R")),
                    research_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("AHtb"),
                    hotkey: Some(String::from("T")),
                    research_hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANia"),
                    hotkey: Some(String::from("C")),
                    research_hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANic"),
                    hotkey: Some(String::from("C")),
                    research_hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANlm"),
                    hotkey: Some(String::from("W")),
                    research_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANso"),
                    hotkey: Some(String::from("B")),
                    research_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ANvc"),
                    hotkey: Some(String::from("V")),
                    research_hotkey: Some(String::from("V")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aatp"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Abu2"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Abu3"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Abur"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Adef"),
                    hotkey: Some(String::from("D")),
                    off_hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Adri"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aeat"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aenc"),
                    hotkey: Some(String::from("L")),
                    off_hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aent"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Ahar"),
                    hotkey: Some(String::from("G")),
                    off_hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Ahrp"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Amic"),
                    hotkey: Some(String::from("C")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Amil"),
                    hotkey: Some(String::from("C")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Anei"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aneu"),
                    hotkey: Some(String::from("J")),
                    off_hotkey: Some(String::from("J")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aro1"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aro2"),
                    hotkey: Some(String::from("R")),
                    off_hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Asd2"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Asd3"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Asdg"),
                    hotkey: Some(String::from("B")),
                    off_hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Aweb"),
                    hotkey: Some(String::from("W")),
                    off_hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdAttack"),
                    hotkey: Some(String::from("A")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdAttackGround"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuild"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildHuman"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildNightElf"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildOrc"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdBuildUndead"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancel"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancelBuild"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancelRevive"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdCancelTrain"),
                    hotkey: Some(String::from("27")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdHoldPos"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdMove"),
                    hotkey: Some(String::from("M")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdPatrol"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdRally"),
                    hotkey: Some(String::from("Y")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdSelectSkill"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("CmdStop"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Edem"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Eevi"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Hleo"),
                    hotkey: Some(String::from("e")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Hpal"),
                    hotkey: Some(String::from("L")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Huth"),
                    hotkey: Some(String::from("L")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nal2"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nal3"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nalc"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nalm"),
                    hotkey: Some(String::from("X")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nfir"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Nrob"),
                    hotkey: Some(String::from("Z")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Ntin"),
                    hotkey: Some(String::from("Z")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Reuv"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rhar"),
                    hotkey: Some(String::from("P,P,P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rhde"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rhme"),
                    hotkey: Some(String::from("S,S,S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Robk"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("Rupm"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("bspd"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("cnob"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("dust"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("eaom"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ebsh"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("etoa"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("etol"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("etrp"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ewsp"),
                    hotkey: Some(String::from("W")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("halt"),
                    hotkey: Some(String::from("A")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hars"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hbar"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hbla"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hcas"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hctw"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hfoo"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hgtw"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hhou"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hkee"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hmtm"),
                    hotkey: Some(String::from("M")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hmtt"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hpea"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("hrtt"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("htow"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncap"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncaw"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncg1"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncg2"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncg3"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncgb"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncta"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ncte"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nctl"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nfsh"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ngir"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ngsp"),
                    hotkey: Some(String::from("S")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nogm"),
                    hotkey: Some(String::from("M")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("nzep"),
                    hotkey: Some(String::from("Z")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("obar"),
                    hotkey: Some(String::from("B")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ocat"),
                    hotkey: Some(String::from("D")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ogru"),
                    hotkey: Some(String::from("G")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ohun"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("opeo"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("otbk"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("otto"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("phea"),
                    hotkey: Some(String::from("P")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("pinv"),
                    hotkey: Some(String::from("I")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("pnvl"),
                    hotkey: Some(String::from("N")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("prvt"),
                    hotkey: Some(String::from("V")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("shea"),
                    hotkey: Some(String::from("H")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("spro"),
                    hotkey: Some(String::from("R")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("stel"),
                    hotkey: Some(String::from("E")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("stwp"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("tret"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("uaco"),
                    hotkey: Some(String::from("C")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ubsp"),
                    hotkey: Some(String::from("T")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ucrm"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ucry"),
                    hotkey: Some(String::from("F")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("ugar"),
                    hotkey: Some(String::from("A")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("unp1"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("unp2"),
                    hotkey: Some(String::from("U")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("unpl"),
                    hotkey: Some(String::from("N")),
                    ..SectionHotkeysBlueprint::default()
                }),
                SectionHotkeys::from(SectionHotkeysBlueprint {
                    section: String::from("uobs"),
                    hotkey: Some(String::from("O")),
                    ..SectionHotkeysBlueprint::default()
                }),
            ]
        }

        fn system_hotkeys_factory() -> Vec<SystemHotkey> {
            vec![
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("itm1"),
                    comment: String::from("Item slot 1"),
                    default_key_code: 103,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("itm2"),
                    comment: String::from("Item slot 2"),
                    default_key_code: 104,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("itm3"),
                    comment: String::from("Item slot 3"),
                    default_key_code: 100,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("itm4"),
                    comment: String::from("Item slot 4"),
                    default_key_code: 101,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("itm5"),
                    comment: String::from("Item slot 5"),
                    default_key_code: 97,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("itm6"),
                    comment: String::from("Item slot 6"),
                    default_key_code: 98,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("her1"),
                    comment: String::from("Hero selection 1"),
                    default_key_code: 112,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("her2"),
                    comment: String::from("Hero selection 2"),
                    default_key_code: 113,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("her3"),
                    comment: String::from("Hero selection 3"),
                    default_key_code: 114,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Game,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("QSav"),
                    comment: String::from("Quick save"),
                    default_key_code: 117,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Menu,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("Ctr1"),
                    comment: String::from("Ctrl group 1"),
                    default_key_code: 49,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::ControlGroup,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("Ctr2"),
                    comment: String::from("Ctrl group 2"),
                    default_key_code: 50,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::ControlGroup,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("THer"),
                    comment: String::from("Toggle heros panel"),
                    default_key_code: 72,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Observer,
                }),
                SystemHotkey::from(SystemHotkeyBlueprint {
                    section: ObjectIdentity::new("TRpl"),
                    comment: String::from("Toggle replay panel"),
                    default_key_code: 82,
                    default_modifier: HotkeyModifier::Absence,
                    class: SystemHotkeyClass::Replay,
                }),
            ]
        }
    }
}
