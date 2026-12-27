pub mod attack_type;
pub mod weapon_type;

use crate::document::default_value::DefaultValue;
use attack_type::AttackTypeRecord;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_combat::{AttackType, WeaponType};
use warcraft_core_quantity::Cooldown;
use warcraft_core_unit::{UnitAttack, UnitAttackBlueprint};
use weapon_type::WeaponTypeRecord;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct AttackRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub minimum_damage: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub maximum_damage: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub range: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub cooldown: u32,
    #[serde(
        with = "AttackTypeRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub attack_type: AttackType,
    #[serde(
        with = "WeaponTypeRecord",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub weapon_type: WeaponType,
}

impl Layer for AttackRecord {
    type Layer = InfrastructureLayer;
}

impl From<UnitAttack> for AttackRecord {
    fn from(attack: UnitAttack) -> Self {
        Self {
            minimum_damage: attack.minimum_damage(),
            maximum_damage: attack.maximum_damage(),
            range: attack.range(),
            cooldown: attack.cooldown().millisecond_count(),
            attack_type: attack.attack_type(),
            weapon_type: attack.weapon_type(),
        }
    }
}

impl From<AttackRecord> for UnitAttack {
    fn from(record: AttackRecord) -> Self {
        let AttackRecord {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        } = record;
        Self::from(UnitAttackBlueprint {
            minimum_damage,
            maximum_damage,
            range,
            cooldown: Cooldown::from(cooldown),
            attack_type,
            weapon_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attack_reads_from_its_text() {
        let text = r#"{"minimum_damage":45,"maximum_damage":62,"range":1150,"cooldown":3500,"attack_type":"siege_attack","weapon_type":"artillery"}"#;
        let definition = UnitAttack::from(UnitAttackBlueprint {
            minimum_damage: 45,
            maximum_damage: 62,
            range: 1150,
            cooldown: Cooldown::from(3500),
            attack_type: AttackType::SiegeAttack,
            weapon_type: WeaponType::Artillery,
        });

        let record: AttackRecord = serde_json::from_str(text).unwrap();

        assert_eq!(UnitAttack::from(record), definition);
    }

    #[test]
    fn an_attack_serializes_as_its_text() {
        let definition = UnitAttack::from(UnitAttackBlueprint {
            minimum_damage: 45,
            maximum_damage: 62,
            range: 1150,
            cooldown: Cooldown::from(3500),
            attack_type: AttackType::SiegeAttack,
            weapon_type: WeaponType::Artillery,
        });

        let record = AttackRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            r#"{"minimum_damage":45,"maximum_damage":62,"range":1150,"cooldown":3500,"attack_type":"siege_attack","weapon_type":"artillery"}"#
        );
    }
}
