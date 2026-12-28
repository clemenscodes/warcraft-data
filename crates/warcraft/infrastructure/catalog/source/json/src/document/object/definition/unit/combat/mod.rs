pub mod attack;
pub mod defense_type;
pub mod regeneration_type;

use crate::document::default_value::DefaultValue;
use crate::document::object::definition::unit::mana_pool::ManaPoolDocument;
use attack::AttackDocument;
use defense_type::DefenseTypeDocument;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use regeneration_type::RegenerationTypeDocument;
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::unit::combat::CombatRecord;
use warcraft_application::catalog::record::object::definition::unit::combat::attack::AttackRecord;
use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;
use warcraft_application::combat::DefenseType;
use warcraft_application::unit::RegenerationType;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct CombatDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub hit_points: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub hit_point_regeneration: u32,
    #[serde(
        with = "RegenerationTypeDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub regeneration_type: RegenerationType,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub armor: i32,
    #[serde(
        with = "DefenseTypeDocument",
        skip_serializing_if = "DefaultValue::is_default_value"
    )]
    pub defense_type: DefenseType,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub attack: Option<AttackDocument>,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub mana_pool: Option<ManaPoolDocument>,
}

impl Layer for CombatDocument {
    type Layer = InfrastructureLayer;
}

impl From<CombatRecord> for CombatDocument {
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
        Self {
            hit_points,
            hit_point_regeneration,
            regeneration_type,
            armor,
            defense_type,
            attack: attack.map(AttackDocument::from),
            mana_pool: mana_pool.map(ManaPoolDocument::from),
        }
    }
}

impl From<CombatDocument> for CombatRecord {
    fn from(document: CombatDocument) -> Self {
        let CombatDocument {
            hit_points,
            hit_point_regeneration,
            regeneration_type,
            armor,
            defense_type,
            attack,
            mana_pool,
        } = document;
        Self {
            hit_points,
            hit_point_regeneration,
            regeneration_type,
            armor,
            defense_type,
            attack: attack.map(AttackRecord::from),
            mana_pool: mana_pool.map(ManaPoolRecord::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"hit_points":300,"hit_point_regeneration":250,"regeneration_type":"night","armor":-2000,"defense_type":"heavy_armor","attack":{"range":90},"mana_pool":{"mana":200}}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> CombatRecord {
            CombatRecord {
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
            }
        }
    }

    #[test]
    fn a_combat_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: CombatDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(CombatRecord::from(document), record);
    }

    #[test]
    fn a_combat_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = CombatDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
