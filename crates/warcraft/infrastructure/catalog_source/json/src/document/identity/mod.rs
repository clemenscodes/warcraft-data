use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct IdentityRecords<'text> {
    #[serde(borrow)]
    identities: Vec<&'text str>,
}

impl Layer for IdentityRecords<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> FromIterator<&'text str> for IdentityRecords<'text> {
    fn from_iter<Texts: IntoIterator<Item = &'text str>>(texts: Texts) -> Self {
        let identities = texts.into_iter().collect();
        Self { identities }
    }
}

impl From<IdentityRecords<'static>> for Vec<ObjectIdentity> {
    fn from(record: IdentityRecords<'static>) -> Self {
        let identities = record.identities.into_iter();
        identities.map(ObjectIdentity::from).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_read_from_their_texts() {
        let text = r#"["hfoo","hkni"]"#;

        let record: IdentityRecords<'static> = serde_json::from_str(text).unwrap();

        let identities = Vec::from(record);
        assert_eq!(identities, ["hfoo", "hkni"].map(ObjectIdentity::from));
    }

    #[test]
    fn identities_serialize_as_their_texts() {
        let texts = ["hfoo", "hkni"];

        let record = IdentityRecords::from_iter(texts);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#"["hfoo","hkni"]"#);
    }
}
