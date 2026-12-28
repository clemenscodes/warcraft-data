mod definition;
mod kind;

use crate::grid::Coordinate;
use crate::identity::ObjectIdentity;
use crate::race::Race;
pub use definition::ObjectDefinition;
use domain_driven_design_application::entity::Entity as _;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use kind::ObjectKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Object<'catalog> {
    object: &'catalog warcraft_core_object::Object,
}

impl Layer for Object<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for Object<'_> {}

impl<'catalog> From<&'catalog warcraft_core_object::Object> for Object<'catalog> {
    fn from(object: &'catalog warcraft_core_object::Object) -> Self {
        Self { object }
    }
}

impl<'catalog> Object<'catalog> {
    pub fn identity(&self) -> ObjectIdentity {
        ObjectIdentity::from(*self.object.identity())
    }

    pub fn names(&self) -> &'catalog [String] {
        self.object.names()
    }

    pub fn icons(&self) -> &'catalog [String] {
        self.object.icons()
    }

    pub fn maybe_race(&self) -> Option<Race> {
        self.object.maybe_race().map(Race::from)
    }

    pub fn definition(&self) -> ObjectDefinition<'catalog> {
        ObjectDefinition::from(self.object.definition())
    }

    pub fn kind(&self) -> ObjectKind {
        ObjectKind::from(self.object.kind())
    }

    pub fn maybe_tip(&self) -> Option<&'catalog str> {
        self.object.maybe_tip()
    }

    pub fn maybe_ubertip(&self) -> Option<&'catalog str> {
        self.object.maybe_ubertip()
    }

    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        let position = self.object.maybe_default_button_position();
        position.map(Coordinate::from)
    }

    pub fn has_visible_icon(&self) -> bool {
        self.object.has_visible_icon()
    }

    pub fn has_passive_icon(&self) -> bool {
        self.object.has_passive_icon()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_is_read_as_the_core_contains_it() {
        let core_catalog = warcraft_core_catalog::tests::fixture::catalog_factory();
        let core_objects = core_catalog.objects().iter();

        let mut objects = core_objects.map(|core_object| (core_object, Object::from(core_object)));

        assert!(objects.all(|(core_object, object)| {
            let core_position = core_object.maybe_default_button_position();
            object.identity() == ObjectIdentity::from(*core_object.identity())
                && object.names() == core_object.names()
                && object.icons() == core_object.icons()
                && object.maybe_race() == core_object.maybe_race().map(Race::from)
                && object.kind() == ObjectKind::from(core_object.kind())
                && object.maybe_tip() == core_object.maybe_tip()
                && object.maybe_ubertip() == core_object.maybe_ubertip()
                && object.maybe_default_button_position() == core_position.map(Coordinate::from)
                && object.has_visible_icon() == core_object.has_visible_icon()
                && object.has_passive_icon() == core_object.has_passive_icon()
        }));
    }
}
