pub mod object;

use crate::identity::RecordIdentity;
use alloc::collections::{BTreeMap, btree_map};
use core::ops::Add;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use object::ObjectRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ObjectRecords {
    objects: BTreeMap<RecordIdentity, ObjectRecord>,
}

impl Layer for ObjectRecords {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectRecords {}

impl ObjectRecords {
    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    pub fn maybe_object(&self, identity: &RecordIdentity) -> Option<&ObjectRecord> {
        self.objects.get(identity)
    }
}

impl Add for ObjectRecords {
    type Output = Self;

    fn add(self, supplement: Self) -> Self::Output {
        let Self { mut objects } = self;
        objects.extend(supplement.objects);
        Self { objects }
    }
}

impl FromIterator<(RecordIdentity, ObjectRecord)> for ObjectRecords {
    fn from_iter<Sequence: IntoIterator<Item = (RecordIdentity, ObjectRecord)>>(
        sequence: Sequence,
    ) -> Self {
        let objects = sequence.into_iter().collect();
        Self { objects }
    }
}

impl IntoIterator for ObjectRecords {
    type Item = (RecordIdentity, ObjectRecord);
    type IntoIter = btree_map::IntoIter<RecordIdentity, ObjectRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.objects.into_iter()
    }
}

impl<'objects> IntoIterator for &'objects ObjectRecords {
    type Item = (&'objects RecordIdentity, &'objects ObjectRecord);
    type IntoIter = btree_map::Iter<'objects, RecordIdentity, ObjectRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.objects.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use object::definition::DefinitionRecord;
    use object::definition::item::ItemRecord;

    mod fixture {
        use super::*;

        pub(super) fn object_factory(name: &str) -> ObjectRecord {
            let item = ItemRecord::default();
            ObjectRecord {
                names: vec![String::from(name)],
                icons: Vec::new(),
                race: None,
                definition: DefinitionRecord::from(item),
                tips: Vec::new(),
                ubertips: Vec::new(),
                off_tip: None,
                off_ubertip: None,
                default_button_position: None,
                default_research_button_position: None,
            }
        }

        pub(super) fn object_records_factory(identity_text: &str, name: &str) -> ObjectRecords {
            let identity = RecordIdentity::from(identity_text);
            let object = object_factory(name);
            ObjectRecords::from_iter([(identity, object)])
        }
    }

    #[test]
    fn an_object_is_known_by_its_identity_in_any_case() {
        let objects = fixture::object_records_factory("ACss", "Shadow Strike");
        let identity = RecordIdentity::from("acss");

        let object = objects.maybe_object(&identity);

        let expectation = fixture::object_factory("Shadow Strike");
        assert_eq!(object, Some(&expectation));
        assert_eq!(objects.object_count(), 1);
    }

    #[test]
    fn a_supplement_replaces_an_object_and_leaves_its_identity() {
        let objects = fixture::object_records_factory("ACss", "Shadow Strike");
        let supplement = fixture::object_records_factory("acss", "Evasion");

        let sum = objects + supplement;

        let texts: Vec<&str> = (&sum)
            .into_iter()
            .map(|(identity, _)| identity.text())
            .collect();
        let object_sequence: Vec<ObjectRecord> = sum
            .clone()
            .into_iter()
            .map(|(_, object)| object)
            .collect();
        let expectation = fixture::object_factory("Evasion");
        assert_eq!(texts, ["ACss"]);
        assert_eq!(object_sequence, [expectation]);
    }
}
