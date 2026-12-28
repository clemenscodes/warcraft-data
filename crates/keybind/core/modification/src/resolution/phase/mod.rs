use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::{CatalogGrids, GridRole};
use keybind_core_conflict::graph::ConflictGraph;
use keybind_core_conflict::graph::node::NodeIdentity;
use keybind_core_conflict::plan::{CascadePlan, PlannedMove, UnresolvedSlot};
use keybind_core_conflict::queue::{AssignmentQueue, QueueScope};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::ButtonRole;
use keybind_core_slot::SlotIdentity;

const ROUND_LIMIT: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CascadePhase {
    custom_keys: CustomKeys,
    net_moves: BTreeMap<NodeIdentity, PlannedMove>,
    unresolved_slots: Vec<UnresolvedSlot>,
}

impl Layer for CascadePhase {
    type Layer = DomainLayer;
}

impl ValueObject for CascadePhase {}

impl CascadePhase {
    pub(crate) fn settle_scope(
        self,
        catalog: &Catalog,
        grids: &CatalogGrids,
        scope: QueueScope,
    ) -> Self {
        let mut phase = self;
        for _ in 0..ROUND_LIMIT {
            let graph = ConflictGraph::from((catalog, grids, &phase.custom_keys));
            let queue = AssignmentQueue::from((graph, scope));
            let plan = CascadePlan::from(&queue);
            phase.unresolved_slots = plan.unresolved_slots().to_vec();
            if plan.moves().is_empty() {
                break;
            }
            phase = plan.moves().iter().cloned().fold(phase, Self::add_move);
        }
        phase
    }

    fn add_move(self, planned_move: PlannedMove) -> Self {
        let Self {
            custom_keys,
            mut net_moves,
            unresolved_slots,
        } = self;
        let custom_keys = relocate_slot(custom_keys, &planned_move);
        let node_identity = planned_move.node_identity();
        let net_move = match net_moves.remove(&node_identity) {
            Some(former_move) => former_move.append_move(planned_move),
            None => planned_move,
        };
        net_moves.insert(node_identity, net_move);
        Self {
            custom_keys,
            net_moves,
            unresolved_slots,
        }
    }
}

impl From<CustomKeys> for CascadePhase {
    fn from(custom_keys: CustomKeys) -> Self {
        Self {
            custom_keys,
            ..Self::default()
        }
    }
}

impl From<CascadePhase> for CascadePlan {
    fn from(phase: CascadePhase) -> Self {
        let net_moves = phase.net_moves.into_values();
        let mut moves = Vec::from_iter(
            net_moves.filter(|planned_move| planned_move.source() != planned_move.target()),
        );
        moves.sort_by_key(|planned_move| {
            let node_identity = planned_move.node_identity();
            let role_rank = rank_role(node_identity.grid_role());
            (node_identity.slot_identity(), role_rank)
        });
        Self::from((moves, phase.unresolved_slots))
    }
}

fn rank_role(grid_role: GridRole) -> usize {
    match grid_role {
        GridRole::MainCommand => 0,
        GridRole::HeroSkillTree => 1,
        GridRole::BuildMenu => 2,
        GridRole::UprootedForm => 3,
    }
}

