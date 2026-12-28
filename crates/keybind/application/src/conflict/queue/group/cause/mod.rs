use crate::coordinate::Coordinate;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum GroupCause {
    Fight,
    GapPull { source: Coordinate },
    Spill { source: Coordinate },
}

impl Layer for GroupCause {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_conflict::queue::group::GroupCause> for GroupCause {
    fn from(group_cause: keybind_core_conflict::queue::group::GroupCause) -> Self {
        match group_cause {
            keybind_core_conflict::queue::group::GroupCause::Fight => Self::Fight,
            keybind_core_conflict::queue::group::GroupCause::GapPull { source } => {
                let source = Coordinate::from(source);
                Self::GapPull { source }
            }
            keybind_core_conflict::queue::group::GroupCause::Spill { source } => {
                let source = Coordinate::from(source);
                Self::Spill { source }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pull_and_a_spill_name_the_source_of_the_anchor() {
        let source = keybind_core_grid::Coordinate::default();
        let core_causes = [
            keybind_core_conflict::queue::group::GroupCause::Fight,
            keybind_core_conflict::queue::group::GroupCause::GapPull { source },
            keybind_core_conflict::queue::group::GroupCause::Spill { source },
        ];

        let group_causes = core_causes.map(GroupCause::from);

        let source = Coordinate::default();
        let expectation = [
            GroupCause::Fight,
            GroupCause::GapPull { source },
            GroupCause::Spill { source },
        ];
        assert_eq!(group_causes, expectation);
    }
}
