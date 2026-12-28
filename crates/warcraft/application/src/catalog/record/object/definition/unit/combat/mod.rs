pub mod attack;

use crate::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
use crate::combat::DefenseType;
use crate::unit::RegenerationType;
use attack::AttackRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use warcraft_core_quantity::{Armor, RegenerationRate};
use warcraft_core_unit::{ManaPool, UnitAttack, UnitCombat, UnitCombatBlueprint};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CombatRecord {
    pub hit_points: u32,
    pub hit_point_regeneration: u32,
    pub regeneration_type: RegenerationType,
    pub armor: i32,
    pub defense_type: DefenseType,
    pub attack: Option<AttackRecord>,
    pub mana_pool: Option<ManaPoolRecord>,
}

impl Layer for CombatRecord {
    type Layer = ApplicationLayer;
}

impl From<CombatRecord> for UnitCombat {
    fn from(record: CombatRecord) -> Self {
        let CombatRecord {
            hit_points,
            hit_point_regeneration,
            regeneration_type,
            armor,
            defense_type,
            attack,
            mana_pool,
        } = record;
        Self::from(UnitCombatBlueprint {
            hit_points,
            hit_point_regeneration: RegenerationRate::from(hit_point_regeneration),
            regeneration_type: warcraft_core_unit::RegenerationType::from(regeneration_type),
            armor: Armor::from(armor),
            defense_type: warcraft_core_combat::DefenseType::from(defense_type),
            attack: attack.map(UnitAttack::from),
            mana_pool: mana_pool.map(ManaPool::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::record::object::definition::unit::combat::attack::AttackRecord;

    #[test]
    fn the_record_of_a_combat_converts_into_its_counterpart_of_the_core() {
        let record = CombatRecord {
            hit_points: 300,
            hit_point_regeneration: 250,
            regeneration_type: RegenerationType::Night,
            armor: -2000,
            defense_type: DefenseType::HeavyArmor,
            attack: Some(AttackRecord {
                range: 90,
                ..AttackRecord::default()
            }),
            mana_pool: Some(ManaPoolRecord {
                mana: 200,
                regeneration: 0,
            }),
        };

        let counterpart = UnitCombat::from(record);

        let expectation = UnitCombat::from(UnitCombatBlueprint {
            hit_points: 300,
            hit_point_regeneration: RegenerationRate::from(250),
            regeneration_type: warcraft_core_unit::RegenerationType::Night,
            armor: Armor::from(-2000),
            defense_type: warcraft_core_combat::DefenseType::HeavyArmor,
            attack: Some(UnitAttack::from(AttackRecord {
                range: 90,
                ..AttackRecord::default()
            })),
            mana_pool: Some(ManaPool::from((200, RegenerationRate::from(0)))),
        });
        assert_eq!(counterpart, expectation);
    }
}
