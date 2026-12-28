use crate::identity::RecordIdentity;
use alloc::vec;
use alloc::vec::Vec;
use core::slice;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct IdentityList {
    identities: Vec<RecordIdentity>,
}

impl Layer for IdentityList {
    type Layer = DomainLayer;
}

impl ValueObject for IdentityList {}

impl IdentityList {
    pub fn is_empty(&self) -> bool {
        self.identities.is_empty()
    }

    pub fn merge_list(self, supplement: &Self) -> Self {
        let Self { identities } = self;
        let identities = supplement
            .into_iter()
            .fold(identities, |mut identities, identity| {
                if !identities.contains(identity) {
                    identities.push(identity.clone());
                }
                identities
            });
        Self { identities }
    }
}

impl FromIterator<RecordIdentity> for IdentityList {
    fn from_iter<Sequence: IntoIterator<Item = RecordIdentity>>(sequence: Sequence) -> Self {
        let identities = sequence.into_iter().collect();
        Self { identities }
    }
}

impl IntoIterator for IdentityList {
    type Item = RecordIdentity;
    type IntoIter = vec::IntoIter<RecordIdentity>;

    fn into_iter(self) -> Self::IntoIter {
        self.identities.into_iter()
    }
}

impl<'list> IntoIterator for &'list IdentityList {
    type Item = &'list RecordIdentity;
    type IntoIter = slice::Iter<'list, RecordIdentity>;

    fn into_iter(self) -> Self::IntoIter {
        self.identities.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::string::ToString;

    mod fixture {
        use super::*;

        pub(super) fn identity_list_factory(texts: &[&str]) -> IdentityList {
            texts.iter().copied().map(RecordIdentity::from).collect()
        }
    }

    mod helper {
        use super::*;

        pub(super) fn list_texts(list: IdentityList) -> Vec<String> {
            list.into_iter()
                .map(|identity| identity.to_string())
                .collect()
        }
    }

    #[test]
    fn a_list_without_an_identity_is_empty() {
        let lists = [[].as_slice(), ["ACss"].as_slice()].map(fixture::identity_list_factory);

        let flags = lists.each_ref().map(IdentityList::is_empty);

        assert_eq!(flags, [true, false]);
    }

    #[test]
    fn a_result_gains_the_identities_it_does_not_contain_in_any_case() {
        let list = fixture::identity_list_factory(&["ACdr", "ACss"]);
        let supplement = fixture::identity_list_factory(&["acss", "ACbh", "ACBH"]);

        let result = list.merge_list(&supplement);

        let texts = helper::list_texts(result);
        assert_eq!(texts, ["ACdr", "ACss", "ACbh"]);
    }
}
