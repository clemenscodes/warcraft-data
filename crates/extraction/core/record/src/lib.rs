pub mod identity;
pub mod objects;
pub mod system_hotkey;
pub mod talent;
pub mod unit_swap;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use identity::IdentityList;
use objects::ObjectRecords;
use system_hotkey::SystemHotkeyRecord;
use talent::TalentRecord;
use unit_swap::UnitSwapRecord;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_hotkey::SectionHotkeys;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CatalogRecord {
    pub objects: ObjectRecords,
    pub default_hotkeys: Vec<SectionHotkeys>,
    pub localized_hotkeys: Vec<SectionHotkeys>,
    pub system_hotkeys: Vec<SystemHotkeyRecord>,
    pub talents: Vec<TalentRecord>,
    pub unit_tiers: Vec<IdentityList>,
    pub unit_swaps: Vec<UnitSwapRecord>,
    pub gameplay_constants: GameplayConstants,
}

impl Layer for CatalogRecord {
    type Layer = DomainLayer;
}

impl ValueObject for CatalogRecord {}
