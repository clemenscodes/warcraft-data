use super::card_draft::CardDraft;
use super::slot_source::SlotSource;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_slot::CommandCard;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct UprootedForm {
    command_card: CommandCard,
}

impl Layer for UprootedForm {
    type Layer = DomainLayer;
}

impl ValueObject for UprootedForm {}

impl From<SlotSource<'_>> for UprootedForm {
    fn from(slot_source: SlotSource<'_>) -> Self {
        let catalog = slot_source.catalog();
        let unit_identity = slot_source.unit_identity();
        let command_slots = catalog
            .mobile_commands()
            .iter()
            .filter_map(|command_identity| slot_source.maybe_command_slot(*command_identity));
        let abilities = slot_source.definition().abilities().iter().copied();
        let ability_slots = abilities
            .filter(|ability| !catalog.is_host_morph(*ability, unit_identity))
            .filter(|ability| !catalog.is_rooted_ability(*ability))
            .filter_map(|ability| slot_source.maybe_ability_slot(ability));
        let card_slots = command_slots.chain(ability_slots);
        let card_draft = CardDraft::default().insert_slots(card_slots);
        let command_card = card_draft.command_card();
        Self { command_card }
    }
}

impl From<UprootedForm> for CommandCard {
    fn from(uprooted_form: UprootedForm) -> Self {
        uprooted_form.command_card
    }
}
