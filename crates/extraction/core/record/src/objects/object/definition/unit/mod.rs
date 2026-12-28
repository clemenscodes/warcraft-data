pub mod combat;
pub mod editor;
pub mod hero;

mod kind;
mod mana_pool;
mod mode;
mod specialty;

use crate::identity::IdentityList;
use combat::UnitCombat;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use editor::{EditorPresence, EditorVisibility};
use hero::HeroAttributes;
pub use kind::UnitKind;
pub use mana_pool::ManaPool;
pub use mode::UnitMode;
pub use specialty::UnitSpecialty;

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
