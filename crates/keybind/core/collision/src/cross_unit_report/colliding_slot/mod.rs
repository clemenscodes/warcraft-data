use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_command_card::SlotName;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollidingSlot {
    slot_identity: SlotIdentity,
    slot_name: SlotName,
    unit_count: usize,
}

impl Layer for CollidingSlot {
    type Layer = DomainLayer;
}

impl ValueObject for CollidingSlot {}

impl From<(SlotIdentity, SlotName, usize)> for CollidingSlot {
    fn from((slot_identity, slot_name, unit_count): (SlotIdentity, SlotName, usize)) -> Self {
        Self {
            slot_identity,
            slot_name,
            unit_count,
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

impl fmt::Display for CollidingSlot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            slot_name,
            unit_count,
            ..
        } = self;
        let unit_noun = if *unit_count == 1 { "unit" } else { "units" };
        write!(formatter, "{slot_name} [{unit_count} {unit_noun}]")
    }
}
