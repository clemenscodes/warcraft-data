use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_quantity::RegenerationRate;
use warcraft_core_unit::ManaPool;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct ManaPoolRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub mana: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub regeneration: u32,
}

impl Layer for ManaPoolRecord {
    type Layer = InfrastructureLayer;
}

impl From<ManaPool> for ManaPoolRecord {
    fn from(mana_pool: ManaPool) -> Self {
        Self {
            mana: mana_pool.mana(),
            regeneration: mana_pool.regeneration().thousandth_count(),
        }
    }
}

impl From<ManaPoolRecord> for ManaPool {
    fn from(record: ManaPoolRecord) -> Self {
        let ManaPoolRecord { mana, regeneration } = record;
        let regeneration_rate = RegenerationRate::from(regeneration);
        Self::from((mana, regeneration_rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mana_pool_reads_from_its_text() {
        let text = r#"{"mana":200,"regeneration":500}"#;
        let definition = ManaPool::from((200, RegenerationRate::from(500)));

        let record: ManaPoolRecord = serde_json::from_str(text).unwrap();

        assert_eq!(ManaPool::from(record), definition);
    }

    #[test]
    fn a_mana_pool_serializes_as_its_text() {
        let definition = ManaPool::from((200, RegenerationRate::from(500)));

        let record = ManaPoolRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#"{"mana":200,"regeneration":500}"#);
    }
}
