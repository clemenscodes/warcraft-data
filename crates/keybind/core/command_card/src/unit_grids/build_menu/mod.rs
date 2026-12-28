use super::card_draft::CardDraft;
use super::slot_source::SlotSource;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_slot::CommandCard;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct BuildMenu {
    command_card: CommandCard,
}

impl Layer for BuildMenu {
    type Layer = DomainLayer;
}

impl ValueObject for BuildMenu {}

impl From<SlotSource<'_>> for BuildMenu {
    fn from(slot_source: SlotSource<'_>) -> Self {
        let catalog = slot_source.catalog();
        let definition = slot_source.definition();
        let menu_command = catalog.maybe_structure_menu_command(slot_source.unit_identity());
        let command_slot = menu_command
            .and_then(|command_identity| slot_source.maybe_command_slot(command_identity));
        let structures = definition.structures().iter();
        let structure_slots = structures
            .filter_map(|structure_identity| slot_source.maybe_ability_slot(*structure_identity));
        let card_slots = command_slot.into_iter().chain(structure_slots);
        let card_draft = CardDraft::default().insert_slots(card_slots);
        let command_card = card_draft.command_card();
        Self { command_card }
    }
}

impl From<BuildMenu> for CommandCard {
    fn from(build_menu: BuildMenu) -> Self {
        build_menu.command_card
    }
}
