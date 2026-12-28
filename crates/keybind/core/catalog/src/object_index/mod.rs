use crate::element_index::ElementIndex;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_ability::AbilityDefinition;
use keybind_core_identity::ObjectIdentity;
use keybind_core_object::{Object, ObjectKind};
use keybind_core_unit::UnitDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct ObjectIndex {
    element_index: ElementIndex<Object>,
}

impl Layer for ObjectIndex {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectIndex {}

impl From<Vec<Object>> for ObjectIndex {
    fn from(objects: Vec<Object>) -> Self {
        let entries = objects
            .into_iter()
            .map(|object| (*object.identity(), object));
        let identity_objects: BTreeMap<ObjectIdentity, Object> = entries.collect();
        let objects: Vec<Object> = identity_objects.into_values().collect();
        let element_index = ElementIndex::from(objects);
        Self { element_index }
    }
}

impl ObjectIndex {
    pub(crate) fn objects(&self) -> &[Object] {
        self.element_index.elements()
    }

    pub(crate) fn unit_objects(&self) -> impl Iterator<Item = (&Object, &UnitDefinition)> {
        self.objects().iter().filter_map(|object| {
            let unit = object.definition().maybe_unit()?;
            Some((object, unit))
        })
    }

    pub(crate) fn maybe_text_object(&self, text: &str) -> Option<&Object> {
        self.element_index.maybe_element(text)
    }

    pub(crate) fn maybe_object(&self, identity: ObjectIdentity) -> Option<&Object> {
        self.maybe_text_object(identity.text())
    }

    pub(crate) fn maybe_unit(&self, identity: ObjectIdentity) -> Option<&UnitDefinition> {
        let object = self.maybe_object(identity);
        object.and_then(|object| object.definition().maybe_unit())
    }

    pub(crate) fn maybe_ability(&self, identity: ObjectIdentity) -> Option<&AbilityDefinition> {
        let object = self.maybe_object(identity);
        object.and_then(|object| object.definition().maybe_ability())
    }

    pub(crate) fn maybe_command(&self, identity: ObjectIdentity) -> Option<ObjectIdentity> {
        self.maybe_object(identity)
            .filter(|object| object.kind() == ObjectKind::Command)
            .map(|object| *object.identity())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;
    use keybind_core_object::ObjectBlueprint;

    pub(crate) mod fixture {
        use super::*;
        use crate::blueprint::tests::fixture::catalog_blueprint_factory;

        pub(crate) fn object_index_factory() -> ObjectIndex {
            let blueprint = catalog_blueprint_factory();
            ObjectIndex::from(blueprint.objects)
        }
    }

    #[test]
    fn the_objects_are_in_the_order_of_their_identities() {
        let objects = ["htow", "Hpal", "AHhb"].map(|text| {
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                ..ObjectBlueprint::default()
            })
        });

        let object_index = ObjectIndex::from(objects.to_vec());

        let identities: Vec<&str> = object_index
            .objects()
            .iter()
            .map(|object| object.identity().text())
            .collect();
        assert_eq!(identities, ["AHhb", "Hpal", "htow"]);
    }

    #[test]
    fn the_last_object_of_an_identity_replaces_every_earlier_one() {
        let objects = ["Peasant", "Paladin"].map(|name| {
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new("hpea"),
                names: vec![String::from(name)],
                ..ObjectBlueprint::default()
            })
        });

        let object_index = ObjectIndex::from(objects.to_vec());

        assert_eq!(object_index.objects(), &objects[1..]);
    }

    #[test]
    fn a_command_is_an_object_of_the_kind_of_a_command() {
        let object_index = fixture::object_index_factory();
        let identities = ["CmdMove", "hpea", "CmdUnknown"].map(ObjectIdentity::new);

        let commands = identities.map(|identity| object_index.maybe_command(identity));

        assert_eq!(commands, [Some(ObjectIdentity::new("CmdMove")), None, None]);
    }
}
