use crate::identity::IdentityList;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use warcraft_core_unit::{
    EditorPresence, EditorVisibility, HeroAttributes, UnitCombat, UnitKind, UnitMode, UnitSpecialty,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitRecord {
    pub kind: UnitKind,
    pub construction_time: u32,
    pub level: u32,
    pub gold_cost: u32,
    pub abilities: IdentityList,
    pub hero_abilities: IdentityList,
    pub researches: IdentityList,
    pub structures: IdentityList,
    pub trained_units: IdentityList,
    pub sold_items: IdentityList,
    pub sold_units: IdentityList,
    pub mode: UnitMode,
    pub editor_presence: EditorPresence,
    pub editor_visibility: EditorVisibility,
    pub specialty: UnitSpecialty,
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
}

impl Layer for UnitRecord {
    type Layer = DomainLayer;
}

impl ValueObject for UnitRecord {}
