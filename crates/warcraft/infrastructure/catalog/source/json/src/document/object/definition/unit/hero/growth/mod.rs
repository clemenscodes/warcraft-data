use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::unit::hero::growth::AttributeGrowthRecord;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct AttributeGrowthDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub strength: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub agility: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub intelligence: u32,
}

impl Layer for AttributeGrowthDocument {
    type Layer = InfrastructureLayer;
}

impl From<AttributeGrowthRecord> for AttributeGrowthDocument {
    fn from(record: AttributeGrowthRecord) -> Self {
        let AttributeGrowthRecord {
            strength,
            agility,
            intelligence,
        } = record;
        Self {
            strength,
            agility,
            intelligence,
        }
    }
}

impl From<AttributeGrowthDocument> for AttributeGrowthRecord {
    fn from(document: AttributeGrowthDocument) -> Self {
        let AttributeGrowthDocument {
            strength,
            agility,
            intelligence,
        } = document;
        Self {
            strength,
            agility,
            intelligence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"strength":2700,"agility":1500,"intelligence":1800}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> AttributeGrowthRecord {
            AttributeGrowthRecord {
                strength: 2700,
                agility: 1500,
                intelligence: 1800,
            }
        }
    }

    #[test]
    fn an_attribute_growth_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: AttributeGrowthDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(AttributeGrowthRecord::from(document), record);
    }

    #[test]
    fn an_attribute_growth_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = AttributeGrowthDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
