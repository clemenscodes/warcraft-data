mod list;

use alloc::string::String;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use list::IdentityList;

#[derive(Clone, Debug, Default)]
pub struct RecordIdentity {
    text: String,
}

impl Layer for RecordIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for RecordIdentity {}

impl Identifier for RecordIdentity {}

impl RecordIdentity {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<&str> for RecordIdentity {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl From<RecordIdentity> for String {
    fn from(identity: RecordIdentity) -> Self {
        identity.text
    }
}

impl PartialEq for RecordIdentity {
    fn eq(&self, counterpart: &Self) -> bool {
        self.text.eq_ignore_ascii_case(&counterpart.text)
    }
}

impl Eq for RecordIdentity {}

impl Hash for RecordIdentity {
    fn hash<HashState: Hasher>(&self, hash_state: &mut HashState) {
        let lowercase_text = self.text.to_ascii_lowercase();
        lowercase_text.hash(hash_state);
    }
}

impl PartialOrd for RecordIdentity {
    fn partial_cmp(&self, counterpart: &Self) -> Option<Ordering> {
        Some(self.cmp(counterpart))
    }
}

impl Ord for RecordIdentity {
    fn cmp(&self, counterpart: &Self) -> Ordering {
        let lowercase_bytes = self.text.bytes().map(|byte| byte.to_ascii_lowercase());
        let counterpart_bytes = counterpart
            .text
            .bytes()
            .map(|byte| byte.to_ascii_lowercase());
        lowercase_bytes.cmp(counterpart_bytes)
    }
}

impl fmt::Display for RecordIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use alloc::collections::BTreeSet;
    use alloc::string::ToString;
    use alloc::vec::Vec;
    use std::collections::HashSet;

    #[test]
    fn an_identity_yields_its_text_in_its_own_case() {
        let text = "AHbz";

        let identity = RecordIdentity::from(text);

        assert_eq!(identity.text(), "AHbz");
        assert_eq!(identity.to_string(), "AHbz");
        assert_eq!(String::from(identity), "AHbz");
    }

    #[test]
    fn two_identities_that_differ_in_their_case_alone_are_the_same() {
        let identities = ["ACss", "acss"].map(RecordIdentity::from);

        let hash_set = HashSet::from(identities.clone());

        let [identity, counterpart] = identities;
        assert_eq!(identity, counterpart);
        assert_eq!(identity.partial_cmp(&counterpart), Some(Ordering::Equal));
        assert_eq!(hash_set.len(), 1);
    }

    #[test]
    fn the_order_of_identities_ignores_their_case() {
        let identities = ["hpea", "Hamg", "Ewar"].map(RecordIdentity::from);

        let sequence = BTreeSet::from(identities);

        let texts: Vec<&str> = sequence.iter().map(RecordIdentity::text).collect();
        assert_eq!(texts, ["Ewar", "Hamg", "hpea"]);
    }
}
