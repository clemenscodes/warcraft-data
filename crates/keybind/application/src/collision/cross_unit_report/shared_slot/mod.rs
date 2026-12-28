use crate::identity::ObjectIdentity;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SharedSlot {
    slot_identity: SlotIdentity,
    unit_identities: Vec<ObjectIdentity>,
}

impl Layer for SharedSlot {
    type Layer = ApplicationLayer;
}

impl ReadModel for SharedSlot {}

impl From<&keybind_core_collision::cross_unit_report::SharedSlot> for SharedSlot {
    fn from(shared_slot: &keybind_core_collision::cross_unit_report::SharedSlot) -> Self {
        Self {
            slot_identity: SlotIdentity::from(shared_slot.slot_identity()),
            unit_identities: shared_slot
                .unit_identities()
                .iter()
                .copied()
                .map(ObjectIdentity::from)
                .collect(),
        }
    }
}

impl SharedSlot {
    pub fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub fn unit_identities(&self) -> &[ObjectIdentity] {
        &self.unit_identities
    }
}
