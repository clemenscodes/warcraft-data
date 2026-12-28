pub mod gameplay_constants;
pub mod hotkey;
pub mod object;
pub mod talent_variant;
pub mod unit_swap;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use gameplay_constants::GameplayConstantsRecord;
use hotkey::section::SectionHotkeysRecord;
use hotkey::system::SystemHotkeyRecord;
use object::ObjectRecord;
use talent_variant::TalentVariantRecord;
use unit_swap::UnitSwapRecord;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_catalog::{CatalogBlueprint, UnitTiers};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CatalogRecord<'text> {
    pub objects: Vec<ObjectRecord<'text>>,
    pub default_hotkeys: Vec<SectionHotkeysRecord>,
    pub localized_hotkeys: Vec<SectionHotkeysRecord>,
    pub system_hotkeys: Vec<SystemHotkeyRecord<'text>>,
    pub talent_variants: Vec<TalentVariantRecord<'text>>,
    pub unit_tiers: Vec<Vec<&'text str>>,
    pub unit_swaps: Vec<UnitSwapRecord<'text>>,
    pub gameplay_constants: GameplayConstantsRecord,
}

impl Layer for CatalogRecord<'_> {
    type Layer = ApplicationLayer;
}

impl From<CatalogRecord<'static>> for CatalogBlueprint {
    fn from(record: CatalogRecord<'static>) -> Self {
        let CatalogRecord {
            objects,
            unit_tiers,
            unit_swaps,
            gameplay_constants,
            ..
        } = record;
        let tiers = unit_tiers.into_iter().map(|units| {
            let identities: Vec<ObjectIdentity> = units
                .into_iter()
                .map(ObjectIdentity::from)
                .collect();
            UnitTiers::from(identities)
        });
        Self {
            objects: objects.into_iter().map(Object::from).collect(),
            unit_tiers: tiers.collect(),
            unit_swaps: unit_swaps.into_iter().map(UnitSwap::from).collect(),
            gameplay_constants: GameplayConstants::from(gameplay_constants),
        }
    }
}
