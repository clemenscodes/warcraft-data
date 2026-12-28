use crate::object_index::ObjectIndex;
use alloc::collections::BTreeMap;
use alloc::string::String;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct NameTexts {
    texts: BTreeMap<ObjectIdentity, String>,
}

impl Layer for NameTexts {
    type Layer = DomainLayer;
}

impl ValueObject for NameTexts {}

impl From<&ObjectIndex> for NameTexts {
    fn from(object_index: &ObjectIndex) -> Self {
        let texts = object_index.unit_objects().map(|(object, _)| {
            let text = object.names().join(" ").to_ascii_lowercase();
            (*object.identity(), text)
        });
        Self {
            texts: texts.collect(),
        }
    }
}

impl NameTexts {
    pub(crate) fn maybe_text(&self, unit: ObjectIdentity) -> Option<&str> {
        self.texts.get(&unit).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_object::{Object, ObjectBlueprint, ObjectDefinition};
    use warcraft_core_unit::UnitDefinition;

    mod fixture {
        use super::*;

        pub(super) fn unit_factory((text, names): (&'static str, &[&str])) -> Object {
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                names: names.iter().copied().map(String::from).collect(),
                definition: ObjectDefinition::from(UnitDefinition::default()),
                ..ObjectBlueprint::default()
            })
        }
    }

    #[test]
    fn the_names_of_a_unit_are_one_text_in_lower_case() {
        let objects = [("Nalc", &["Alchemist", "Goblin Tinker"][..]), ("hfoo", &[])]
            .map(fixture::unit_factory);
        let object_index = ObjectIndex::from(objects.to_vec());

        let name_texts = NameTexts::from(&object_index);

        let texts = ["nalc", "hfoo", "AHhb"]
            .map(|text| name_texts.maybe_text(ObjectIdentity::new(text)));
        assert_eq!(texts, [Some("alchemist goblin tinker"), Some(""), None]);
    }
}
