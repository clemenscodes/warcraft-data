use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use keybind_core_slot::SlotIdentity;
use warcraft_core_grid::Coordinate;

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
