pub mod entry;

use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::Entries;
use crate::object::group::ObjectGroup;
use crate::source_file::SourceFile;
use alloc::collections::BTreeMap;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use entry::GroupEntry;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupEntries<EntryType> {
    groups: BTreeMap<ObjectGroup, Entries<EntryType>>,
}

impl<EntryType> Layer for GroupEntries<EntryType> {
    type Layer = DomainLayer;
}

impl<EntryType: Clone + Eq> ValueObject for GroupEntries<EntryType> {}

impl<EntryType> GroupEntries<EntryType> {
    pub fn maybe_entries(&self, group: ObjectGroup) -> Option<&Entries<EntryType>> {
        self.groups.get(&group)
    }
}

impl<EntryType> Default for GroupEntries<EntryType> {
    fn default() -> Self {
        let groups = BTreeMap::new();
        Self { groups }
    }
}

impl<EntryType: GroupEntry> Rule for GroupEntries<EntryType> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        ObjectGroup::GROUPS
            .into_iter()
            .any(|group| EntryType::recognizes_group(path, group))
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let groups = ObjectGroup::GROUPS
            .into_iter()
            .filter(|group| EntryType::recognizes_group(source_file.path(), *group))
            .map(|group| (group, EntryType::parse_entries(source_file.text())))
            .collect();
        Self { groups }
    }

    fn merge_file(self, supplement: Self) -> Self {
        let Self { mut groups } = self;
        groups.extend(supplement.groups);
        Self { groups }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;
    use crate::unit::text::UnitText;
    use extraction_core_record::race::Race;

    #[test]
    fn the_entries_of_a_file_belong_to_its_group() {
        let human_path = "x/enus.w3mod:units/humanunitstrings.txt";
        let item_path = "x/enus.w3mod:units/itemstrings.txt";
        let human_file = source_file_factory(human_path, "[hpea]\nName=Peasant\n");
        let supplement_file = source_file_factory(human_path, "[htow]\nName=Town Hall\n");
        let item_file = source_file_factory(item_path, "[stel]\nName=Staff\n");

        let entries: GroupEntries<UnitText> = GroupEntries::default()
            .append_file(&human_file)
            .append_file(&supplement_file)
            .append_file(&item_file);

        let race = Race::Human;
        let human_entries = entries.maybe_entries(ObjectGroup::Race { race });
        let item_entries = entries.maybe_entries(ObjectGroup::Item);
        let expectation = UnitText::parse_entries(supplement_file.text());
        let item_expectation = UnitText::parse_entries(item_file.text());
        assert_eq!(human_entries, Some(&expectation));
        assert_eq!(item_entries, Some(&item_expectation));
        assert_eq!(entries.maybe_entries(ObjectGroup::Campaign), None);
    }

    #[test]
    fn a_file_of_no_group_changes_nothing() {
        let source_file = source_file_factory("x/zhcn.w3mod:units/itemstrings.txt", "[a]\nName=b");
        let entries: GroupEntries<UnitText> = GroupEntries::default();

        let result = entries.clone().append_file(&source_file);

        assert_eq!(result, entries);
    }
}
