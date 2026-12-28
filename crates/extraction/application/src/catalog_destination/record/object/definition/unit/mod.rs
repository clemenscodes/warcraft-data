pub mod combat;
pub mod editor;
pub mod hero;
pub mod kind;
pub mod mana_pool;
pub mod mode;
pub mod specialty;

use combat::UnitCombat;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use editor::presence::EditorPresence;
use editor::visibility::EditorVisibility;
use extraction_core_record::objects::object::definition::unit;
use hero::HeroAttributes;
use kind::UnitKind;
use mode::UnitMode;
use specialty::UnitSpecialty;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitRecord {
    pub kind: UnitKind,
    pub construction_time: u32,
    pub level: u32,
    pub gold_cost: u32,
    pub abilities: Vec<String>,
    pub hero_abilities: Vec<String>,
    pub researches: Vec<String>,
    pub structures: Vec<String>,
    pub trained_units: Vec<String>,
    pub sold_items: Vec<String>,
    pub sold_units: Vec<String>,
    pub mode: UnitMode,
    pub editor_presence: EditorPresence,
    pub editor_visibility: EditorVisibility,
    pub specialty: UnitSpecialty,
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
}

impl Layer for UnitRecord {
    type Layer = ApplicationLayer;
}

impl From<unit::UnitRecord> for UnitRecord {
    fn from(record: unit::UnitRecord) -> Self {
        let unit::UnitRecord {
            kind,
            construction_time,
            level,
            gold_cost,
            abilities,
            hero_abilities,
            researches,
            structures,
            trained_units,
            sold_items,
            sold_units,
            mode,
            editor_presence,
            editor_visibility,
            specialty,
            combat,
            hero_attributes,
        } = record;
        Self {
            kind: UnitKind::from(kind),
            construction_time,
            level,
            gold_cost,
            abilities: abilities.into_iter().map(String::from).collect(),
            hero_abilities: hero_abilities.into_iter().map(String::from).collect(),
            researches: researches.into_iter().map(String::from).collect(),
            structures: structures.into_iter().map(String::from).collect(),
            trained_units: trained_units.into_iter().map(String::from).collect(),
            sold_items: sold_items.into_iter().map(String::from).collect(),
            sold_units: sold_units.into_iter().map(String::from).collect(),
            mode: UnitMode::from(mode),
            editor_presence: EditorPresence::from(editor_presence),
            editor_visibility: EditorVisibility::from(editor_visibility),
            specialty: UnitSpecialty::from(specialty),
            combat: UnitCombat::from(combat),
            hero_attributes: hero_attributes.map(HeroAttributes::from),
        }
    }
}
