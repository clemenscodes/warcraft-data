use crate::unit_grids::UnitGrids;
use alloc::sync::Arc;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CatalogGrids {
    units: Arc<[UnitGrids]>,
}

impl Layer for CatalogGrids {
    type Layer = DomainLayer;
}

impl ReadModel for CatalogGrids {}

impl From<&Catalog> for CatalogGrids {
    fn from(catalog: &Catalog) -> Self {
        let units = catalog
            .unit_identities()
            .iter()
            .map(|unit_identity| UnitGrids::from((catalog, *unit_identity)))
            .collect();
        Self { units }
    }
}

impl CatalogGrids {
    pub fn units(&self) -> &[UnitGrids] {
        &self.units
    }

    pub fn maybe_unit(&self, unit_identity: ObjectIdentity) -> Option<&UnitGrids> {
        let index = self
            .units
            .partition_point(|unit_grids| unit_grids.unit_identity() < unit_identity);
        self.units
            .get(index)
            .filter(|unit_grids| unit_grids.unit_identity() == unit_identity)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::vec::Vec;
    use keybind_core_catalog::tests::fixture::catalog_factory;

    pub(crate) mod fixture {
        use alloc::format;
        use alloc::string::String;
        use alloc::vec;
        use alloc::vec::Vec;
        use keybind_core_ability::{
            AbilityBlueprint, AbilityDefinition, OffState, OffStateBlueprint,
        };
        use keybind_core_catalog::tests::fixture::catalog_factory;
        use keybind_core_catalog::{Catalog, CatalogBlueprint};
        use keybind_core_grid::{Column, Coordinate, Row};
        use keybind_core_identity::ObjectIdentity;
        use keybind_core_object::{
            Object, ObjectBlueprint, ObjectDefinition, ObjectText, ObjectTextBlueprint,
        };
        use keybind_core_unit::{UnitBlueprint, UnitDefinition, UnitKind};

        pub(crate) fn coordinate_factory(column_index: u8, row_index: u8) -> Coordinate {
            let column = Column::try_from(column_index).unwrap();
            let row = Row::try_from(row_index).unwrap();
            Coordinate::from((column, row))
        }

        pub(crate) fn unit_factory(
            (text, coordinate): (&'static str, Option<Coordinate>),
            blueprint: UnitBlueprint,
        ) -> Object {
            let unit = UnitDefinition::from(blueprint);
            object_factory((text, coordinate), ObjectDefinition::from(unit))
        }

        pub(crate) fn ability_factory(
            (text, coordinate): (&'static str, Option<Coordinate>),
            off_position: Option<Coordinate>,
        ) -> Object {
            let off_state = OffState::from(OffStateBlueprint {
                button_position: off_position,
                ..OffStateBlueprint::default()
            });
            let ability = AbilityDefinition::from(AbilityBlueprint {
                maximum_level: 1,
                off_state,
                ..AbilityBlueprint::default()
            });
            object_factory((text, coordinate), ObjectDefinition::from(ability))
        }

        pub(crate) fn object_catalog_factory(objects: Vec<Object>) -> Catalog {
            let catalog = catalog_factory();
            Catalog::from(CatalogBlueprint {
                objects: [catalog.objects(), &objects].concat(),
                unit_swaps: catalog.unit_swaps().to_vec(),
                ..CatalogBlueprint::default()
            })
        }

        pub(crate) fn structure_catalog_factory() -> Catalog {
            let structure = UnitBlueprint {
                kind: UnitKind::Structure,
                trained_units: ["ogru", "ohun", "otbk", "ocat"]
                    .map(ObjectIdentity::new)
                    .to_vec(),
                ..UnitBlueprint::default()
            };
            let coordinate = Some(coordinate_factory(0, 0));
            object_catalog_factory(vec![
                unit_factory(("obar", None), structure),
                unit_factory(("ogru", coordinate), UnitBlueprint::default()),
            ])
        }

        fn object_factory(
            (text, coordinate): (&'static str, Option<Coordinate>),
            definition: ObjectDefinition,
        ) -> Object {
            let object_text = ObjectText::from(ObjectTextBlueprint {
                off_tip: Some(String::from("Stop")),
                ..ObjectTextBlueprint::default()
            });
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                names: vec![String::from(text)],
                icons: vec![format!("commandbuttons/btn{text}.blp")],
                default_button_position: coordinate,
                definition,
                text: object_text,
                ..ObjectBlueprint::default()
            })
        }
    }

    #[test]
    fn every_unit_of_the_catalog_has_the_grids_of_that_unit() {
        let catalog = catalog_factory();

        let catalog_grids = CatalogGrids::from(&catalog);

        let expectation = catalog
            .unit_identities()
            .iter()
            .map(|unit_identity| UnitGrids::from((&catalog, *unit_identity)));
        assert!(!catalog_grids.units().is_empty());
        assert_eq!(catalog_grids.units(), Vec::from_iter(expectation));
    }

    #[test]
    fn an_identity_reaches_the_grids_of_its_unit_in_every_case() {
        let catalog = catalog_factory();
        let catalog_grids = CatalogGrids::from(&catalog);
        let identities = ["hpea", "HPEA", "AHhb", "zzzz"].map(ObjectIdentity::new);

        let units = identities.map(|identity| catalog_grids.maybe_unit(identity));

        let unit_grids = UnitGrids::from((&catalog, identities[0]));
        assert_eq!(units, [Some(&unit_grids), Some(&unit_grids), None, None]);
    }
}
