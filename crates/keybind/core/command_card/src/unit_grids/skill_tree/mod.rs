use super::card_draft::CardDraft;
use super::slot_source::SlotSource;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_slot::CommandCard;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct SkillTree {
    command_card: CommandCard,
}

impl Layer for SkillTree {
    type Layer = DomainLayer;
}

impl ValueObject for SkillTree {}

impl From<SlotSource<'_>> for SkillTree {
    fn from(slot_source: SlotSource<'_>) -> Self {
        let hero_abilities = slot_source.definition().hero_abilities().iter();
        let research_slots = hero_abilities
            .filter_map(|ability_identity| slot_source.maybe_research_slot(*ability_identity));
        let cancel_slot = slot_source
            .catalog()
            .maybe_cancel_command()
            .and_then(|command_identity| slot_source.maybe_command_slot(command_identity));
        let card_slots = research_slots.chain(cancel_slot);
        let card_draft = CardDraft::default().insert_slots(card_slots);
        let command_card = card_draft.command_card();
        Self { command_card }
    }
}

impl From<SkillTree> for CommandCard {
    fn from(skill_tree: SkillTree) -> Self {
        skill_tree.command_card
    }
}
