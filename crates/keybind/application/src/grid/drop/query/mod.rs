use crate::coordinate::Coordinate;
use crate::custom_keys::CustomKeys;
use crate::grid::GridBehavior;
use crate::grid::drop::DropDecision;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DropQuery<'keys> {
    custom_keys: &'keys CustomKeys,
    slot_identities: &'keys [SlotIdentity],
    grid_behavior: GridBehavior,
    source: Coordinate,
    target: Coordinate,
}

impl Layer for DropQuery<'_> {
    type Layer = ApplicationLayer;
}

impl Query for DropQuery<'_> {
    type Output = DropDecision;
}

impl<'keys>
    From<(
        &'keys CustomKeys,
        &'keys [SlotIdentity],
        GridBehavior,
        Coordinate,
        Coordinate,
    )> for DropQuery<'keys>
{
    fn from(
        (custom_keys, slot_identities, grid_behavior, source, target): (
            &'keys CustomKeys,
            &'keys [SlotIdentity],
            GridBehavior,
            Coordinate,
            Coordinate,
        ),
    ) -> Self {
        Self {
            custom_keys,
            slot_identities,
            grid_behavior,
            source,
            target,
        }
    }
}

impl DropQuery<'_> {
    pub(super) fn maybe_obstacle(&self) -> Option<SlotIdentity> {
        let card_context = self.grid_behavior.card_context();
        let select_slot = |coordinate| {
            self.custom_keys
                .maybe_slot(self.slot_identities, card_context, coordinate)
        };
        let source_slot = select_slot(self.source)?;
        let has_reservation = self.grid_behavior.has_command_buttons();
        if !has_reservation || select_slot(self.target).is_some() {
            return None;
        }
        let mut slot_identities = self.slot_identities.iter().copied();
        slot_identities.find(|slot_identity| {
            slot_identity.object_identity() != source_slot.object_identity()
                && self.has_off_state_target(*slot_identity)
        })
    }

    fn has_off_state_target(&self, slot_identity: SlotIdentity) -> bool {
        let SlotIdentity::Ability { ability_identity } = slot_identity else {
            return false;
        };
        let off_slot = SlotIdentity::OffState { ability_identity };
        let card_context = self.grid_behavior.card_context();
        self.custom_keys.maybe_position(off_slot, card_context) == Some(self.target)
    }
}
