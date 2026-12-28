mod card_slot;

use alloc::vec::Vec;
pub(crate) use card_slot::CardSlot;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_slot::{CommandCard, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CardDraft {
    command_card: CommandCard,
    overflow_slots: Vec<SlotIdentity>,
}

impl Layer for CardDraft {
    type Layer = DomainLayer;
}

impl ValueObject for CardDraft {}

impl From<CommandCard> for CardDraft {
    fn from(command_card: CommandCard) -> Self {
        let overflow_slots = Vec::new();
        Self {
            command_card,
            overflow_slots,
        }
    }
}

impl CardDraft {
    pub(crate) fn command_card(&self) -> CommandCard {
        self.command_card
    }

    pub(crate) fn maybe_occupant(&self, card_slot: CardSlot) -> Option<SlotIdentity> {
        let coordinate = card_slot.maybe_coordinate()?;
        self.command_card.maybe_slot(coordinate)
    }

    pub(crate) fn insert_slot(self, card_slot: CardSlot) -> Self {
        let Self {
            command_card,
            mut overflow_slots,
        } = self;
        let slot_identity = card_slot.slot_identity();
        let expanded_card = card_slot
            .maybe_coordinate()
            .map(|coordinate| command_card.try_insert_slot(coordinate, slot_identity));
        if let Some(Ok(command_card)) = expanded_card {
            return Self {
                command_card,
                overflow_slots,
            };
        }
        overflow_slots.push(slot_identity);
        Self {
            command_card,
            overflow_slots,
        }
    }

    pub(crate) fn insert_slots(self, card_slots: impl Iterator<Item = CardSlot>) -> Self {
        card_slots.fold(self, Self::insert_slot)
    }

    pub(crate) fn append_overflow(self) -> Self {
        let Self {
            command_card,
            overflow_slots,
        } = self;
        let overflow_slots = overflow_slots.into_iter();
        let command_card = overflow_slots.fold(command_card, |command_card, slot_identity| {
            let expanded_card = command_card.try_append_slot(slot_identity);
            expanded_card.unwrap_or(command_card)
        });
        Self::from(command_card)
    }

    pub(crate) fn discard_overflow(self) -> Self {
        Self::from(self.command_card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_grid::{Column, Coordinate, Row};
    use keybind_core_hotkey::AbilityIdentity;
    use keybind_core_identity::ObjectIdentity;

    mod fixture {
        use super::{AbilityIdentity, ObjectIdentity, SlotIdentity};

        pub(super) fn ability_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::Ability { ability_identity }
        }
    }

    #[test]
    fn a_slot_is_in_the_cell_of_its_coordinate() {
        let coordinate = Coordinate::from((Column::RightEdge, Row::Bottom));
        let ability = fixture::ability_factory("AHhb");
        let card_slot = CardSlot::from((ability, Some(coordinate)));

        let card_draft = CardDraft::default().insert_slot(card_slot);

        assert_eq!(card_draft.maybe_occupant(card_slot), Some(ability));
        assert_eq!(
            card_draft.command_card().maybe_slot(coordinate),
            Some(ability)
        );
    }

    #[test]
    fn a_slot_without_a_cell_of_its_own_is_in_the_first_empty_cell_of_the_overflow() {
        let abilities = ["AHhb", "AHds", "AHre"].map(fixture::ability_factory);
        let coordinate = Some(Coordinate::default());
        let card_slots = [
            CardSlot::from((abilities[0], coordinate)),
            CardSlot::from((abilities[1], coordinate)),
            CardSlot::from((abilities[2], None)),
        ];

        let card_draft = CardDraft::default().insert_slots(card_slots.into_iter());

        assert_eq!(card_draft.maybe_occupant(card_slots[2]), None);
        let command_card = card_draft.clone().discard_overflow().command_card();
        assert_eq!(
            Vec::from_iter(command_card.slot_identities()),
            [abilities[0]]
        );
        let command_card = card_draft.append_overflow().command_card();
        assert_eq!(Vec::from_iter(command_card.slot_identities()), abilities);
    }

    #[test]
    fn a_full_card_has_no_cell_for_its_overflow() {
        let ability = fixture::ability_factory("AHhb");
        let card_slot = CardSlot::from((ability, None));
        let card_slots = [card_slot; 13];

        let card_draft = CardDraft::default()
            .insert_slots(card_slots.into_iter())
            .append_overflow();

        assert_eq!(card_draft.command_card().slot_identities().count(), 12);
    }
}
