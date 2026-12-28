use crate::collision::cross_unit_report::colliding_slot::CollidingSlot;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AffectedUnit {
    unit_identity: ObjectIdentity,
    unit_name: String,
    colliding_slots: Vec<CollidingSlot>,
}

impl Layer for AffectedUnit {
    type Layer = ApplicationLayer;
}

impl ReadModel for AffectedUnit {}

impl From<&keybind_core_collision::cross_unit_report::AffectedUnit> for AffectedUnit {
    fn from(affected_unit: &keybind_core_collision::cross_unit_report::AffectedUnit) -> Self {
        Self {
            unit_identity: ObjectIdentity::from(affected_unit.unit_identity()),
            unit_name: String::from(affected_unit.unit_name()),
            colliding_slots: affected_unit
                .colliding_slots()
                .iter()
                .map(CollidingSlot::from)
                .collect(),
        }
    }
}

impl AffectedUnit {
    pub fn unit_identity(&self) -> ObjectIdentity {
        self.unit_identity
    }

    pub fn unit_name(&self) -> &str {
        &self.unit_name
    }

    pub fn colliding_slots(&self) -> &[CollidingSlot] {
        &self.colliding_slots
    }
}
