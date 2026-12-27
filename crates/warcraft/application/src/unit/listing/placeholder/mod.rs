use crate::unit::view::UnitView;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use warcraft_core_catalog::Catalog;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

const RALLY_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdRally");

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct PlaceholderRule<'catalog> {
    catalog: &'catalog Catalog,
}

impl Layer for PlaceholderRule<'_> {
    type Layer = ApplicationLayer;
}

impl<'catalog> From<&'catalog Catalog> for PlaceholderRule<'catalog> {
    fn from(catalog: &'catalog Catalog) -> Self {
        Self { catalog }
    }
}

impl PlaceholderRule<'_> {
    pub(super) fn has_placeholder(&self, view: UnitView<'_>) -> bool {
        self.has_no_button(view) || self.has_rally_command_alone(view)
    }

    fn has_no_button(&self, view: UnitView<'_>) -> bool {
        let identity = view.identity();
        let definition = view.definition();
        let products = [
            definition.trained_units(),
            definition.structures(),
            definition.researches(),
            definition.sold_items(),
            definition.sold_units(),
        ];
        products.iter().all(|products| products.is_empty())
            && self.catalog.maybe_ability_text(identity).is_none()
            && !self.catalog.is_sold_unit(identity)
    }

    fn has_rally_command_alone(&self, view: UnitView<'_>) -> bool {
        view.kind() == UnitKind::Structure
            && view.abilities().is_empty()
            && view.hero_abilities().is_empty()
            && self.catalog.command_card(view.identity()) == [RALLY_COMMAND]
    }
}
