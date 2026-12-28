use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnitSwapDocument<'text> {
    pub former_unit: &'text str,
    pub replacement_unit: &'text str,
}

impl Layer for UnitSwapDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<UnitSwapRecord<'text>> for UnitSwapDocument<'text> {
    fn from(record: UnitSwapRecord<'text>) -> Self {
        let UnitSwapRecord {
            former_unit,
            replacement_unit,
        } = record;
        Self {
            former_unit,
            replacement_unit,
        }
    }
}

impl<'text> From<UnitSwapDocument<'text>> for UnitSwapRecord<'text> {
    fn from(document: UnitSwapDocument<'text>) -> Self {
        let UnitSwapDocument {
            former_unit,
            replacement_unit,
        } = document;
        Self {
            former_unit,
            replacement_unit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"former_unit":"hmtt","replacement_unit":"hrtt"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> UnitSwapRecord<'static> {
            UnitSwapRecord {
                former_unit: "hmtt",
                replacement_unit: "hrtt",
            }
        }
    }

    #[test]
    fn a_unit_swap_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: UnitSwapDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(UnitSwapRecord::from(document), record);
    }

    #[test]
    fn a_unit_swap_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = UnitSwapDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
