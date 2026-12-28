use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::gameplay_constants::bonus::agility::AgilityBonusesRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgilityBonusesDocument {
    pub defense_bonus: u32,
    pub attack_speed_bonus: u32,
}

impl Layer for AgilityBonusesDocument {
    type Layer = InfrastructureLayer;
}

impl From<AgilityBonusesRecord> for AgilityBonusesDocument {
    fn from(record: AgilityBonusesRecord) -> Self {
        let AgilityBonusesRecord {
            defense_bonus,
            attack_speed_bonus,
        } = record;
        Self {
            defense_bonus,
            attack_speed_bonus,
        }
    }
}

impl From<AgilityBonusesDocument> for AgilityBonusesRecord {
    fn from(document: AgilityBonusesDocument) -> Self {
        let AgilityBonusesDocument {
            defense_bonus,
            attack_speed_bonus,
        } = document;
        Self {
            defense_bonus,
            attack_speed_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"defense_bonus":300,"attack_speed_bonus":20}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> AgilityBonusesRecord {
            AgilityBonusesRecord {
                defense_bonus: 300,
                attack_speed_bonus: 20,
            }
        }
    }

    #[test]
    fn a_bonus_of_agility_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: AgilityBonusesDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(AgilityBonusesRecord::from(document), record);
    }

    #[test]
    fn a_bonus_of_agility_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = AgilityBonusesDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
