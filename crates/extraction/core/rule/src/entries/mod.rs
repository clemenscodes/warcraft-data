mod entry;

use alloc::collections::{BTreeMap, btree_map};
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entries<EntryType> {
    entries: BTreeMap<String, EntryType>,
}

impl<EntryType> Layer for Entries<EntryType> {
    type Layer = DomainLayer;
}

impl<EntryType: Clone + Eq> ValueObject for Entries<EntryType> {}

impl<EntryType> Entries<EntryType> {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn maybe_entry(&self, identity_text: &str) -> Option<&EntryType> {
        self.entries.get(identity_text)
    }

    pub fn maybe_similar_entry(&self, identity_text: &str) -> Option<&EntryType> {
        self.maybe_entry(identity_text).or_else(|| {
            self.entries
                .iter()
                .find(|(text, _)| text.eq_ignore_ascii_case(identity_text))
                .map(|(_, entry)| entry)
        })
    }
}

impl<EntryType: Entry> Entries<EntryType> {
    pub fn merge_entry(self, identity_text: String, supplement: EntryType) -> Self {
        let Self { mut entries } = self;
        let entry = match entries.remove(&identity_text) {
            Some(entry) => entry.merge_entry(supplement),
            None => supplement,
        };
        entries.insert(identity_text, entry);
        Self { entries }
    }

    pub fn merge_entries(self, supplements: Self) -> Self {
        supplements
            .into_iter()
            .fold(self, |entries, (identity_text, supplement)| {
                entries.merge_entry(identity_text, supplement)
            })
    }
}

impl<EntryType> Default for Entries<EntryType> {
    fn default() -> Self {
        let entries = BTreeMap::new();
        Self { entries }
    }
}

impl<EntryType> FromIterator<(String, EntryType)> for Entries<EntryType> {
    fn from_iter<Sequence: IntoIterator<Item = (String, EntryType)>>(sequence: Sequence) -> Self {
        let entries = sequence.into_iter().collect();
        Self { entries }
    }
}

impl<EntryType> IntoIterator for Entries<EntryType> {
    type Item = (String, EntryType);
    type IntoIter = btree_map::IntoIter<String, EntryType>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'entries, EntryType> IntoIterator for &'entries Entries<EntryType> {
    type Item = (&'entries String, &'entries EntryType);
    type IntoIter = btree_map::Iter<'entries, String, EntryType>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use extraction_core_record::section_hotkeys::SectionHotkeys;

    mod fixture {
        use super::*;

        pub(super) fn hotkey_factory(text: &str) -> SectionHotkeys {
            let hotkey = Some(String::from(text));
            SectionHotkeys {
                hotkey,
                ..SectionHotkeys::default()
            }
        }

        pub(super) fn entries_factory(texts: &[(&str, &str)]) -> Entries<SectionHotkeys> {
            texts
                .iter()
                .map(|(identity_text, text)| (String::from(*identity_text), hotkey_factory(text)))
                .collect()
        }
    }

    #[test]
    fn the_last_entry_of_an_identity_wins() {
        let entries = fixture::entries_factory(&[("hfoo", "F"), ("hfoo", "G")]);

        let entry = entries.maybe_entry("hfoo");

        let expectation = fixture::hotkey_factory("G");
        assert_eq!(entry, Some(&expectation));
        assert_eq!(entries.entry_count(), 1);
    }

    #[test]
    fn an_entry_belongs_to_the_exact_case_of_its_identity() {
        let entries = fixture::entries_factory(&[("AChV", "V"), ("AChv", "W")]);

        let entry = entries.maybe_entry("AChv");

        let expectation = fixture::hotkey_factory("W");
        assert_eq!(entry, Some(&expectation));
        assert_eq!(entries.maybe_entry("achv"), None);
    }

    #[test]
    fn a_similar_entry_has_the_exact_identity_or_else_one_in_any_case() {
        let entries = fixture::entries_factory(&[("AChV", "V"), ("AChv", "W")]);

        let entry_sequence = ["AChv", "achv", "hfoo"].map(|text| entries.maybe_similar_entry(text));

        let entry = fixture::hotkey_factory("W");
        let counterpart_entry = fixture::hotkey_factory("V");
        assert_eq!(
            entry_sequence,
            [Some(&entry), Some(&counterpart_entry), None]
        );
    }

    #[test]
    fn the_result_contains_the_entries_of_both() {
        let entries = fixture::entries_factory(&[("hfoo", "F"), ("hpea", "P")]);
        let supplements = fixture::entries_factory(&[("hfoo", "G"), ("hkni", "K")]);

        let result = entries.merge_entries(supplements);

        let expectation = fixture::entries_factory(&[("hfoo", "G"), ("hkni", "K"), ("hpea", "P")]);
        assert_eq!(result, expectation);
    }

    #[test]
    fn entries_iterate_in_the_order_of_their_identities() {
        let entries = fixture::entries_factory(&[("hpea", "P"), ("hfoo", "F")]);

        let identity_texts: Vec<&String> = (&entries).into_iter().map(|(text, _)| text).collect();

        assert_eq!(identity_texts, ["hfoo", "hpea"]);
    }

    #[test]
    fn the_default_has_no_entry() {
        let entries: Entries<SectionHotkeys> = Entries::default();

        let entry_count = entries.entry_count();

        assert_eq!(entry_count, 0);
    }
}
