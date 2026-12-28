use crate::ability::{AbilityTexts, AbilityUnits, CounterpartIndex};
use crate::blueprint::CatalogBlueprint;
use crate::command_card::{CommandCard, MOBILE_COMMANDS};
use crate::name_text::NameTexts;
use crate::object_index::ObjectIndex;
use crate::structure_rank::StructureRanks;
use crate::variant::VariantIndex;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct CatalogContent {
    object_index: ObjectIndex,
    gameplay_constants: GameplayConstants,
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
            unit_tiers,
            unit_swaps,
            gameplay_constants,
        } = blueprint;
        let object_index = ObjectIndex::from(objects);
        let variant_index = VariantIndex::from((&object_index, &unit_tiers[..], &unit_swaps[..]));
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
            sold_units: sold_units.copied().collect(),
            mobile_commands: mobile_commands.collect(),
            command_cards: command_cards.collect(),
            structure_ranks: StructureRanks::from(&object_index),
            counterpart_index: CounterpartIndex::from((&object_index, variant_index.unit_tiers())),
            ability_units: AbilityUnits::from(&object_index),
            ability_texts: AbilityTexts::from(&object_index),
            name_texts: NameTexts::from(&object_index),
            object_index,
            gameplay_constants,
            variant_index,
        }
    }
}

impl CatalogContent {
    pub(crate) fn object_index(&self) -> &ObjectIndex {
        &self.object_index
    }

    pub(crate) fn gameplay_constants(&self) -> &GameplayConstants {
        &self.gameplay_constants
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
