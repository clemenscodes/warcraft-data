use crate::catalog::Catalog;
use crate::grid::drop::{DropDecision, DropQuery};
use crate::grid::{Grid, GridQuery};
use crate::slot::detail::{SlotDetail, SlotDetailQuery};
use crate::system_hotkey::{SystemHotkeyOverview, SystemHotkeyQuery};
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Editor {
    catalog: Catalog,
}

impl Layer for Editor {
    type Layer = ApplicationLayer;
}

impl ApplicationService for Editor {}

impl From<Catalog> for Editor {
    fn from(catalog: Catalog) -> Self {
        Self { catalog }
    }
}

impl SynchronousQueryHandler<GridQuery<'_>> for Editor {
    fn resolve_query(&self, query: GridQuery<'_>) -> Grid {
        Grid::from((&self.catalog, query))
    }
}

impl SynchronousQueryHandler<DropQuery<'_>> for Editor {
    fn resolve_query(&self, query: DropQuery<'_>) -> DropDecision {
        DropDecision::from((&self.catalog, query))
    }
}

impl SynchronousQueryHandler<SlotDetailQuery<'_>> for Editor {
    fn resolve_query(&self, query: SlotDetailQuery<'_>) -> SlotDetail {
        SlotDetail::from((&self.catalog, query))
    }
}

impl SynchronousQueryHandler<SystemHotkeyQuery<'_>> for Editor {
    fn resolve_query(&self, query: SystemHotkeyQuery<'_>) -> SystemHotkeyOverview {
        SystemHotkeyOverview::from((&self.catalog, query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::grid::GridBehavior;
    use crate::grid::query::tests::fixture::{coordinate_factory, custom_keys_factory};
    use crate::layout::GridLayout;
    use crate::slot::identity::tests::fixture::ability_factory;

    #[test]
    fn an_editor_resolves_every_query_against_its_catalog() {
        let catalog = catalog_factory();
        let editor = Editor::from(catalog.clone());
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=T\nButtonpos=0,2\n");
        let slot_identities = [ability_factory("AHhb")];
        let grid_query = GridQuery::from((
            &custom_keys,
            &slot_identities[..],
            GridLayout::default(),
        ));
        let drop_query = DropQuery::from((
            &custom_keys,
            &slot_identities[..],
            GridBehavior::CommandCard,
            coordinate_factory("0,2"),
            coordinate_factory("1,1"),
        ));
        let detail_query = SlotDetailQuery::from((&custom_keys, slot_identities[0]));
        let hotkey_query = SystemHotkeyQuery::from(&custom_keys);

        let grid = editor.resolve_query(grid_query.clone());

        assert_eq!(grid, Grid::from((&catalog, grid_query)));
        assert_eq!(editor.resolve_query(drop_query), DropDecision::Permission);
        assert_eq!(
            editor.resolve_query(detail_query),
            SlotDetail::from((&catalog, detail_query))
        );
        assert_eq!(
            editor.resolve_query(hotkey_query),
            SystemHotkeyOverview::from((&catalog, hotkey_query))
        );
    }
}
