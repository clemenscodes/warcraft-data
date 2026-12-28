use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::unit::mana_pool::ManaPoolRecord;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct ManaPoolDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub mana: u32,
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub regeneration: u32,
}

impl Layer for ManaPoolDocument {
    type Layer = InfrastructureLayer;
}

impl From<ManaPoolRecord> for ManaPoolDocument {
    fn from(record: ManaPoolRecord) -> Self {
        let ManaPoolRecord { mana, regeneration } = record;
        Self { mana, regeneration }
    }
}

impl From<ManaPoolDocument> for ManaPoolRecord {
    fn from(document: ManaPoolDocument) -> Self {
        let ManaPoolDocument { mana, regeneration } = document;
        Self { mana, regeneration }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"mana":200,"regeneration":500}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> ManaPoolRecord {
            ManaPoolRecord {
                mana: 200,
                regeneration: 500,
            }
        }
    }

    #[test]
    fn a_mana_pool_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: ManaPoolDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(ManaPoolRecord::from(document), record);
    }

    #[test]
    fn a_mana_pool_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = ManaPoolDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
