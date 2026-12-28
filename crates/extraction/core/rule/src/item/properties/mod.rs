use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::list_text::ListText;
use crate::row_cells::RowCells;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::{IdentityList, RecordIdentity};
use extraction_core_record::objects::object::definition::item::class::ItemClass;
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemProperties {
    pub class: ItemClass,
    pub level: u32,
    pub abilities: IdentityList,
    pub cooldown_group: Option<RecordIdentity>,
}

impl Layer for ItemProperties {
    type Layer = DomainLayer;
}

impl ValueObject for ItemProperties {}

impl From<(ItemClass, &RowView<'_>)> for ItemProperties {
    fn from((class, row_view): (ItemClass, &RowView<'_>)) -> Self {
        let list_text = ListText::from(row_view.trim_cell("abilList"));
        Self {
            class,
            level: row_view.parse_count("Level"),
            abilities: IdentityList::from(list_text),
            cooldown_group: row_view.maybe_cell("cooldownID").map(RecordIdentity::from),
        }
    }
}

impl Entry for ItemProperties {
    fn merge_entry(self, _: Self) -> Self {
        self
    }
}

impl Rule for Entries<ItemProperties> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name() == "itemdata.slk"
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        table
            .view_rows()
            .flat_map(|row_view| {
                let identity_text = String::from(row_view.trim_cell("itemID"));
                let class_outcome = ItemClass::try_from(row_view.trim_cell("class"));
                class_outcome.map(|class| {
                    let properties = ItemProperties::from((class, &row_view));
                    (identity_text, properties)
                })
            })
            .filter(|(identity_text, _)| !identity_text.is_empty())
            .collect()
    }

    fn merge_file(self, supplement: Self) -> Self {
        self.merge_entries(supplement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_cells::tests::fixture::table_text_factory;
    use crate::source_file::tests::fixture::source_file_factory;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/itemdata.slk";

        pub(super) fn items_factory(rows: &[&[&str]]) -> Entries<ItemProperties> {
            let columns = ["itemID", "class", "Level", "abilList", "cooldownID"];
            let text = table_text_factory(&columns, rows);
            let source_file = source_file_factory(PATH, &text);
            Entries::parse_file(&source_file)
        }

        pub(super) fn abilities_factory() -> IdentityList {
            ["AIst", "AIva"]
                .map(RecordIdentity::from)
                .into_iter()
                .collect()
        }
    }

    #[test]
    fn the_base_file_alone_states_the_properties_of_items() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:units/abilitydata.slk",
            "war3.w3mod:units/unitbalance.slk",
            "other.w3mod:units/itemdata.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<ItemProperties>::recognizes_path);

        assert_eq!(flags, [true, false, false, false]);
    }

    #[test]
    fn a_row_states_the_class_the_level_and_the_abilities_of_an_item() {
        let row = ["stel", "Permanent", "3", "AIst,AIva", ""];

        let items = fixture::items_factory(&[&row]);

        let expectation = ItemProperties {
            class: ItemClass::PermanentItem,
            level: 3,
            abilities: fixture::abilities_factory(),
            cooldown_group: Some(RecordIdentity::default()),
        };
        assert_eq!(items.maybe_entry("stel"), Some(&expectation));
    }

    #[test]
    fn the_abilities_of_an_item_contain_no_placeholder() {
        let row = ["xxxx", "Permanent", "1", "-,AIst,_, ,AIva"];

        let items = fixture::items_factory(&[&row]);

        let expectation = ItemProperties {
            class: ItemClass::PermanentItem,
            level: 1,
            abilities: fixture::abilities_factory(),
            cooldown_group: None,
        };
        assert_eq!(items.maybe_entry("xxxx"), Some(&expectation));
    }

    #[test]
    fn a_row_without_a_class_or_an_identity_states_nothing() {
        let rows: [&[&str]; 2] = [&["xxxx", "NotARealClass", "1"], &["", "Permanent", "1"]];

        let items = fixture::items_factory(&rows);

        assert_eq!(items, Entries::default());
    }

    #[test]
    fn the_properties_of_the_first_file_win() {
        let items = fixture::items_factory(&[&["stel", "Permanent", "3"]]);
        let supplement = fixture::items_factory(&[&["stel", "Charged", "4"]]);

        let result = items.clone().merge_file(supplement);

        assert_eq!(result, items);
    }
}
