pub mod attack;
pub mod defense_type;
pub mod regeneration_type;

use crate::document::default_value::DefaultValue;
use crate::document::object::definition::unit::mana_pool::ManaPoolRecord;
use attack::AttackRecord;
use defense_type::DefenseTypeRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use regeneration_type::RegenerationTypeRecord;
use serde::{Deserialize, Serialize};
use warcraft_core_combat::DefenseType;
use warcraft_core_quantity::{Armor, RegenerationRate};
use warcraft_core_unit::{ManaPool, RegenerationType, UnitAttack, UnitCombat, UnitCombatBlueprint};

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct CombatRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub hit_points: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub hit_point_regeneration: u32,
    #[serde(
        with = "RegenerationTypeRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub regeneration_type: RegenerationType,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub armor: i32,
    #[serde(
        with = "DefenseTypeRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub defense_type: DefenseType,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub attack: Option<AttackRecord>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub mana_pool: Option<ManaPoolRecord>,
}

impl Layer for CombatRecord {
    type Layer = InfrastructureLayer;
}

impl From<UnitCombat> for CombatRecord {
    fn from(combat: UnitCombat) -> Self {
        Self {
            hit_points: combat.hit_points(),
            hit_point_regeneration: combat.hit_point_regeneration().thousandth_count(),
            regeneration_type: combat.regeneration_type(),
            armor: combat.armor().thousandth_count(),
            defense_type: combat.defense_type(),
            attack: combat.maybe_attack().map(AttackRecord::from),
            mana_pool: combat.maybe_mana_pool().map(ManaPoolRecord::from),
        }
    }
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
            regeneration_type,
            armor: Armor::from(armor),
            defense_type,
            attack: attack.map(UnitAttack::from),
            mana_pool: mana_pool.map(ManaPool::from),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combat_reads_from_its_text() {
        let text = r#"{"hit_points":300,"hit_point_regeneration":250,"regeneration_type":"night","armor":-2000,"defense_type":"heavy_armor","attack":{"range":90},"mana_pool":{"mana":200}}"#;
        let attack = AttackRecord {
            range: 90,
            ..AttackRecord::default()
        };
        let mana_pool = ManaPoolRecord {
            mana: 200,
            regeneration: 0,
        };
        let definition = UnitCombat::from(UnitCombatBlueprint {
            hit_points: 300,
            hit_point_regeneration: RegenerationRate::from(250),
            regeneration_type: RegenerationType::Night,
            armor: Armor::from(-2000),
            defense_type: DefenseType::HeavyArmor,
            attack: Some(UnitAttack::from(attack)),
            mana_pool: Some(ManaPool::from(mana_pool)),
        });

        let record: CombatRecord = serde_json::from_str(text).unwrap();

        assert_eq!(UnitCombat::from(record), definition);
    }

    #[test]
    fn a_combat_serializes_as_its_text() {
        let attack = AttackRecord {
            range: 90,
            ..AttackRecord::default()
        };
        let mana_pool = ManaPoolRecord {
            mana: 200,
            regeneration: 0,
        };
        let definition = UnitCombat::from(UnitCombatBlueprint {
            hit_points: 300,
            hit_point_regeneration: RegenerationRate::from(250),
            regeneration_type: RegenerationType::Night,
            armor: Armor::from(-2000),
            defense_type: DefenseType::HeavyArmor,
            attack: Some(UnitAttack::from(attack)),
            mana_pool: Some(ManaPool::from(mana_pool)),
        });

        let record = CombatRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"hit_points":300,"hit_point_regeneration":250,"regeneration_type":"night","armor":-2000,"defense_type":"heavy_armor","attack":{"range":90},"mana_pool":{"mana":200}}"#
        );
    }
}
