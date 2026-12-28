use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::gameplay_constants::bonus::strength::StrengthBonusesRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StrengthBonusesDocument {
    pub attack_bonus: u32,
    pub hit_point_bonus: u32,
    pub regeneration_bonus: u32,
}

impl Layer for StrengthBonusesDocument {
    type Layer = InfrastructureLayer;
}

impl From<StrengthBonusesRecord> for StrengthBonusesDocument {
    fn from(record: StrengthBonusesRecord) -> Self {
        let StrengthBonusesRecord {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        } = record;
        Self {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        }
    }
}

impl From<StrengthBonusesDocument> for StrengthBonusesRecord {
    fn from(document: StrengthBonusesDocument) -> Self {
        let StrengthBonusesDocument {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        } = document;
        Self {
            attack_bonus,
            hit_point_bonus,
            regeneration_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"attack_bonus":1000,"hit_point_bonus":25,"regeneration_bonus":50}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> StrengthBonusesRecord {
            StrengthBonusesRecord {
                attack_bonus: 1000,
                hit_point_bonus: 25,
                regeneration_bonus: 50,
            }
        }
    }

    #[test]
    fn a_bonus_of_strength_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: StrengthBonusesDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(StrengthBonusesRecord::from(document), record);
    }

    #[test]
    fn a_bonus_of_strength_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = StrengthBonusesDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
