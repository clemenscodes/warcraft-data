use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct CardSlot {
    slot_identity: SlotIdentity,
    coordinate: Option<Coordinate>,
}

impl Layer for CardSlot {
    type Layer = DomainLayer;
}

impl ValueObject for CardSlot {}

impl From<(SlotIdentity, Option<Coordinate>)> for CardSlot {
    fn from((slot_identity, coordinate): (SlotIdentity, Option<Coordinate>)) -> Self {
        Self {
            slot_identity,
            coordinate,
        }
    }
}

impl CardSlot {
    pub(crate) fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub(crate) fn maybe_coordinate(&self) -> Option<Coordinate> {
        self.coordinate
    }
}
