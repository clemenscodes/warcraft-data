use crate::document::default_value::DefaultValue;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_unit::AttributeBase;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct AttributeBaseRecord {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub strength: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub agility: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub intelligence: u32,
}

impl Layer for AttributeBaseRecord {
    type Layer = InfrastructureLayer;
}

impl From<AttributeBase> for AttributeBaseRecord {
    fn from(base: AttributeBase) -> Self {
        Self {
            strength: base.strength(),
            agility: base.agility(),
            intelligence: base.intelligence(),
        }
    }
}

impl From<AttributeBaseRecord> for AttributeBase {
    fn from(record: AttributeBaseRecord) -> Self {
        let AttributeBaseRecord {
            strength,
            agility,
            intelligence,
        } = record;
        Self::from((strength, agility, intelligence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attribute_base_reads_from_its_text() {
        let text = r#"{"strength":22,"agility":13,"intelligence":17}"#;
        let definition = AttributeBase::from((22, 13, 17));

        let record: AttributeBaseRecord = serde_json::from_str(text).unwrap();

        assert_eq!(AttributeBase::from(record), definition);
    }

    #[test]
    fn an_attribute_base_serializes_as_its_text() {
        let definition = AttributeBase::from((22, 13, 17));

        let record = AttributeBaseRecord::from(definition);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#"{"strength":22,"agility":13,"intelligence":17}"#);
    }
}
