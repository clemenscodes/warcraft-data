use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SharedSlot {
    slot_identity: SlotIdentity,
    unit_identities: Vec<ObjectIdentity>,
}

impl Layer for SharedSlot {
    type Layer = DomainLayer;
}

impl ValueObject for SharedSlot {}

impl From<(SlotIdentity, &BTreeSet<ObjectIdentity>)> for SharedSlot {
    fn from((slot_identity, units): (SlotIdentity, &BTreeSet<ObjectIdentity>)) -> Self {
        let mut unit_identities = Vec::from_iter(units.iter().copied());
        unit_identities.sort_by_key(ObjectIdentity::text);
        Self {
            slot_identity,
            unit_identities,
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
