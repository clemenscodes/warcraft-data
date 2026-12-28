use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct IdentityDocuments<'text> {
    #[serde(borrow)]
    identities: Vec<&'text str>,
}

impl Layer for IdentityDocuments<'_> {
    type Layer = InfrastructureLayer;
}

impl<'text> From<Vec<&'text str>> for IdentityDocuments<'text> {
    fn from(identities: Vec<&'text str>) -> Self {
        Self { identities }
    }
}

impl<'text> From<IdentityDocuments<'text>> for Vec<&'text str> {
    fn from(document: IdentityDocuments<'text>) -> Self {
        document.identities
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_read_from_their_texts() {
        let text = r#"["hfoo","hkni"]"#;

        let document: IdentityDocuments<'static> = serde_json::from_str(text).unwrap();

        let identities = Vec::from(document);
        assert_eq!(identities, ["hfoo", "hkni"]);
    }

    #[test]
    fn identities_serialize_as_their_texts() {
        let texts = vec!["hfoo", "hkni"];

        let document = IdentityDocuments::from(texts);

        let text = serde_json::to_string(&document).unwrap();
        assert_eq!(text, r#"["hfoo","hkni"]"#);
    }
}
