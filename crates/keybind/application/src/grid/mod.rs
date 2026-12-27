mod behavior;
pub mod drop;
pub(crate) mod query;
mod selection;
mod tier;
pub mod tile;

pub use behavior::GridBehavior;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_layout::GridLayout;
pub use query::GridQuery;
pub use selection::SlotSelection;
use std::collections::{BTreeMap, BTreeSet};
pub use tier::TierSelection;
use tile::Tile;
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Grid {
    tiles: Vec<Tile>,
}

impl Layer for Grid {
    type Layer = ApplicationLayer;
}

impl ReadModel for Grid {}

impl From<(&Catalog, GridQuery<'_>)> for Grid {
    fn from((catalog, grid_query): (&Catalog, GridQuery<'_>)) -> Self {
        let custom_keys = grid_query.custom_keys();
        let slot_identities = grid_query.slot_identities();
        let card_context = grid_query.grid_behavior().card_context();
        let conflict_tokens = resolve_conflict_tokens(&grid_query);
        let tiles = GridLayout::coordinates().map(|coordinate| {
            let tile = Tile::from((&grid_query, coordinate));
            match custom_keys.maybe_slot(slot_identities, card_context, coordinate) {
                Some(slot_identity) => {
                    tile.insert_slot(catalog, &grid_query, &conflict_tokens, slot_identity)
                }
                None => tile,
            }
        });
        Self {
            tiles: tiles.collect(),
        }
    }
}

impl Grid {
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }
}

