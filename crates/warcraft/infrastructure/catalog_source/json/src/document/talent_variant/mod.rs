use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_ability::TalentVariant;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TalentVariantRecord<'text> {
    pub talent: &'text str,
    pub base_ability: &'text str,
}

impl Layer for TalentVariantRecord<'_> {
    type Layer = InfrastructureLayer;
}

impl From<TalentVariantRecord<'static>> for TalentVariant {
    fn from(record: TalentVariantRecord<'static>) -> Self {
        let TalentVariantRecord {
            talent,
            base_ability,
        } = record;
        let talent_identity = ObjectIdentity::from(talent);
        let ability_identity = ObjectIdentity::from(base_ability);
        Self::from((talent_identity, ability_identity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_talent_variant_reads_from_its_text() {
        let text = r#"{"talent":"AHa1","base_ability":"AHas"}"#;

        let record: TalentVariantRecord<'static> = serde_json::from_str(text).unwrap();

        let talent_variant = TalentVariant::from(record.clone());
        assert_eq!(talent_variant.talent().text(), "AHa1");
        assert_eq!(talent_variant.base_ability().text(), "AHas");
        assert_eq!(serde_json::to_string(&record).unwrap(), text);
    }
}
