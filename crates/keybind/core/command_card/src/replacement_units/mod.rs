use alloc::collections::BTreeMap;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_grid::Coordinate;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ReplacementUnits {
    units: BTreeMap<ObjectIdentity, ObjectIdentity>,
}

impl Layer for ReplacementUnits {
    type Layer = DomainLayer;
}

impl ReadModel for ReplacementUnits {}

impl From<(&Catalog, ObjectIdentity)> for ReplacementUnits {
    fn from((catalog, structure): (&Catalog, ObjectIdentity)) -> Self {
        let mut cell_units: BTreeMap<Coordinate, ObjectIdentity> = BTreeMap::new();
        let mut units = BTreeMap::new();
        let trained_units = catalog
            .maybe_unit(structure)
            .into_iter()
            .flat_map(|definition| definition.trained_units());
        for trained_unit in trained_units {
            let coordinate = catalog
                .maybe_object(*trained_unit)
                .filter(|object| object.has_visible_icon())
                .and_then(|object| object.maybe_default_button_position());
            let Some(coordinate) = coordinate else {
                continue;
            };
            let cell_unit = *cell_units.entry(coordinate).or_insert(*trained_unit);
            if catalog.is_unit_swap(cell_unit, *trained_unit) {
                units.entry(cell_unit).or_insert(*trained_unit);
            }
        }
        Self { units }
    }
}

impl ReplacementUnits {
    pub fn maybe_replacement_unit(&self, trained_unit: ObjectIdentity) -> Option<ObjectIdentity> {
        self.units.get(&trained_unit).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog_grids::tests::fixture::structure_catalog_factory;

    #[test]
    fn a_trained_unit_has_the_unit_that_replaces_it() {
        let catalog = structure_catalog_factory();
        let structure = ObjectIdentity::new("obar");

        let replacement_units = ReplacementUnits::from((&catalog, structure));

        let trained_units = ["ohun", "ogru", "otbk"].map(ObjectIdentity::new);
        let replacement_units = trained_units
            .map(|trained_unit| replacement_units.maybe_replacement_unit(trained_unit));
        let replacement_unit = ObjectIdentity::new("otbk");
        assert_eq!(replacement_units, [Some(replacement_unit), None, None]);
    }

    #[test]
    fn an_unknown_structure_and_a_structure_without_known_units_have_no_replacement() {
        let catalog = structure_catalog_factory();
        let structures = ["zzzz", "AHhb", "halt"].map(ObjectIdentity::new);

        let unit_groups = structures.map(|structure| ReplacementUnits::from((&catalog, structure)));

        assert_eq!(unit_groups, [(); 3].map(|()| ReplacementUnits::default()));
    }
}
