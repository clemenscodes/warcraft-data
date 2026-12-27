use crate::identity::RecordIdentity;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TalentRecord {
    pub talent: RecordIdentity,
    pub base_ability: RecordIdentity,
}

impl Layer for TalentRecord {
    type Layer = DomainLayer;
}

impl ValueObject for TalentRecord {}
