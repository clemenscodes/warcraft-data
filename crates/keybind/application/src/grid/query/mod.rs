use crate::grid::Grid;
use crate::grid::behavior::GridBehavior;
use crate::grid::selection::SlotSelection;
use crate::grid::tier::TierSelection;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridQuery<'keys> {
    custom_keys: &'keys CustomKeys,
    slot_identities: &'keys [SlotIdentity],
    grid_layout: GridLayout,
    grid_behavior: GridBehavior,
    selection: Option<SlotSelection>,
    tier_selection: TierSelection,
    draggable_slots: &'keys [SlotIdentity],
}

impl Layer for GridQuery<'_> {
    type Layer = ApplicationLayer;
}

impl Query for GridQuery<'_> {
    type Output = Grid;
}

impl<'keys> From<(&'keys CustomKeys, &'keys [SlotIdentity], GridLayout)> for GridQuery<'keys> {
    fn from(
        (custom_keys, slot_identities, grid_layout): (
            &'keys CustomKeys,
            &'keys [SlotIdentity],
            GridLayout,
        ),
    ) -> Self {
        Self {
            custom_keys,
            slot_identities,
            grid_layout,
            grid_behavior: GridBehavior::default(),
            selection: None,
            tier_selection: TierSelection::default(),
            draggable_slots: &[],
        }
    }
}

impl<'keys> GridQuery<'keys> {
    pub fn set_grid_behavior(self, grid_behavior: GridBehavior) -> Self {
        Self {
            grid_behavior,
            ..self
        }
    }

    pub fn set_selection(self, selection: Option<SlotSelection>) -> Self {
        Self { selection, ..self }
    }

    pub fn set_tier_selection(self, tier_selection: TierSelection) -> Self {
        Self {
            tier_selection,
            ..self
        }
    }

    pub fn set_draggable_slots(self, draggable_slots: &'keys [SlotIdentity]) -> Self {
        Self {
            draggable_slots,
            ..self
        }
    }

    pub(super) fn custom_keys(&self) -> &'keys CustomKeys {
        self.custom_keys
    }

    pub(super) fn slot_identities(&self) -> &'keys [SlotIdentity] {
        self.slot_identities
    }

    pub(super) fn grid_layout(&self) -> &GridLayout {
        &self.grid_layout
    }

    pub(super) fn grid_behavior(&self) -> GridBehavior {
        self.grid_behavior
    }

    pub(super) fn tier_selection(&self) -> &TierSelection {
        &self.tier_selection
    }

    pub(super) fn is_selected_slot(&self, slot_identity: SlotIdentity) -> bool {
        let card_context = self.grid_behavior.card_context();
        let slot_selection = SlotSelection::from((slot_identity, card_context));
        self.selection == Some(slot_selection)
    }

    pub(super) fn is_draggable_slot(&self, slot_identity: SlotIdentity) -> bool {
        self.draggable_slots.is_empty() || self.draggable_slots.contains(&slot_identity)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use keybind_core_slot::CardContext;
    use keybind_core_slot::tests::fixture::ability_factory;

    pub(crate) mod fixture {
        use keybind_core_custom_keys::CustomKeys;
        use keybind_core_hotkey::HotkeyToken;
        use warcraft_core_catalog::tests::fixture::catalog_factory;
        use warcraft_core_grid::Coordinate;

        pub(crate) fn custom_keys_factory(text: &str) -> CustomKeys {
            let catalog = catalog_factory();
            CustomKeys::from((&catalog, text))
        }

        pub(crate) fn coordinate_factory(text: &str) -> Coordinate {
            text.parse().unwrap()
        }

        pub(crate) fn token_factory(character: char) -> HotkeyToken {
            character.to_string().parse().unwrap()
        }
    }

    #[test]
    fn a_slot_is_selected_in_the_grid_of_its_selection_alone() {
        let custom_keys = CustomKeys::default();
        let slot_identity = ability_factory("AHhb");
        let selection = SlotSelection::from((slot_identity, CardContext::ResearchMenu));

        let grid_query = GridQuery::from((&custom_keys, &[][..], GridLayout::default()))
            .set_selection(Some(selection));

        let research_query = grid_query
            .clone()
            .set_grid_behavior(GridBehavior::ResearchMenu);
        assert!(!grid_query.is_selected_slot(slot_identity));
        assert!(research_query.is_selected_slot(slot_identity));
        assert!(!research_query.is_selected_slot(ability_factory("AHds")));
    }

    #[test]
    fn every_slot_is_draggable_without_a_restriction() {
        let custom_keys = CustomKeys::default();
        let draggable_slots = [ability_factory("AHhb")];

        let grid_query = GridQuery::from((&custom_keys, &[][..], GridLayout::default()));

        let selection_query = grid_query.clone().set_draggable_slots(&draggable_slots);
        assert!(grid_query.is_draggable_slot(ability_factory("AHds")));
        assert!(selection_query.is_draggable_slot(ability_factory("AHhb")));
        assert!(!selection_query.is_draggable_slot(ability_factory("AHds")));
    }
}
