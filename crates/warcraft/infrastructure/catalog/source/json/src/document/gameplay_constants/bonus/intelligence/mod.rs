use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::gameplay_constants::bonus::intelligence::IntelligenceBonusesRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntelligenceBonusesDocument {
    pub mana_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for IntelligenceBonusesDocument {
    type Layer = InfrastructureLayer;
}

impl From<IntelligenceBonusesRecord> for IntelligenceBonusesDocument {
    fn from(record: IntelligenceBonusesRecord) -> Self {
        let IntelligenceBonusesRecord {
            mana_bonus,
            regeneration_bonus,
        } = record;
        Self {
            mana_bonus,
            regeneration_bonus,
        }
    }
}

impl From<IntelligenceBonusesDocument> for IntelligenceBonusesRecord {
    fn from(document: IntelligenceBonusesDocument) -> Self {
        let IntelligenceBonusesDocument {
            mana_bonus,
            regeneration_bonus,
        } = document;
        Self {
            mana_bonus,
            regeneration_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"mana_bonus":15,"regeneration_bonus":50}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> IntelligenceBonusesRecord {
            IntelligenceBonusesRecord {
                mana_bonus: 15,
                regeneration_bonus: 50,
            }
        }
    }

    #[test]
    fn a_bonus_of_intelligence_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: IntelligenceBonusesDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(IntelligenceBonusesRecord::from(document), record);
    }

    #[test]
    fn a_bonus_of_intelligence_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = IntelligenceBonusesDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
