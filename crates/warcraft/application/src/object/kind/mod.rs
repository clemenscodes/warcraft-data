use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ObjectKind {
    #[default]
    Unit,
    Ability,
    Upgrade,
    Item,
    Command,
}

impl Layer for ObjectKind {
    type Layer = ApplicationLayer;
}

impl From<ObjectKind> for warcraft_core_object::ObjectKind {
    fn from(object_kind: ObjectKind) -> Self {
        match object_kind {
            ObjectKind::Unit => Self::Unit,
            ObjectKind::Ability => Self::Ability,
            ObjectKind::Upgrade => Self::Upgrade,
            ObjectKind::Item => Self::Item,
            ObjectKind::Command => Self::Command,
        }
    }
}

impl From<warcraft_core_object::ObjectKind> for ObjectKind {
    fn from(object_kind: warcraft_core_object::ObjectKind) -> Self {
        match object_kind {
            warcraft_core_object::ObjectKind::Unit => Self::Unit,
            warcraft_core_object::ObjectKind::Ability => Self::Ability,
            warcraft_core_object::ObjectKind::Upgrade => Self::Upgrade,
            warcraft_core_object::ObjectKind::Item => Self::Item,
            warcraft_core_object::ObjectKind::Command => Self::Command,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_kind_is_translated_into_its_counterpart_of_the_core() {
        let object_kinds = [
            ObjectKind::Unit,
            ObjectKind::Ability,
            ObjectKind::Upgrade,
            ObjectKind::Item,
            ObjectKind::Command,
        ];

        let counterparts = object_kinds.map(warcraft_core_object::ObjectKind::from);

        let expectation = [
            warcraft_core_object::ObjectKind::Unit,
            warcraft_core_object::ObjectKind::Ability,
            warcraft_core_object::ObjectKind::Upgrade,
            warcraft_core_object::ObjectKind::Item,
            warcraft_core_object::ObjectKind::Command,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(ObjectKind::from), object_kinds);
    }
}
