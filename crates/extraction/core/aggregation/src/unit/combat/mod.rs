use crate::source::ObjectSource;
use crate::source::cells::SourceCells;
use crate::unit::hero::HeroRow;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::unit::ManaPool;
use extraction_core_record::objects::object::definition::unit::combat::UnitCombat;
use extraction_core_record::objects::object::definition::unit::combat::attack::UnitAttack;
use extraction_core_record::quantity::{Armor, Cooldown, RegenerationRate};
use extraction_core_rule::thousandths::Thousandths;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CombatRow<'source> {
    cells: SourceCells<'source>,
    primary_bonus: u32,
}

impl Layer for CombatRow<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for CombatRow<'_> {}

impl CombatRow<'_> {
    fn parse_thousandths(&self, column_names: &[&str]) -> Thousandths {
        let quantity: f32 = self.cells.parse_quantity(column_names);
        Thousandths::from(quantity)
    }

    fn maybe_mana_pool(&self) -> Option<ManaPool> {
        let mana: u32 = self.cells.parse_quantity(&["realM", "Mana"]);
        let regeneration = u32::from(self.parse_thousandths(&["regenMana"]));
        let mana_pool = ManaPool {
            mana,
            regeneration: RegenerationRate::from(regeneration),
        };
        (mana > 0).then_some(mana_pool)
    }

    fn maybe_attack(&self) -> Option<UnitAttack> {
        let cells = self.cells;
        let weapon_count: u32 = cells.parse_quantity(&["weapsOn"]);
        let damage_bonus: u32 = cells.parse_quantity(&["dmgplus1"]);
        let dice_count: u32 = cells.parse_quantity(&["dice1"]);
        let side_count: u32 = cells.parse_quantity(&["sides1"]);
        let minimum_damage = cells
            .maybe_quantity(&["mindmg1"])
            .unwrap_or(damage_bonus + dice_count);
        let maximum_damage = cells
            .maybe_quantity(&["maxdmg1"])
            .unwrap_or(damage_bonus + dice_count * side_count);
        let has_attack = weapon_count > 0 && (minimum_damage > 0 || maximum_damage > 0);
        let cooldown = u32::from(self.parse_thousandths(&["cool1"]));
        let attack = UnitAttack {
            minimum_damage: minimum_damage + self.primary_bonus,
            maximum_damage: maximum_damage + self.primary_bonus,
            range: cells.parse_quantity(&["rangeN1"]),
            cooldown: Cooldown::from(cooldown),
            attack_type: cells.parse_kind("atkType1"),
            weapon_type: cells.parse_kind("weapTp1"),
        };
        has_attack.then_some(attack)
    }
}

impl<'source> From<ObjectSource<'source>> for CombatRow<'source> {
    fn from(source: ObjectSource<'source>) -> Self {
        let hero_row = HeroRow::from(source);
        Self {
            cells: source.cells(),
            primary_bonus: hero_row.compute_primary_bonus(),
        }
    }
}

impl From<CombatRow<'_>> for UnitCombat {
    fn from(row: CombatRow<'_>) -> Self {
        let cells = row.cells;
        let regeneration = u32::from(row.parse_thousandths(&["regenHP"]));
        let armor = i32::from(row.parse_thousandths(&["realdef", "def"]));
        Self {
            hit_points: cells.parse_quantity(&["realHP", "HP"]),
            hit_point_regeneration: RegenerationRate::from(regeneration),
            regeneration_type: cells.parse_kind("regenType"),
            armor: Armor::from(armor),
            defense_type: cells.parse_kind("defType"),
            attack: row.maybe_attack(),
            mana_pool: row.maybe_mana_pool(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use extraction_core_record::objects::object::definition::unit::combat::DefenseType;
    use extraction_core_record::objects::object::definition::unit::combat::RegenerationType;
    use extraction_core_record::objects::object::definition::unit::combat::attack::{
        AttackType, WeaponType,
    };
    use extraction_core_rule::game_data::GameData;

    mod fixture {
        use super::*;

        pub(super) fn combat_factory(table_text: &str) -> UnitCombat {
            let game_data = game_data_factory(&[("unitdata.slk", table_text)]);
            row_combat_factory(&game_data)
        }

        pub(super) fn row_combat_factory(game_data: &GameData) -> UnitCombat {
            let source = ObjectSource {
                game_data,
                identity_text: "hfoo",
            };
            UnitCombat::from(CombatRow::from(source))
        }
    }

    #[test]
    fn a_row_states_the_combat_of_a_unit() {
        let table_text = "unitID|HP|realHP|regenHP|regenType|def|defType|weapsOn|dmgplus1|dice1|\
                          sides1|rangeN1|cool1|atkType1|weapTp1|Mana|realM|regenMana\n\
                          hfoo|400|420|0.25|always|2|large|1|11|1|2|90|1.35|normal|normal|\
                          100|200|0.667";

        let combat = fixture::combat_factory(table_text);

        let attack = UnitAttack {
            minimum_damage: 12,
            maximum_damage: 13,
            range: 90,
            cooldown: Cooldown::from(1350),
            attack_type: AttackType::from("normal"),
            weapon_type: WeaponType::from("normal"),
        };
        let mana_pool = ManaPool {
            mana: 200,
            regeneration: RegenerationRate::from(667),
        };
        let expectation = UnitCombat {
            hit_points: 420,
            hit_point_regeneration: RegenerationRate::from(250),
            regeneration_type: RegenerationType::from("always"),
            armor: Armor::from(2000),
            defense_type: DefenseType::from("large"),
            attack: Some(attack),
            mana_pool: Some(mana_pool),
        };
        assert_eq!(combat, expectation);
    }

    #[test]
    fn the_primary_attribute_increases_the_damage_of_a_hero() {
        let table_text = "unitID|weapsOn|mindmg1|maxdmg1|STR|AGI|INT|Primary\n\
                          hfoo|1|2|12|22|13|17|STR";

        let combat = fixture::combat_factory(table_text);

        let attack = combat.attack.unwrap();
        assert_eq!((attack.minimum_damage, attack.maximum_damage), (24, 34));
    }

    #[test]
    fn a_unit_without_a_weapon_or_damage_has_no_attack() {
        let table_texts = [
            "unitID|weapsOn|dmgplus1\nhfoo|0|5",
            "unitID|weapsOn|dmgplus1\nhfoo|1|0",
        ];

        let combats = table_texts.map(fixture::combat_factory);

        let attacks = combats.map(|combat| combat.attack);
        assert_eq!(attacks, [None, None]);
    }

    #[test]
    fn a_unit_without_a_row_has_the_standard_of_combat() {
        let game_data = GameData::default();

        let combat = fixture::row_combat_factory(&game_data);

        assert_eq!(combat, UnitCombat::default());
    }
}
