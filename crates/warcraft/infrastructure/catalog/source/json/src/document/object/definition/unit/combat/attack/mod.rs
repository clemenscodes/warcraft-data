pub mod attack_type;
pub mod weapon_type;

use crate::document::default_value::DefaultValue;
use attack_type::AttackTypeDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::unit::combat::attack::AttackRecord;
use warcraft_application::combat::{AttackType, WeaponType};
use weapon_type::WeaponTypeDocument;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct AttackDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub minimum_damage: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub maximum_damage: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub range: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub cooldown: u32,
    #[serde(
        with = "AttackTypeDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub attack_type: AttackType,
    #[serde(
        with = "WeaponTypeDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub weapon_type: WeaponType,
}

impl Layer for AttackDocument {
    type Layer = InfrastructureLayer;
}

impl From<AttackRecord> for AttackDocument {
    fn from(record: AttackRecord) -> Self {
        let AttackRecord {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        } = record;
        Self {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        }
    }
}

impl From<AttackDocument> for AttackRecord {
    fn from(document: AttackDocument) -> Self {
        let AttackDocument {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        } = document;
        Self {
            minimum_damage,
            maximum_damage,
            range,
            cooldown,
            attack_type,
            weapon_type,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"minimum_damage":45,"maximum_damage":62,"range":1150,"cooldown":3500,"attack_type":"siege_attack","weapon_type":"artillery"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> AttackRecord {
            AttackRecord {
                minimum_damage: 45,
                maximum_damage: 62,
                range: 1150,
                cooldown: 3500,
                attack_type: AttackType::SiegeAttack,
                weapon_type: WeaponType::Artillery,
            }
        }
    }

    #[test]
    fn an_attack_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: AttackDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(AttackRecord::from(document), record);
    }

    #[test]
    fn an_attack_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = AttackDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