pub(crate) fn relocate_slot(custom_keys: CustomKeys, planned_move: &PlannedMove) -> CustomKeys {
    let position = Some(planned_move.target());
    let node_identity = planned_move.node_identity();
    match node_identity.slot_identity() {
        SlotIdentity::Ability { ability_identity } => {
            custom_keys.change_ability(ability_identity, |ability_binding| {
                if node_identity.grid_role().is_research() {
                    return ability_binding.change_button(ButtonRole::ResearchButton, |button| {
                        button.set_position(position)
                    });
                }
                let on_button = ability_binding.select_button(ButtonRole::OnButton);
                let on_position = on_button.maybe_position();
                ability_binding
                    .change_button(ButtonRole::OnButton, |button| button.set_position(position))
                    .change_button(ButtonRole::OffButton, |button| {
                        if button.maybe_position().is_some()
                            && button.maybe_position() == on_position
                        {
                            button.set_position(position)
                        } else {
                            button
                        }
                    })
            })
        }
        SlotIdentity::OffState { ability_identity } => {
            custom_keys.change_ability(ability_identity, |ability_binding| {
                ability_binding.change_button(ButtonRole::OffButton, |button| {
                    button.set_position(position)
                })
            })
        }
        SlotIdentity::Command { command_identity } => {
            custom_keys.change_command(command_identity, |command_binding| {
                command_binding
                    .set_position(position)
                    .set_off_position(position)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::custom_keys_factory;
    use alloc::string::ToString;
    use fixture::planned_move_factory;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory, off_state_factory};

    mod fixture {
        use crate::position::tests::fixture::coordinate_factory;
        use keybind_core_command_card::GridRole;
        use keybind_core_conflict::graph::ConflictGraph;
        use keybind_core_conflict::graph::card::CarrierSlot;
        use keybind_core_conflict::graph::node::NodeIdentity;
        use keybind_core_conflict::plan::{MoveReason, PlannedMove};
        use keybind_core_identity::ObjectIdentity;
        use keybind_core_slot::SlotIdentity;

        pub(super) fn planned_move_factory(
            slot_identity: SlotIdentity,
            grid_role: GridRole,
            [source, target]: [&str; 2],
        ) -> PlannedMove {
            let source = coordinate_factory(source);
            let carrier_slot = CarrierSlot {
                node_identity: NodeIdentity::from((slot_identity, grid_role)),
                carrier: ObjectIdentity::new("hpea"),
                coordinate: source,
                ability_rank: None,
            };
            let graph = ConflictGraph::from_iter([carrier_slot]);
            let reason = MoveReason::GapPull { source };
            PlannedMove::from((graph.node(0), coordinate_factory(target), reason))
        }
    }

    #[test]
    fn two_moves_of_a_slot_are_a_single_move_and_a_return_is_none() {
        let slot_identities = [ability_factory("AHhb"), ability_factory("AHds")];
        let planned_moves = [
            (slot_identities[0], ["0,0", "1,0"]),
            (slot_identities[1], ["0,1", "1,1"]),
            (slot_identities[0], ["1,0", "0,0"]),
            (slot_identities[1], ["1,1", "2,1"]),
        ];
        let planned_moves = planned_moves.map(|(slot_identity, coordinates)| {
            planned_move_factory(slot_identity, GridRole::MainCommand, coordinates)
        });

        let phase = planned_moves
            .into_iter()
            .fold(CascadePhase::default(), CascadePhase::add_move);

        let plan = CascadePlan::from(phase);
        let planned_move = &plan.moves()[0];
        assert_eq!(plan.moves().len(), 1);
        assert_eq!(
            planned_move.node_identity().slot_identity(),
            slot_identities[1]
        );
        assert_eq!(planned_move.source().to_string(), "0,1");
        assert_eq!(planned_move.target().to_string(), "2,1");
    }

    #[test]
    fn the_moves_of_a_plan_are_in_the_order_of_the_slots_and_their_grids() {
        let grid_roles = [
            GridRole::UprootedForm,
            GridRole::BuildMenu,
            GridRole::HeroSkillTree,
            GridRole::MainCommand,
        ];
        let planned_moves = grid_roles.map(|grid_role| {
            planned_move_factory(ability_factory("AHhb"), grid_role, ["0,0", "1,0"])
        });

        let phase = planned_moves
            .into_iter()
            .fold(CascadePhase::default(), CascadePhase::add_move);

        let plan = CascadePlan::from(phase);
        let grid_roles = plan
            .moves()
            .iter()
            .map(|planned_move| planned_move.node_identity().grid_role());
        let expectation = [
            GridRole::MainCommand,
            GridRole::HeroSkillTree,
            GridRole::BuildMenu,
            GridRole::UprootedForm,
        ];
        assert_eq!(Vec::from_iter(grid_roles), expectation);
    }

    #[test]
    fn an_off_state_and_a_command_move_alone() {
        let text = "[AHds]\nButtonpos=0,0\nUnbuttonpos=1,0\n\n[CmdStop]\nButtonpos=1,0\n\n";
        let planned_moves = [
            planned_move_factory(
                off_state_factory("AHds"),
                GridRole::MainCommand,
                ["1,0", "2,0"],
            ),
            planned_move_factory(
                command_factory("CmdStop"),
                GridRole::MainCommand,
                ["1,0", "3,0"],
            ),
        ];

        let custom_keys = planned_moves
            .iter()
            .fold(custom_keys_factory(text), relocate_slot);

        let expectation = "\
[AHds]
Buttonpos=0,0
Unbuttonpos=2,0

[CmdStop]
Buttonpos=3,0
Unbuttonpos=3,0

";
        assert_eq!(custom_keys.to_string(), expectation);
    }
}
