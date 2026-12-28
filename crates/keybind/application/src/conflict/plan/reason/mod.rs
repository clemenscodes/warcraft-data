use crate::conflict::graph::Carriers;
use crate::coordinate::Coordinate;
use crate::slot::SlotIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MoveReason {
    Fight {
        anchor: SlotIdentity,
        carriers: Carriers,
    },
    Spill {
        source: Coordinate,
    },
    Swap {
        counterpart: SlotIdentity,
    },
    GapPull {
        source: Coordinate,
    },
}

impl Layer for MoveReason {
    type Layer = ApplicationLayer;
}

impl From<&keybind_core_conflict::plan::MoveReason> for MoveReason {
    fn from(move_reason: &keybind_core_conflict::plan::MoveReason) -> Self {
        match move_reason {
            keybind_core_conflict::plan::MoveReason::Fight { anchor, carriers } => Self::Fight {
                anchor: SlotIdentity::from(*anchor),
                carriers: Carriers::from(carriers),
            },
            keybind_core_conflict::plan::MoveReason::Spill { source } => Self::Spill {
                source: Coordinate::from(*source),
            },
            keybind_core_conflict::plan::MoveReason::Swap { counterpart } => Self::Swap {
                counterpart: SlotIdentity::from(*counterpart),
            },
            keybind_core_conflict::plan::MoveReason::GapPull { source } => Self::GapPull {
                source: Coordinate::from(*source),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slot::identity::tests::fixture::ability_factory;

    #[test]
    fn a_spill_a_swap_and_a_pull_name_what_they_are_caused_by() {
        let source = keybind_core_grid::Coordinate::default();
        let counterpart = ability_factory("AHhb");
        let core_counterpart = keybind_core_slot::SlotIdentity::from(counterpart);
        let core_reasons = [
            keybind_core_conflict::plan::MoveReason::Spill { source },
            keybind_core_conflict::plan::MoveReason::Swap {
                counterpart: core_counterpart,
            },
            keybind_core_conflict::plan::MoveReason::GapPull { source },
        ];

        let move_reasons = core_reasons.each_ref().map(MoveReason::from);

        let source = Coordinate::default();
        let expectation = [
            MoveReason::Spill { source },
            MoveReason::Swap { counterpart },
            MoveReason::GapPull { source },
        ];
        assert_eq!(move_reasons, expectation);
    }
}
