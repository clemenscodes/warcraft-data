use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_application::catalog::record::talent_variant::TalentVariantRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TalentVariantDocument<'text> {
    pub talent: &'text str,
    pub base_ability: &'text str,
}

impl Layer for TalentVariantDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<TalentVariantRecord<'text>> for TalentVariantDocument<'text> {
    fn from(record: TalentVariantRecord<'text>) -> Self {
        let TalentVariantRecord {
            talent,
            base_ability,
        } = record;
        Self {
            talent,
            base_ability,
        }
    }
}

impl<'text> From<TalentVariantDocument<'text>> for TalentVariantRecord<'text> {
    fn from(document: TalentVariantDocument<'text>) -> Self {
        let TalentVariantDocument {
            talent,
            base_ability,
        } = document;
        Self {
            talent,
            base_ability,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT_TEXT: &str = r#"{"talent":"AHa1","base_ability":"AHas"}"#;

    mod fixture {
        use super::*;

        pub(super) fn record_factory() -> TalentVariantRecord<'static> {
            TalentVariantRecord {
                talent: "AHa1",
                base_ability: "AHas",
            }
        }
    }

    #[test]
    fn a_talent_variant_reads_from_its_text() {
        let record = fixture::record_factory();

        let document: TalentVariantDocument<'static> = serde_json::from_str(DOCUMENT_TEXT).unwrap();

        assert_eq!(TalentVariantRecord::from(document), record);
    }

    #[test]
    fn a_talent_variant_serializes_as_its_text() {
        let record = fixture::record_factory();

        let document = TalentVariantDocument::from(record);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, DOCUMENT_TEXT);
    }
}
