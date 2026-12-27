mod ability_slots;

use super::card_draft::{CardDraft, CardSlot};
use super::slot_source::SlotSource;
use ability_slots::AbilitySlots;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use keybind_core_slot::CommandCard;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct MainCard {
    command_card: CommandCard,
}

impl Layer for MainCard {
    type Layer = DomainLayer;
}

impl ValueObject for MainCard {}

impl From<SlotSource<'_>> for MainCard {
    fn from(slot_source: SlotSource<'_>) -> Self {
        let catalog = slot_source.catalog();
        let commands = catalog.command_card(slot_source.unit_identity()).iter();
        let command_slots = commands
            .filter_map(|command_identity| slot_source.maybe_command_slot(*command_identity));
        let command_draft = CardDraft::default()
            .insert_slots(command_slots)
            .discard_overflow();
        let product_draft = match slot_source.definition().resolve_effective_kind() {
            UnitKind::Structure => Self::insert_products(command_draft, slot_source),
            UnitKind::Hero | UnitKind::Soldier | UnitKind::Worker => command_draft,
        };
        let ability_slots = AbilitySlots::from(slot_source);
        let ability_draft = product_draft
            .insert_slots(ability_slots.into_iter())
            .append_overflow();
        let skill_draft = ability_draft
            .insert_slots(Self::select_skill_slot(slot_source).into_iter());
        let command_card = skill_draft.command_card();
        Self { command_card }
    }
}

impl From<MainCard> for CommandCard {
    fn from(main_card: MainCard) -> Self {
        main_card.command_card
    }
}

impl MainCard {
    fn insert_products(command_draft: CardDraft, slot_source: SlotSource<'_>) -> CardDraft {
        let definition = slot_source.definition();
        let trained_units = definition.trained_units().iter();
        let trained_slots = trained_units
            .filter_map(|trained_unit| slot_source.maybe_ability_slot(*trained_unit));
        let trained_draft = trained_slots
            .fold(command_draft, |card_draft, trained_slot| {
                Self::insert_trained_slot(card_draft, trained_slot, slot_source)
            })
            .append_overflow();
        let products = [
            definition.researches(),
            definition.sold_items(),
            definition.sold_units(),
        ];
        products
            .into_iter()
            .fold(trained_draft, |card_draft, identities| {
                Self::insert_product_group(card_draft, identities, slot_source)
            })
    }

    fn insert_trained_slot(
        card_draft: CardDraft,
        trained_slot: CardSlot,
        slot_source: SlotSource<'_>,
    ) -> CardDraft {
        let trained_unit = trained_slot.slot_identity().object_identity();
        let has_swapped_occupant = card_draft
            .maybe_occupant(trained_slot)
            .map(|occupant| occupant.object_identity())
            .is_some_and(|occupant| slot_source.catalog().is_unit_swap(trained_unit, occupant));
        if has_swapped_occupant {
            return card_draft;
        }
        card_draft.insert_slot(trained_slot)
    }

    fn insert_product_group(
        card_draft: CardDraft,
        products: &[ObjectIdentity],
        slot_source: SlotSource<'_>,
    ) -> CardDraft {
        let product_slots = products
            .iter()
            .filter_map(|product| slot_source.maybe_ability_slot(*product));
        card_draft.insert_slots(product_slots).append_overflow()
    }

    fn select_skill_slot(slot_source: SlotSource<'_>) -> Option<CardSlot> {
        let definition = slot_source.definition();
        match definition.resolve_effective_kind() {
            UnitKind::Hero if !definition.hero_abilities().is_empty() => slot_source
                .catalog()
                .maybe_skill_command()
                .and_then(|command_identity| slot_source.maybe_command_slot(command_identity)),
            UnitKind::Hero | UnitKind::Soldier | UnitKind::Structure | UnitKind::Worker => None,
        }
    }
}
