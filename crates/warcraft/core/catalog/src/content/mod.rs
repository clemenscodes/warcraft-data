use crate::ability::{AbilityTexts, AbilityUnits, CounterpartIndex};
use crate::blueprint::CatalogBlueprint;
use crate::command_card::{CommandCard, MOBILE_COMMANDS};
use crate::element_index::ElementIndex;
use crate::name_text::NameTexts;
use crate::object_index::ObjectIndex;
use crate::structure_rank::StructureRanks;
use crate::tier::UnitTiers;
use crate::variant::VariantIndex;
use domain_driven_design_core::entity::Entity;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::collections::{BTreeMap, BTreeSet};
use warcraft_core_ability::TalentVariant;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_hotkey::{SectionHotkeys, SystemHotkey};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct CatalogContent {
    object_index: ObjectIndex,
    default_hotkeys: ElementIndex<SectionHotkeys>,
    localized_hotkeys: ElementIndex<SectionHotkeys>,
    system_hotkeys: ElementIndex<SystemHotkey>,
    talent_variants: ElementIndex<TalentVariant>,
    unit_tiers: Vec<UnitTiers>,
    unit_swaps: Vec<UnitSwap>,
    gameplay_constants: GameplayConstants,
    unit_identities: Vec<ObjectIdentity>,
    sold_units: BTreeSet<ObjectIdentity>,
    mobile_commands: Vec<ObjectIdentity>,
    command_cards: BTreeMap<ObjectIdentity, CommandCard>,
    variant_index: VariantIndex,
    structure_ranks: StructureRanks,
    counterpart_index: CounterpartIndex,
    ability_units: AbilityUnits,
    ability_texts: AbilityTexts,
    name_texts: NameTexts,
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
            unit_tiers,
            unit_swaps,
            gameplay_constants,
        } = blueprint;
        let object_index = ObjectIndex::from(objects);
        let variant_index = VariantIndex::from((&object_index, &unit_tiers[..], &unit_swaps[..]));
        let unit_identities = object_index
            .unit_objects()
            .map(|(object, _)| *object.identity());
        let sold_units = object_index
            .unit_objects()
            .flat_map(|(_, unit)| unit.sold_units());
        let command_cards = object_index.unit_objects().map(|(object, unit)| {
            let command_card = CommandCard::from((&object_index, object, unit));
            (*object.identity(), command_card)
        });
        let mobile_commands = MOBILE_COMMANDS
            .into_iter()
            .filter_map(|command| object_index.maybe_command(command));
        Self {
            default_hotkeys: ElementIndex::from(default_hotkeys),
            localized_hotkeys: ElementIndex::from(localized_hotkeys),
            system_hotkeys: ElementIndex::from(system_hotkeys),
            talent_variants: ElementIndex::from(talent_variants),
            unit_identities: unit_identities.collect(),
            sold_units: sold_units.copied().collect(),
            mobile_commands: mobile_commands.collect(),
            command_cards: command_cards.collect(),
            structure_ranks: StructureRanks::from(&object_index),
            counterpart_index: CounterpartIndex::from((&object_index, variant_index.unit_tiers())),
            ability_units: AbilityUnits::from(&object_index),
            ability_texts: AbilityTexts::from(&object_index),
            name_texts: NameTexts::from(&object_index),
            object_index,
            unit_tiers,
            unit_swaps,
            gameplay_constants,
            variant_index,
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

    pub(crate) fn unit_tiers(&self) -> &[UnitTiers] {
        &self.unit_tiers
    }

    pub(crate) fn unit_swaps(&self) -> &[UnitSwap] {
        &self.unit_swaps
    }

    pub(crate) fn gameplay_constants(&self) -> &GameplayConstants {
        &self.gameplay_constants
    }

    pub(crate) fn unit_identities(&self) -> &[ObjectIdentity] {
        &self.unit_identities
    }

    pub(crate) fn sold_units(&self) -> &BTreeSet<ObjectIdentity> {
        &self.sold_units
    }

    pub(crate) fn mobile_commands(&self) -> &[ObjectIdentity] {
        &self.mobile_commands
    }

    pub(crate) fn command_cards(&self) -> &BTreeMap<ObjectIdentity, CommandCard> {
        &self.command_cards
    }

    pub(crate) fn variant_index(&self) -> &VariantIndex {
        &self.variant_index
    }

    pub(crate) fn structure_ranks(&self) -> &StructureRanks {
        &self.structure_ranks
    }

    pub(crate) fn counterpart_index(&self) -> &CounterpartIndex {
        &self.counterpart_index
    }

    pub(crate) fn ability_units(&self) -> &AbilityUnits {
        &self.ability_units
    }

    pub(crate) fn name_texts(&self) -> &NameTexts {
        &self.name_texts
    }

    pub(crate) fn ability_texts(&self) -> &AbilityTexts {
        &self.ability_texts
    }
}
