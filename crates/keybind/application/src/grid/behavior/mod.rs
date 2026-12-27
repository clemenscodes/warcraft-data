use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_modification::movement::{CompanionPolicy, SlotMove};
use keybind_core_slot::CardContext;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum GridBehavior {
    #[default]
    CommandCard,
    ResearchMenu,
    AlternateForm,
}

impl Layer for GridBehavior {
    type Layer = ApplicationLayer;
}

impl GridBehavior {
    pub fn card_context(&self) -> CardContext {
        match self {
            Self::CommandCard | Self::AlternateForm => CardContext::CommandCard,
            Self::ResearchMenu => CardContext::ResearchMenu,
        }
    }

    pub fn companion_policy(&self) -> CompanionPolicy {
        match self {
            Self::CommandCard | Self::ResearchMenu => CompanionPolicy::Escort,
            Self::AlternateForm => CompanionPolicy::Independence,
        }
    }

    pub fn has_command_buttons(&self) -> bool {
        self.card_context() == CardContext::CommandCard
    }

    pub fn configure_move<'card>(&self, slot_move: SlotMove<'card>) -> SlotMove<'card> {
        slot_move
            .set_card_context(self.card_context())
            .set_companion_policy(self.companion_policy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::query::tests::fixture::coordinate_factory;
    use keybind_core_layout::GridLayout;
    use keybind_core_slot::tests::fixture::ability_factory;

    #[test]
    fn a_behavior_states_the_positions_and_the_companion_of_its_grid() {
        let grid_behaviors = [
            GridBehavior::CommandCard,
            GridBehavior::ResearchMenu,
            GridBehavior::AlternateForm,
        ];

        let card_contexts = grid_behaviors.map(|grid_behavior| grid_behavior.card_context());

        let companion_policies = grid_behaviors
            .map(|grid_behavior| grid_behavior.companion_policy());
        assert_eq!(
            card_contexts,
            [
                CardContext::CommandCard,
                CardContext::ResearchMenu,
                CardContext::CommandCard,
            ]
        );
        assert_eq!(
            companion_policies,
            [
                CompanionPolicy::Escort,
                CompanionPolicy::Escort,
                CompanionPolicy::Independence,
            ]
        );
        assert_eq!(
            grid_behaviors.map(|grid_behavior| grid_behavior.has_command_buttons()),
            [true, false, true]
        );
    }

    #[test]
    fn a_move_has_the_positions_and_the_companion_of_its_grid() {
        let slot_identities = [ability_factory("ACad")];
        let target = coordinate_factory("1,0");
        let slot_move = SlotMove::from((
            GridLayout::default(),
            &slot_identities[..],
            slot_identities[0],
            target,
        ));

        let slot_moves = [
            GridBehavior::CommandCard,
            GridBehavior::ResearchMenu,
            GridBehavior::AlternateForm,
        ]
        .map(|grid_behavior| grid_behavior.configure_move(slot_move));

        assert_eq!(
            slot_moves,
            [
                slot_move,
                slot_move.set_card_context(CardContext::ResearchMenu),
                slot_move.set_companion_policy(CompanionPolicy::Independence),
            ]
        );
    }
}
