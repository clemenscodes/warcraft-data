use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_slot::{CardContext, SlotIdentity};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SlotSelection {
    slot_identity: SlotIdentity,
    card_context: CardContext,
}

impl Layer for SlotSelection {
    type Layer = ApplicationLayer;
}

impl From<(SlotIdentity, CardContext)> for SlotSelection {
    fn from((slot_identity, card_context): (SlotIdentity, CardContext)) -> Self {
        Self {
            slot_identity,
            card_context,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_slot::tests::fixture::ability_factory;

    #[test]
    fn a_selection_in_the_research_menu_is_none_in_the_command_card() {
        let slot_identity = ability_factory("AHhb");

        let selection = SlotSelection::from((slot_identity, CardContext::ResearchMenu));

        let counterpart = SlotSelection::from((slot_identity, CardContext::CommandCard));
        assert_ne!(selection, counterpart);
    }
}
