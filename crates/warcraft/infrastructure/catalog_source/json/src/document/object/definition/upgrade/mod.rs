use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_upgrade::UpgradeDefinition;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct UpgradeRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub maximum_level: usize,
}

impl Layer for UpgradeRecord {
    type Layer = InfrastructureLayer;
}

impl From<UpgradeDefinition> for UpgradeRecord {
    fn from(upgrade: UpgradeDefinition) -> Self {
        let maximum_level = upgrade.maximum_level();
        Self { maximum_level }
    }
}

impl From<UpgradeRecord> for UpgradeDefinition {
    fn from(record: UpgradeRecord) -> Self {
        let UpgradeRecord { maximum_level } = record;
        Self::from(maximum_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upgrade_reads_from_its_text() {
        let text = r#"{"maximum_level":3}"#;
        let definition = UpgradeDefinition::from(3);

        let record: UpgradeRecord = serde_json::from_str(text).unwrap();

        assert_eq!(UpgradeDefinition::from(record), definition);
    }

    #[test]
    fn an_upgrade_serializes_as_its_text() {
        let definition = UpgradeDefinition::from(3);

        let record = UpgradeRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#"{"maximum_level":3}"#);
    }
}