fn resolve_conflict_tokens(grid_query: &GridQuery<'_>) -> BTreeSet<HotkeyToken> {
    let custom_keys = grid_query.custom_keys();
    let card_context = grid_query.grid_behavior().card_context();
    let mut token_objects: BTreeMap<HotkeyToken, BTreeSet<ObjectIdentity>> = BTreeMap::new();
    for slot_identity in grid_query.slot_identities() {
        let grid_layout = grid_query.grid_layout();
        let token = custom_keys.maybe_token(*slot_identity, card_context, grid_layout);
        if let Some(token) = token {
            let object_identities = token_objects.entry(token).or_default();
            object_identities.insert(slot_identity.object_identity());
        }
    }
    let conflicts = token_objects
        .into_iter()
        .filter(|(_, object_identities)| object_identities.len() > 1);
    conflicts.map(|(token, _)| token).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::query::tests::fixture::token_factory;
    use crate::grid::query::tests::fixture::{coordinate_factory, custom_keys_factory};
    use crate::grid::tile::TileMark;
    use crate::slot::icon::IconPath;
    use keybind_core_custom_keys::CustomKeys;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory, off_state_factory};
    use keybind_core_slot::{CardContext, SlotIdentity};
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    mod fixture {
        use super::*;

        pub(super) fn grid_query_factory<'keys>(
            custom_keys: &'keys CustomKeys,
            slot_identities: &'keys [SlotIdentity],
        ) -> GridQuery<'keys> {
            GridQuery::from((custom_keys, slot_identities, GridLayout::default()))
        }
    }

    mod helper {
        use super::*;

        pub(super) fn tile_factory<'grid>(grid: &'grid Grid, text: &str) -> &'grid Tile {
            let coordinate = coordinate_factory(text);
            let mut tiles = grid.tiles().iter();
            tiles.find(|tile| tile.coordinate() == coordinate).unwrap()
        }
    }

    #[test]
    fn a_tile_has_the_hotkey_of_its_slot_and_is_draggable() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=P\nButtonpos=0,0\n");
        let slot_identities = [ability_factory("AHhb")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);

        let grid = Grid::from((&catalog, grid_query));

        let tile = helper::tile_factory(&grid, "0,0");
        assert_eq!(grid.tiles().len(), GridLayout::CELL_COUNT);
        assert_eq!(tile.maybe_slot(), Some(slot_identities[0]));
        assert_eq!(tile.name(), "Holy Light");
        assert_eq!(tile.hotkey_token(), token_factory('P'));
        assert!(tile.has_mark(TileMark::DragHandle));
        assert!(!tile.has_mark(TileMark::Selection));
        assert!(!tile.has_mark(TileMark::HotkeyConflict));
        assert!(!tile.has_command());
    }

    #[test]
    fn an_empty_tile_has_the_letter_of_the_layout_and_no_mark() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[AHhb]\nButtonpos=0,0\n");
        let slot_identities = [ability_factory("AHhb")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);

        let grid = Grid::from((&catalog, grid_query));

        let tile = helper::tile_factory(&grid, "1,0");
        assert_eq!(tile.maybe_slot(), None);
        assert_eq!(tile.name(), "");
        assert_eq!(tile.maybe_icon(), None);
        assert_eq!(tile.hotkey_token(), token_factory('W'));
        assert!(!tile.has_mark(TileMark::DragHandle));
        assert!(!tile.has_command());
    }

    #[test]
    fn a_slot_with_a_hotkey_without_a_token_has_the_letter_of_the_layout() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=F5\nButtonpos=1,0\n");
        let slot_identities = [ability_factory("AHhb")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);

        let grid = Grid::from((&catalog, grid_query));

        let tile = helper::tile_factory(&grid, "1,0");
        assert_eq!(tile.maybe_slot(), Some(slot_identities[0]));
        assert_eq!(tile.hotkey_token(), token_factory('W'));
        assert!(!tile.has_mark(TileMark::HotkeyConflict));
    }

    #[test]
    fn a_slot_the_plan_never_moves_is_draggable() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[Aro1]\nButtonpos=0,0\n");
        let slot_identities = [ability_factory("Aro1")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);

        let grid = Grid::from((&catalog, grid_query));

        let tile = helper::tile_factory(&grid, "0,0");
        assert!(slot_identities[0].has_pinned_position());
        assert!(tile.has_mark(TileMark::DragHandle));
    }

    #[test]
    fn a_restriction_leaves_the_other_slots_without_a_drag_handle() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[AHds]\nButtonpos=0,0\n[AHhb]\nButtonpos=1,0\n");
        let slot_identities = [ability_factory("AHds"), ability_factory("AHhb")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities)
            .set_draggable_slots(&slot_identities[..1]);

        let grid = Grid::from((&catalog, grid_query));

        assert!(helper::tile_factory(&grid, "0,0").has_mark(TileMark::DragHandle));
        assert!(!helper::tile_factory(&grid, "1,0").has_mark(TileMark::DragHandle));
    }

    #[test]
    fn two_objects_with_the_same_hotkey_are_in_conflict() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory(
            "[AHds]\nHotkey=F\nButtonpos=0,0\n[AHhb]\nHotkey=F\nButtonpos=1,0\n",
        );
        let slot_identities = [ability_factory("AHds"), ability_factory("AHhb")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);

        let grid = Grid::from((&catalog, grid_query));

        assert!(helper::tile_factory(&grid, "0,0").has_mark(TileMark::HotkeyConflict));
        assert!(helper::tile_factory(&grid, "1,0").has_mark(TileMark::HotkeyConflict));
    }

    #[test]
    fn the_two_states_of_an_ability_are_never_in_conflict() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory(
            "[Adef]\nHotkey=D\nUnhotkey=D\nButtonpos=0,0\nUnbuttonpos=1,0\n",
        );
        let slot_identities = [ability_factory("Adef"), off_state_factory("Adef")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);

        let grid = Grid::from((&catalog, grid_query));

        assert!(!helper::tile_factory(&grid, "0,0").has_mark(TileMark::HotkeyConflict));
        assert!(!helper::tile_factory(&grid, "1,0").has_mark(TileMark::HotkeyConflict));
    }

    #[test]
    fn a_passive_ability_has_its_badge_in_the_command_card_alone() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[AHad]\nButtonpos=0,0\nResearchbuttonpos=0,0\n");
        let slot_identities = [ability_factory("AHad")];
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities);
        let research_query = grid_query
            .clone()
            .set_grid_behavior(GridBehavior::ResearchMenu);

        let grid = Grid::from((&catalog, grid_query));

        let research_grid = Grid::from((&catalog, research_query));
        assert!(helper::tile_factory(&grid, "0,0").has_mark(TileMark::PassiveBadge));
        assert!(!helper::tile_factory(&research_grid, "0,0").has_mark(TileMark::PassiveBadge));
    }

    #[test]
    fn a_selected_command_is_marked() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[CmdStop]\nButtonpos=1,1\n");
        let slot_identities = [command_factory("CmdStop")];
        let selection = SlotSelection::from((slot_identities[0], CardContext::CommandCard));
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities)
            .set_selection(Some(selection));

        let grid = Grid::from((&catalog, grid_query));

        let tile = helper::tile_factory(&grid, "1,1");
        assert!(tile.has_command());
        assert!(tile.has_mark(TileMark::Selection));
    }

    #[test]
    fn a_tile_has_the_name_and_the_icon_of_the_selected_tier() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[Hpal]\nButtonpos=0,0\n");
        let slot_identities = [ability_factory("Hpal")];
        let object_identity = slot_identities[0].object_identity();
        let tier_selection = TierSelection::default().set_tier_index(object_identity, 0);
        let grid_query = fixture::grid_query_factory(&custom_keys, &slot_identities)
            .set_tier_selection(tier_selection);

        let grid = Grid::from((&catalog, grid_query));

        let object = catalog.maybe_object(object_identity).unwrap();
        let icon_path = IconPath::CatalogIcon {
            path: object.icons()[0].clone(),
        };
        let tile = helper::tile_factory(&grid, "0,0");
        assert_eq!(tile.name(), "Paladin");
        assert_eq!(tile.maybe_icon(), Some(&icon_path));
    }
}
