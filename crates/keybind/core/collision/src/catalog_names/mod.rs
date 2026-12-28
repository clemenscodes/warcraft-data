use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::SlotName;
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::SlotIdentity;

#[derive(Clone, Debug, PartialEq, Copy)]
pub(crate) struct CatalogNames<'catalog> {
    catalog: &'catalog Catalog,
}

impl Layer for CatalogNames<'_> {
    type Layer = DomainLayer;
}

impl ReadModel for CatalogNames<'_> {}

impl<'catalog> From<&'catalog Catalog> for CatalogNames<'catalog> {
    fn from(catalog: &'catalog Catalog) -> Self {
        Self { catalog }
    }
}

impl<'catalog> CatalogNames<'catalog> {
    pub(crate) fn maybe_unit_name(&self, unit_identity: ObjectIdentity) -> Option<&'catalog str> {
        self.catalog
            .maybe_object(unit_identity)
            .and_then(|object| object.names().first())
            .map(String::as_str)
            .filter(|unit_name| !unit_name.is_empty())
    }

    pub(crate) fn resolve_slot_name(&self, slot_identity: SlotIdentity) -> SlotName {
        SlotName::from((self.catalog, slot_identity))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use keybind_core_catalog::tests::fixture::catalog_factory;

    pub(crate) mod fixture {
        use super::ObjectIdentity;
        use alloc::format;
        use alloc::string::String;
        use alloc::vec;
        use keybind_core_object::{Object, ObjectBlueprint, ObjectDefinition};

        pub(crate) fn object_factory(
            (text, object_name): (&'static str, &str),
            definition: ObjectDefinition,
        ) -> Object {
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                names: vec![String::from(object_name)],
                icons: vec![format!("commandbuttons/btn{text}.blp")],
                definition,
                ..ObjectBlueprint::default()
            })
        }
    }

    #[test]
    fn only_a_unit_of_the_catalog_has_a_name() {
        let catalog = catalog_factory();
        let catalog_names = CatalogNames::from(&catalog);
        let identities = ["Hpal", "zzzz"].map(ObjectIdentity::new);

        let unit_names = identities.map(|identity| catalog_names.maybe_unit_name(identity));

        assert_eq!(unit_names, [Some("Paladin"), None]);
    }
}
