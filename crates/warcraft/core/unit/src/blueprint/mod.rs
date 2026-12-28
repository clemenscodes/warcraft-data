use crate::combat::UnitCombat;
use crate::editor::{EditorPresence, EditorVisibility};
use crate::hero::HeroAttributes;
use crate::kind::UnitKind;
use crate::mode::UnitMode;
use crate::specialty::UnitSpecialty;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitBlueprint {
    pub kind: UnitKind,
    pub construction_time: u32,
    pub level: u32,
    pub gold_cost: u32,
    pub abilities: Vec<ObjectIdentity>,
    pub hero_abilities: Vec<ObjectIdentity>,
    pub researches: Vec<ObjectIdentity>,
    pub structures: Vec<ObjectIdentity>,
    pub trained_units: Vec<ObjectIdentity>,
    pub sold_items: Vec<ObjectIdentity>,
    pub sold_units: Vec<ObjectIdentity>,
    pub mode: UnitMode,
    pub editor_presence: EditorPresence,
    pub editor_visibility: EditorVisibility,
    pub specialty: UnitSpecialty,
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
}

impl Layer for UnitBlueprint {
    type Layer = DomainLayer;
}

impl ValueObject for UnitBlueprint {}
