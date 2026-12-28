use crate::object_index::ObjectIndex;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_unit::UnitDefinition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct AbilityTexts {
    texts: BTreeMap<ObjectIdentity, String>,
}

impl Layer for AbilityTexts {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityTexts {}

impl From<&ObjectIndex> for AbilityTexts {
    fn from(object_index: &ObjectIndex) -> Self {
        let texts = object_index
            .unit_objects()
            .map(|(object, unit)| (*object.identity(), Self::compose_text(object_index, unit)))
            .filter(|(_, text)| !text.is_empty());
        Self {
            texts: texts.collect(),
        }
    }
}

impl AbilityTexts {
    pub(crate) fn maybe_text(&self, unit: ObjectIdentity) -> Option<&str> {
        self.texts.get(&unit).map(String::as_str)
    }

    fn compose_text(object_index: &ObjectIndex, unit: &UnitDefinition) -> String {
        let abilities = unit.abilities().iter().chain(unit.hero_abilities());
        let words: Vec<String> = abilities
            .filter_map(|ability| object_index.maybe_object(*ability))
            .filter(|object| Self::has_button(object))
            .flat_map(|object| {
                let names = object.names().iter().map(String::as_str);
                names.chain([object.identity().text()])
            })
            .map(str::to_ascii_lowercase)
            .collect();
        match words.is_empty() {
            true => String::new(),
            false => format!(" {} ", words.join(" ")),
        }
    }

    fn has_button(object: &Object) -> bool {
        let ability = object.definition().maybe_ability();
        ability
            .and_then(AbilityDefinition::maybe_default_button_position)
            .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_index::tests::fixture::object_index_factory;

    #[test]
    fn a_unit_has_the_names_and_the_identities_of_its_abilities_in_lower_case() {
        let object_index = object_index_factory();

        let ability_texts = AbilityTexts::from(&object_index);

        let text = ability_texts.maybe_text(ObjectIdentity::new("hfoo"));
        assert_eq!(text, Some(" defend adef "));
    }

    #[test]
    fn a_hero_has_the_texts_of_its_hero_abilities() {
        let object_index = object_index_factory();

        let ability_texts = AbilityTexts::from(&object_index);

        let text = ability_texts.maybe_text(ObjectIdentity::new("Hpal"));
        assert!(text.is_some_and(|text| text.contains(" holy light ahhb ")));
    }

    #[test]
    fn a_unit_without_a_button_for_an_ability_has_no_text() {
        let object_index = object_index_factory();

        let ability_texts = AbilityTexts::from(&object_index);

        assert_eq!(ability_texts.maybe_text(ObjectIdentity::new("hbar")), None);
        assert_eq!(ability_texts.maybe_text(ObjectIdentity::new("AHhb")), None);
    }
}
