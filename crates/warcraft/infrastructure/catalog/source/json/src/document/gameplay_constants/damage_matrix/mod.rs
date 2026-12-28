use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::gameplay_constants::damage_matrix::DamageMatrixRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DamageMatrixDocument {
    pub normal_attack: [u32; 8],
    pub pierce_attack: [u32; 8],
    pub siege_attack: [u32; 8],
    pub magic_attack: [u32; 8],
    pub chaos_attack: [u32; 8],
    pub spell_attack: [u32; 8],
    pub hero_attack: [u32; 8],
}

impl Layer for DamageMatrixDocument {
    type Layer = InfrastructureLayer;
}

impl From<DamageMatrixRecord> for DamageMatrixDocument {
    fn from(record: DamageMatrixRecord) -> Self {
        let DamageMatrixRecord {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        } = record;
        Self {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        }
    }
}

impl From<DamageMatrixDocument> for DamageMatrixRecord {
    fn from(document: DamageMatrixDocument) -> Self {
        let DamageMatrixDocument {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        } = document;
        Self {
            normal_attack,
            pierce_attack,
            siege_attack,
            magic_attack,
            chaos_attack,
            spell_attack,
            hero_attack,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"normal_attack":[11,12,13,14,15,16,17,18],"pierce_attack":[21,22,23,24,25,26,27,28],"siege_attack":[31,32,33,34,35,36,37,38],"magic_attack":[41,42,43,44,45,46,47,48],"chaos_attack":[51,52,53,54,55,56,57,58],"spell_attack":[61,62,63,64,65,66,67,68],"hero_attack":[71,72,73,74,75,76,77,78]}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> DamageMatrixRecord {
            DamageMatrixRecord {
                normal_attack: [11, 12, 13, 14, 15, 16, 17, 18],
                pierce_attack: [21, 22, 23, 24, 25, 26, 27, 28],
                siege_attack: [31, 32, 33, 34, 35, 36, 37, 38],
                magic_attack: [41, 42, 43, 44, 45, 46, 47, 48],
                chaos_attack: [51, 52, 53, 54, 55, 56, 57, 58],
                spell_attack: [61, 62, 63, 64, 65, 66, 67, 68],
                hero_attack: [71, 72, 73, 74, 75, 76, 77, 78],
            }
        }
    }

    #[test]
    fn a_damage_matrix_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: DamageMatrixDocument = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(DamageMatrixRecord::from(document), record);
    }

    #[test]
    fn a_damage_matrix_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = DamageMatrixDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
