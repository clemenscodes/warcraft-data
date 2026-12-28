use crate::command_card::SlotName;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollidingSlot {
    slot_identity: SlotIdentity,
    slot_name: SlotName,
    unit_count: usize,
}

impl Layer for CollidingSlot {
    type Layer = ApplicationLayer;
}

impl ReadModel for CollidingSlot {}

impl From<&keybind_core_collision::cross_unit_report::CollidingSlot> for CollidingSlot {
    fn from(colliding_slot: &keybind_core_collision::cross_unit_report::CollidingSlot) -> Self {
        Self {
            slot_identity: SlotIdentity::from(colliding_slot.slot_identity()),
            slot_name: SlotName::from(colliding_slot.slot_name().clone()),
            unit_count: colliding_slot.unit_count(),
        }
    }
}

impl CollidingSlot {
    pub fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub fn slot_name(&self) -> &SlotName {
        &self.slot_name
    }

    pub fn unit_count(&self) -> usize {
        self.unit_count
    }
}
