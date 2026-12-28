#[cfg(test)]
mod tests {
    use crate::game_template::tests::fixture::{custom_keys_factory, game_factory};
    use keybind_application::collision::cross_unit_report::CrossUnitCollisionReport;
    use keybind_application::collision::unit_report::UnitCollisionReport;
    use keybind_application::command_card::GridRole;
    use keybind_application::identity::ObjectIdentity;
    use keybind_application::layout::GridLayout;

    const CROSS_UNIT_COLLISION_REPORT: &str = include_str!(
        "../../../tests/assets/fixtures/default/cross_unit_collisions.txt"
    );
    const UNIT_COLLISION_REPORT: &str = include_str!(
        "../../../tests/assets/fixtures/default/unit_collisions.txt"
    );

    #[test]
    fn the_default_keys_collide_across_units_as_the_fixture_states() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");

        let report = CrossUnitCollisionReport::from((
            &game.catalog,
            &game.catalog_grids,
            &custom_keys,
        ));

        assert_eq!(report.to_string(), CROSS_UNIT_COLLISION_REPORT);
    }

    #[test]
    fn two_groups_of_a_cell_share_no_unit_and_every_group_has_a_shared_slot() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");

        let report = CrossUnitCollisionReport::from((
            &game.catalog,
            &game.catalog_grids,
            &custom_keys,
        ));

        let position_groups = report.position_groups();
        let counterpart_groups = position_groups
            .iter()
            .enumerate()
            .flat_map(|(index, group)| {
                let counterparts = position_groups.iter().skip(index + 1);
                counterparts.map(move |counterpart| (group, counterpart))
            });
        let group_counterparts: Vec<_> = counterpart_groups
            .filter(|(group, counterpart)| {
                group.coordinate() == counterpart.coordinate()
                    && group.grid_role() == counterpart.grid_role()
            })
            .collect();
        let has_collision = group_counterparts.iter().any(|(group, counterpart)| {
            group.affected_units().iter().any(|unit| {
                let mut units = counterpart.affected_units().iter();
                units.any(|candidate| candidate.unit_identity() == unit.unit_identity())
            })
        });
        assert!(!group_counterparts.is_empty());
        assert!(!has_collision);
        assert!(
            position_groups
                .iter()
                .all(|group| !group.shared_slots().is_empty())
        );
    }

    #[test]
    fn the_default_keys_collide_within_units_as_the_fixture_states() {
        let game = game_factory();
        let custom_keys = custom_keys_factory(&game, "");
        let grid_layout = GridLayout::default();

        let report = UnitCollisionReport::from((
            &game.catalog,
            &game.catalog_grids,
            &custom_keys,
            &grid_layout,
        ));

        let unit_report = report.select_unit(ObjectIdentity::new("Hpal"));
        assert_eq!(report.to_string(), UNIT_COLLISION_REPORT);
        assert!(!unit_report.has_collision());
    }

    #[test]
    fn an_ability_without_a_position_on_the_command_card_never_collides_with_a_command() {
        let game = game_factory();
        let text = "[ANia]\nButtonpos=2,0\nHotkey=E\nResearchhotkey=C\nUnbuttonpos=2,0\nUnhotkey=E\n\
            [ANic]\nHotkey=C\nResearchbuttonpos=2,0\nResearchhotkey=E\n\
            [CmdPatrol]\nButtonpos=2,2\nHotkey=C\nUnbuttonpos=2,2\n";
        let custom_keys = custom_keys_factory(&game, text);
        let grid_layout = GridLayout::default();

        let report = UnitCollisionReport::from((
            &game.catalog,
            &game.catalog_grids,
            &custom_keys,
            &grid_layout,
        ));

        let unit_report = report.select_unit(ObjectIdentity::new("Nfir"));
        let collisions = unit_report.units().iter();
        let mut collisions = collisions.flat_map(|unit| unit.hotkey_collisions());
        let coordinate = "2,2".parse().unwrap();
        assert!(!collisions.any(|collision| {
            collision.grid_role() == GridRole::MainCommand && collision.coordinate() == coordinate
        }));
    }
}
