use crate::catalog::Catalog;
use crate::identity::ObjectIdentity;
use crate::unit::UnitKind;
use crate::unit::view::UnitView;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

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
        let products = definition
            .trained_units()
            .chain(definition.structures())
            .chain(definition.researches())
            .chain(definition.sold_items())
            .chain(definition.sold_units());
        products.count() == 0
            && self.catalog.maybe_ability_text(identity).is_none()
            && !self.catalog.is_sold_unit(identity)
    }

    fn has_rally_command_alone(&self, view: UnitView<'_>) -> bool {
        view.kind() == UnitKind::Structure
            && view.abilities().chain(view.hero_abilities()).count() == 0
            && self
                .catalog
                .command_card(view.identity())
                .eq([RALLY_COMMAND])
    }
}
