use crate::document::default_value::DefaultValue;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::object::definition::upgrade::UpgradeRecord;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct UpgradeDocument {
    #[serde(skip_serializing_if = "DefaultValue::is_default_value")]
    pub maximum_level: usize,
}

impl Layer for UpgradeDocument {
    type Layer = InfrastructureLayer;
}

impl From<UpgradeRecord> for UpgradeDocument {
    fn from(record: UpgradeRecord) -> Self {
        let UpgradeRecord { maximum_level } = record;
        Self { maximum_level }
    }
}

impl From<UpgradeDocument> for UpgradeRecord {
    fn from(document: UpgradeDocument) -> Self {
        let UpgradeDocument { maximum_level } = document;
        Self { maximum_level }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"maximum_level":3}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> UpgradeRecord {
            UpgradeRecord { maximum_level: 3 }
        }
    }

    #[test]
    fn an_upgrade_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: UpgradeDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(UpgradeRecord::from(document), record);
    }

    #[test]
    fn an_upgrade_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = UpgradeDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
