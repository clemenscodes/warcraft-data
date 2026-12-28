pub mod class;

use class::ItemClass;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_record::objects::object::definition::item;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ItemRecord {
    pub class: ItemClass,
    pub abilities: Vec<String>,
    pub cooldown_group: Option<String>,
}

impl Layer for ItemRecord {
    type Layer = ApplicationLayer;
}

impl From<item::ItemRecord> for ItemRecord {
    fn from(record: item::ItemRecord) -> Self {
        let item::ItemRecord {
            class,
            abilities,
            cooldown_group,
        } = record;
        Self {
            class: ItemClass::from(class),
            abilities: abilities.into_iter().map(String::from).collect(),
            cooldown_group: cooldown_group.map(String::from),
        }
    }
}
