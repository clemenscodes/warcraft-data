use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::unit::hero::base::AttributeBaseRecord;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct AttributeBaseDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub strength: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub agility: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub intelligence: u32,
}

impl Layer for AttributeBaseDocument {
    type Layer = InfrastructureLayer;
}

impl From<AttributeBaseRecord> for AttributeBaseDocument {
    fn from(record: AttributeBaseRecord) -> Self {
        let AttributeBaseRecord {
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

impl From<AttributeBaseDocument> for AttributeBaseRecord {
    fn from(document: AttributeBaseDocument) -> Self {
        let AttributeBaseDocument {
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

    const DOCUMENT_TEXT: &str = r#"{"strength":22,"agility":13,"intelligence":17}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> AttributeBaseRecord {
            AttributeBaseRecord {
                strength: 22,
                agility: 13,
                intelligence: 17,
            }
        }
    }

    #[test]
    fn an_attribute_base_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: AttributeBaseDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(AttributeBaseRecord::from(document), record);
    }

    #[test]
    fn an_attribute_base_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = AttributeBaseDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
