#[cfg(test)]
mod tests {
    use crate::game_template::tests::fixture::{custom_keys_factory, game_factory};
    use keybind_application::command_card::GridRole;
    use keybind_application::conflict::graph::ConflictGraph;
    use keybind_application::conflict::plan::PlanReport;
    use keybind_application::conflict::queue::{AssignmentQueue, QueueScope};
    use keybind_application::coordinate::Coordinate;
    use keybind_application::custom_keys::CustomKeys;
    use keybind_application::hotkey::{AbilityIdentity, ButtonRole};
    use keybind_application::identity::ObjectIdentity;
    use keybind_application::layout::GridLayout;
    use keybind_application::modification::export::KeysExport;
    use keybind_application::modification::layout::LayoutAssignment;
    use keybind_application::modification::resolution::ConflictResolution;
    use keybind_application::slot::CardContext;

    const PLAN: &str = include_str!("../../../tests/assets/fixtures/default/plan.txt");
    const RESOLUTION_TEXT: &str = include_str!(
        "../../../tests/assets/fixtures/default/resolved_keys.txt"
    );

    const COMMAND_POSITIONS: &str = include_str!(
        "../../../tests/assets/fixtures/default/command_positions.txt"
    );

    mod helper {
        use super::*;
        use crate::game_template::tests::fixture::Game;
        use keybind_application::game::record::object::definition::DefinitionRecord;
        use keybind_application::game::record::object::definition::upgrade::UpgradeRecord;

        pub(super) fn maybe_upgrade_record(
            game: &Game,
            object_identity: ObjectIdentity,
        ) -> Option<UpgradeRecord> {
            let mut objects = game.game_record.objects.iter();
            let object = objects.find(|object| object.identity == object_identity);
            object.and_then(|object| match &object.definition {
                DefinitionRecord::Upgrade { upgrade } => Some(*upgrade),
                DefinitionRecord::Unit { .. }
                | DefinitionRecord::Ability { .. }
                | DefinitionRecord::Item
                | DefinitionRecord::Command { .. } => None,
            })
        }

        pub(super) fn resolve_conflicts(
            game: &Game,
            custom_keys: CustomKeys,
        ) -> ConflictResolution {
            ConflictResolution::from((&game.catalog, &game.catalog_grids, custom_keys))
        }

