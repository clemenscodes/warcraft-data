pub mod class;

use crate::identity::{IdentityList, RecordIdentity};
use class::ItemClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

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
