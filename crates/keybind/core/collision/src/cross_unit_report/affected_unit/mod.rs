use crate::cross_unit_report::colliding_slot::CollidingSlot;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AffectedUnit {
    unit_name: String,
    unit_identity: ObjectIdentity,
    colliding_slots: Vec<CollidingSlot>,
}

impl Layer for AffectedUnit {
    type Layer = DomainLayer;
}

impl ValueObject for AffectedUnit {}

impl From<(ObjectIdentity, &str, Vec<CollidingSlot>)> for AffectedUnit {
    fn from(
        (unit_identity, unit_name, mut colliding_slots): (ObjectIdentity, &str, Vec<CollidingSlot>),
    ) -> Self {
        colliding_slots.sort_by_key(|colliding_slot| colliding_slot.slot_identity().text());
        Self {
            unit_name: String::from(unit_name),
            unit_identity,
            colliding_slots,
        }
    }
}

impl AffectedUnit {
    pub fn unit_name(&self) -> &str {
        &self.unit_name
    }

    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn colliding_slots(&self) -> &[CollidingSlot] {
        &self.colliding_slots
    }
}

impl fmt::Display for AffectedUnit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let slot_texts: Vec<String> = self
            .colliding_slots
            .iter()
            .map(CollidingSlot::to_string)
            .collect();
        let slot_text = slot_texts.join("  ×  ");
        let unit_text = self.unit_identity.text();
        write!(
            formatter,
            "  {} ({unit_text}):  {slot_text}",
            self.unit_name
        )
    }
}
