use crate::identity::{IdentityList, RecordIdentity};
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_item::ItemClass;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ItemRecord {
    pub class: ItemClass,
    pub abilities: IdentityList,
    pub cooldown_group: Option<RecordIdentity>,
}

impl Layer for ItemRecord {
    type Layer = DomainLayer;
}

impl ValueObject for ItemRecord {}
