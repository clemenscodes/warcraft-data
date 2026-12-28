use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum GroupCause {
    Fight,
    GapPull { source: Coordinate },
    Spill { source: Coordinate },
}

impl Layer for GroupCause {
    type Layer = DomainLayer;
}

impl ValueObject for GroupCause {}

impl fmt::Display for GroupCause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Fight => "fight",
            Self::GapPull { .. } => "gap-pull",
            Self::Spill { .. } => "spill",
        };
        formatter.write_str(text)
    }
}
