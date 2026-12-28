use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum CardContext {
    #[default]
    CommandCard,
    ResearchMenu,
}

impl Layer for CardContext {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_slot::CardContext> for CardContext {
    fn from(card_context: keybind_core_slot::CardContext) -> Self {
        match card_context {
            keybind_core_slot::CardContext::CommandCard => Self::CommandCard,
            keybind_core_slot::CardContext::ResearchMenu => Self::ResearchMenu,
        }
    }
}

impl From<CardContext> for keybind_core_slot::CardContext {
    fn from(card_context: CardContext) -> Self {
        match card_context {
            CardContext::CommandCard => Self::CommandCard,
            CardContext::ResearchMenu => Self::ResearchMenu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_context_of_a_card_survives_the_core() {
        let card_contexts = [CardContext::CommandCard, CardContext::ResearchMenu];

        let core_card_contexts = card_contexts.map(keybind_core_slot::CardContext::from);

        assert_eq!(core_card_contexts.map(CardContext::from), card_contexts);
    }
}
