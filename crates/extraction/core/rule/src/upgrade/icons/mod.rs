use crate::archive_path::ArchivePath;
use crate::entries::Entries;
use crate::object::group::ObjectGroup;
use crate::object::group::entries::entry::GroupEntry;
use alloc::format;
use alloc::string::ToString;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_section::assignments::assignment::value::list::ValueList;
use extraction_core_section::lists::SectionLists;
use extraction_core_section::text::{HeaderSyntax, SectionedText, SourceText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UpgradeIcons {
    pub icons: ValueList,
}

impl Layer for UpgradeIcons {
    type Layer = DomainLayer;
}

impl ValueObject for UpgradeIcons {}

impl GroupEntry for UpgradeIcons {
    fn recognizes_group(path: &ArchivePath, group: ObjectGroup) -> bool {
        let file_name = format!("{}upgradefunc.txt", group.file_prefix());
        path.is_base_file() && group.has_upgrades() && path.file_name() == file_name
    }

    fn parse_entries(source_text: &SourceText) -> Entries<Self> {
        let sectioned_text = SectionedText::from((source_text, HeaderSyntax::LineEnd));
        SectionLists::from((sectioned_text, "Art"))
            .into_iter()
            .map(|(identity, icons)| (identity.to_string(), Self { icons }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn a_file_belongs_to_the_race_of_its_prefix_alone() {
        let groups = ObjectGroup::GROUPS;
        let paths = [
            "human", "nightelf", "orc", "undead", "neutral", "item", "campaign", "common",
        ]
        .map(|prefix| format!("war3.w3mod:units/{prefix}upgradefunc.txt"))
        .map(|text| ArchivePath::from(text.as_str()));

        let group_lists = paths.each_ref().map(|path| {
            let file_groups = groups
                .into_iter()
                .filter(|group| UpgradeIcons::recognizes_group(path, *group));
            Vec::from_iter(file_groups)
        });

        let [human, night_elf, orc, undead, ..] = groups.map(|group| vec![group]);
        let expectation = [
            human,
            night_elf,
            orc,
            undead,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ];
        assert_eq!(group_lists, expectation);
    }

    #[test]
    fn a_file_of_another_directory_belongs_to_no_group() {
        let path = ArchivePath::from("x/zhcn.w3mod:units/humanupgradefunc.txt");
        let [group, ..] = ObjectGroup::GROUPS;

        let flag = UpgradeIcons::recognizes_group(&path, group);

        assert!(!flag);
    }

    #[test]
    fn a_section_states_one_text_for_every_level() {
        let source_text = SourceText::from(
            r#"[Rhme]
Art=ReplaceableTextures\CommandButtons\BTNIronForgedSwords.blp,b.blp
"#,
        );

        let upgrades = UpgradeIcons::parse_entries(&source_text);

        let icons = [
            "ReplaceableTextures/CommandButtons/BTNIronForgedSwords.blp",
            "b.blp",
        ]
        .map(String::from)
        .into_iter()
        .collect();
        assert_eq!(upgrades.maybe_entry("Rhme"), Some(&UpgradeIcons { icons }));
    }
}
