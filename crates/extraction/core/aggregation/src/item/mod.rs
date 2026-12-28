use crate::icon_path::IconPath;
use crate::object::ObjectDraft;
use crate::source::ObjectSource;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::objects::object::definition::DefinitionRecord;
use extraction_core_record::objects::object::definition::item::ItemRecord;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::item::properties::ItemProperties;
use extraction_core_rule::object::group::ObjectGroup;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct ItemObjects {
    records: ObjectRecords,
}

impl Layer for ItemObjects {
    type Layer = DomainLayer;
}

impl ValueObject for ItemObjects {}

impl ItemObjects {
    pub(crate) fn records(self) -> ObjectRecords {
        self.records
    }

    fn maybe_draft<'source>(
        source: ObjectSource<'source>,
        properties: &ItemProperties,
    ) -> Option<ObjectDraft<'source>> {
        let ObjectSource {
            game_data,
            identity_text,
        } = source;
        let item_text = game_data
            .unit_texts
            .maybe_entries(ObjectGroup::Item)
            .and_then(|texts| texts.maybe_entry(identity_text));
        let icon_text = game_data.item_icons.icons().maybe_path(identity_text);
        let icon_path = IconPath::from(icon_text.unwrap_or_default());
        let item = ItemRecord {
            class: properties.class,
            abilities: properties.abilities.clone(),
            cooldown_group: properties.cooldown_group.clone(),
        };
        item_text.map(|item_text| ObjectDraft {
            source,
            names: Vec::from([item_text.name.clone()]),
            icons: Vec::from([String::from(icon_path)]),
            race: None,
            definition: DefinitionRecord::from(item),
        })
    }
}

impl From<&GameData> for ItemObjects {
    fn from(game_data: &GameData) -> Self {
        let records = (&game_data.item_properties)
            .into_iter()
            .filter_map(|(identity_text, properties)| {
                let source = ObjectSource {
                    game_data,
                    identity_text,
                };
                Self::maybe_draft(source, properties)
            })
            .collect();
        Self { records }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::{game_data_factory, identity_list_factory};
    use extraction_core_record::identity::RecordIdentity;
    use extraction_core_record::objects::object::definition::item::class::ItemClass;

    #[test]
    fn an_item_without_a_name_is_no_object() {
        let table_text = "itemID|class|abilList|cooldownID\n\
                          phea|Permanent|AIh1|AIhe\n\
                          pman|Permanent|AIm1|AIma";
        let game_data = game_data_factory(&[
            ("itemdata.slk", table_text),
            ("itemfunc.txt", "[phea]\nArt=Potion.blp\n"),
            ("itemstrings.txt", "[phea]\nName=Potion\n"),
        ]);

        let records = ItemObjects::from(&game_data).records();

        let identity = RecordIdentity::from("phea");
        let record = records.maybe_object(&identity).unwrap();
        let item = ItemRecord {
            class: ItemClass::PermanentItem,
            abilities: identity_list_factory(&["AIh1"]),
            cooldown_group: Some(RecordIdentity::from("AIhe")),
        };
        assert_eq!(records.object_count(), 1);
        assert_eq!(record.names, ["Potion"]);
        assert_eq!(record.icons, ["potion.blp"]);
        assert_eq!(record.definition, DefinitionRecord::from(item));
    }

    #[test]
    fn an_item_without_an_icon_has_an_empty_icon() {
        let game_data = game_data_factory(&[
            ("itemdata.slk", "itemID|class\nphea|Permanent"),
            ("itemstrings.txt", "[phea]\nName=Potion\n"),
        ]);

        let records = ItemObjects::from(&game_data).records();

        let identity = RecordIdentity::from("phea");
        let record = records.maybe_object(&identity).unwrap();
        assert_eq!(record.icons, [""]);
    }
}
