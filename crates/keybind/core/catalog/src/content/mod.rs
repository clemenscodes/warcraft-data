use crate::ability_unit::AbilityUnits;
use crate::blueprint::CatalogBlueprint;
use crate::element_index::ElementIndex;
use crate::object_index::ObjectIndex;
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_ability::TalentVariant;
use keybind_core_identity::ObjectIdentity;
use keybind_core_system_hotkey::{SectionHotkeys, SystemHotkey};
use keybind_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct CatalogContent {
    object_index: ObjectIndex,
    default_hotkeys: ElementIndex<SectionHotkeys>,
    localized_hotkeys: ElementIndex<SectionHotkeys>,
    system_hotkeys: ElementIndex<SystemHotkey>,
    talent_variants: ElementIndex<TalentVariant>,
    unit_swaps: Vec<UnitSwap>,
    unit_identities: Vec<ObjectIdentity>,
    mobile_commands: Vec<ObjectIdentity>,
    ability_units: AbilityUnits,
}

impl Layer for CatalogContent {
    type Layer = DomainLayer;
}

impl ValueObject for CatalogContent {}

impl From<CatalogBlueprint> for CatalogContent {
    fn from(blueprint: CatalogBlueprint) -> Self {
        let CatalogBlueprint {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talent_variants,
            unit_swaps,
            mobile_commands,
        } = blueprint;
        let object_index = ObjectIndex::from(objects);
        let unit_identities = object_index
            .unit_objects()
            .map(|(object, _)| *object.identity());
        Self {
            default_hotkeys: ElementIndex::from(default_hotkeys),
            localized_hotkeys: ElementIndex::from(localized_hotkeys),
            system_hotkeys: ElementIndex::from(system_hotkeys),
            talent_variants: ElementIndex::from(talent_variants),
            unit_identities: unit_identities.collect(),
            ability_units: AbilityUnits::from(&object_index),
            object_index,
            unit_swaps,
            mobile_commands,
        }
    }
}

impl CatalogContent {
    pub(crate) fn object_index(&self) -> &ObjectIndex {
        &self.object_index
    }

    pub(crate) fn default_hotkeys(&self) -> &ElementIndex<SectionHotkeys> {
        &self.default_hotkeys
    }

    pub(crate) fn localized_hotkeys(&self) -> &ElementIndex<SectionHotkeys> {
        &self.localized_hotkeys
    }

    pub(crate) fn system_hotkeys(&self) -> &ElementIndex<SystemHotkey> {
        &self.system_hotkeys
    }

    pub(crate) fn talent_variants(&self) -> &ElementIndex<TalentVariant> {
        &self.talent_variants
    }

    pub(crate) fn unit_swaps(&self) -> &[UnitSwap] {
        &self.unit_swaps
    }

    pub(crate) fn unit_identities(&self) -> &[ObjectIdentity] {
        &self.unit_identities
    }

    pub(crate) fn mobile_commands(&self) -> &[ObjectIdentity] {
        &self.mobile_commands
    }

    pub(crate) fn ability_units(&self) -> &AbilityUnits {
        &self.ability_units
    }
}