        pub(super) fn maybe_button_position(
            custom_keys: &CustomKeys,
            ability: &'static str,
            button_role: ButtonRole,
        ) -> Option<Coordinate> {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(ability));
            let ability_binding = custom_keys.maybe_ability_binding(ability_identity);
            ability_binding.and_then(|ability_binding| {
                let button = ability_binding.select_button(button_role);
                button.maybe_position()
            })
        }
    }

    #[test]
    fn the_resolution_of_the_default_keys_is_the_text_of_the_fixture() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");

        let resolution = helper::resolve_conflicts(&game, custom_keys);

        let plan_report = PlanReport::from((&game.catalog, resolution.plan()));
        let off_position = helper::maybe_button_position(
            resolution.custom_keys(),
            "AChv",
            ButtonRole::OffButton,
        );
        assert_eq!(resolution.custom_keys().to_string(), RESOLUTION_TEXT);
        assert_eq!(plan_report.to_string(), PLAN);
        assert_eq!(off_position, None);
    }

    #[test]
    fn a_resolution_of_resolved_keys_moves_no_slot() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");
        let resolution = helper::resolve_conflicts(&game, custom_keys);

        let next_resolution = helper::resolve_conflicts(&game, resolution.custom_keys().clone());

        assert!(next_resolution.plan().moves().is_empty());
        assert_eq!(next_resolution.custom_keys(), resolution.custom_keys());
    }

    #[test]
    fn a_resolution_writes_the_target_of_every_move() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");

        let resolution = helper::resolve_conflicts(&game, custom_keys);

        let mut moves = resolution.plan().moves().iter();
        assert!(moves.all(|planned_move| {
            let node_identity = planned_move.node_identity();
            let card_context = CardContext::from(node_identity.grid_role());
            let position = resolution
                .custom_keys()
                .maybe_position(node_identity.slot_identity(), card_context);
            position == Some(planned_move.target())
        }));
    }

    #[test]
    fn a_resolution_moves_the_off_state_with_its_ability() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");
        let source = helper::maybe_button_position(&custom_keys, "ACsw", ButtonRole::OnButton);

        let resolution = helper::resolve_conflicts(&game, custom_keys);

        let targets = [ButtonRole::OnButton, ButtonRole::OffButton].map(|button_role| {
            helper::maybe_button_position(resolution.custom_keys(), "ACsw", button_role)
        });
        assert_eq!(source, "0,2".parse().ok());
        assert_ne!(targets[0], source);
        assert_eq!(targets[0], targets[1]);
    }

    #[test]
    fn a_resolution_leaves_no_collision_within_a_unit() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");
        let resolution = helper::resolve_conflicts(&game, custom_keys);

        let graph = ConflictGraph::from((
            &game.catalog,
            &game.catalog_grids,
            resolution.custom_keys(),
        ));

        let queue = AssignmentQueue::from((graph, QueueScope::AllSlots));
        let collisions = queue.graph().select_collisions();
        let mut collisions = collisions.filter(|collision| {
            !queue.has_unresolved_slot(collision.first_index())
                && !queue.has_unresolved_slot(collision.second_index())
        });
        assert!(collisions.next().is_none());
    }

    #[test]
    fn a_text_of_normal_keys_reads_as_the_same_text() {
        let game = game_factory();
        let texts = [
            "",
            "[ACad]\nHotkey=Q\nButtonpos=0,0\n",
            "[CmdBuildHuman]\nHotkey=Q\nButtonpos=3,1\n",
        ];

        let normal_keys = texts.map(|text| custom_keys_factory(&game, text));

        let normal_texts = normal_keys.each_ref().map(CustomKeys::to_string);
        let import_texts = normal_texts
            .each_ref()
            .map(|text| CustomKeys::from((&game.catalog, text.as_str())).to_string());
        let next_texts = normal_keys
            .map(|custom_keys| game.normal_form.normalize_keys(&game.catalog, custom_keys))
            .map(|custom_keys| custom_keys.to_string());
        let resolution_keys = CustomKeys::from((&game.catalog, RESOLUTION_TEXT));
        assert_eq!(import_texts, normal_texts);
        assert_eq!(next_texts, normal_texts);
        assert_eq!(resolution_keys.to_string(), RESOLUTION_TEXT);
        assert!(normal_texts[2].contains("[AHbu]"));
    }

    #[test]
    fn the_build_command_of_every_race_positions_its_ability() {
        let game = game_factory();
        let text = "[CmdBuildOrc]\nButtonpos=2,1\n[CmdBuildUndead]\nButtonpos=2,1\n\
            [CmdBuildNightElf]\nButtonpos=2,1\n";

        let custom_keys = custom_keys_factory(&game, text);

        let positions = ["AObu", "AUbu", "AEbu"].map(|ability| {
            helper::maybe_button_position(&custom_keys, ability, ButtonRole::OnButton)
        });
        assert_eq!(positions, ["2,1".parse().ok(); 3]);
    }

    #[test]
    fn a_layout_leaves_a_hotkey_for_every_level_of_an_upgrade() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "[Rume]\nHotkey=Q\nButtonpos=0,0\n");
        let resolution = helper::resolve_conflicts(&game, custom_keys);
        let layout_assignment = LayoutAssignment::from(GridLayout::default());

        let layout_change = layout_assignment
            .change_keys(&game.catalog, resolution.custom_keys().clone());

        let ability_entries = layout_change.custom_keys().ability_entries();
        let level_counts: Vec<_> = ability_entries
            .filter_map(|ability_entry| {
                let object_identity = ability_entry.ability_identity().object_identity();
                let upgrade_record = helper::maybe_upgrade_record(&game, object_identity);
                let button = ability_entry
                    .ability_binding()
                    .select_button(ButtonRole::OnButton);
                let hotkey = button.maybe_hotkey();
                let token_count = hotkey.map(|hotkey| hotkey.to_string().split(',').count());
                upgrade_record
                    .map(|upgrade| upgrade.maximum_level)
                    .zip(token_count)
            })
            .filter(|(maximum_level, _)| *maximum_level > 1)
            .collect();
        assert!(level_counts.len() > 9);
        assert!(level_counts.iter().all(|(level, tokens)| level == tokens));
    }

    #[test]
    fn an_export_over_the_default_template_contains_its_sections_with_their_positions() {
        let game = game_factory();
        let custom_keys = CustomKeys::default();
        let default_text = include_str!("../../../assets/game/default.txt");

        let keys_export = KeysExport::from((&game.catalog, custom_keys, default_text));

        let text = keys_export.to_string();
        let section = text
            .split("[Ahrl]")
            .nth(1)
            .and_then(|text| text.split('[').next());
        let sections = ["[Hpal]", "[CmdAttack]", "[CmdMove]"];
        assert!(sections.iter().all(|section| text.contains(section)));
        assert!(section.is_some_and(|section| section.contains("Buttonpos=")));
    }

    #[test]
    fn the_resolution_of_moved_commands_leaves_no_collision_and_every_command_in_a_cell() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, COMMAND_POSITIONS);

        let resolution = helper::resolve_conflicts(&game, custom_keys);

        let graph = ConflictGraph::from((
            &game.catalog,
            &game.catalog_grids,
            resolution.custom_keys(),
        ));
        let unresolved_slots = resolution.plan().unresolved_slots().iter();
        let mut unresolved_slots = unresolved_slots.map(|slot| slot.node_identity());
        assert_eq!(graph.select_collisions().count(), 0);
        assert!(!unresolved_slots.any(|node_identity| {
            node_identity.grid_role() == GridRole::MainCommand
                && node_identity.slot_identity().text() == "CmdBuild"
        }));
    }
}
