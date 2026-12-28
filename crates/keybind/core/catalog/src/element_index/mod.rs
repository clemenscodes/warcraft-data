mod key_text;

use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use key_text::KeyText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct ElementIndex<Element> {
    elements: Vec<Element>,
    positions: Vec<usize>,
}

impl<Element> Layer for ElementIndex<Element> {
    type Layer = DomainLayer;
}

impl<Element: Clone + Eq> ValueObject for ElementIndex<Element> {}

impl<Element: KeyText> From<Vec<Element>> for ElementIndex<Element> {
    fn from(elements: Vec<Element>) -> Self {
        let mut positions: Vec<usize> = (0..elements.len()).rev().collect();
        positions.sort_by(|position, counterpart| {
            let text = elements[*counterpart].key_text();
            elements[*position].compare_text(text)
        });
        Self {
            elements,
            positions,
        }
    }
}

impl<Element> ElementIndex<Element> {
    pub(crate) fn elements(&self) -> &[Element] {
        &self.elements
    }
}

impl<Element: KeyText> ElementIndex<Element> {
    pub(crate) fn maybe_element(&self, text: &str) -> Option<&Element> {
        let Self {
            elements,
            positions,
        } = self;
        let rank = positions
            .partition_point(|position| elements[*position].compare_text(text).is_lt());
        positions
            .get(rank)
            .map(|position| &elements[*position])
            .filter(|element| element.compare_text(text).is_eq())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_ability::TalentVariant;
    use keybind_core_identity::ObjectIdentity;

    mod fixture {
        use super::*;

        pub(super) fn talent_variant_factory(
            (talent, base_ability): (&'static str, &'static str),
        ) -> TalentVariant {
            let talent = ObjectIdentity::new(talent);
            let base_ability = ObjectIdentity::new(base_ability);
            TalentVariant::from((talent, base_ability))
        }
    }

    #[test]
    fn a_text_reaches_its_element_in_every_case() {
        let talent_variants = [("AUw1", "AUwf"), ("AHb1", "AHbd"), ("AHg1", "AHgr")]
            .map(fixture::talent_variant_factory);
        let element_index = ElementIndex::from(talent_variants.to_vec());

        let elements = ["auW1", "AHB1", "AHg1"].map(|text| element_index.maybe_element(text));

        let expectation = talent_variants.each_ref().map(Some);
        assert_eq!(elements, expectation);
        assert_eq!(element_index.elements(), talent_variants);
    }

    #[test]
    fn a_text_without_an_element_reaches_none() {
        let talent_variants = [("AHb1", "AHbd"), ("AHg1", "AHgr")]
            .map(fixture::talent_variant_factory);
        let element_index = ElementIndex::from(talent_variants.to_vec());

        let elements = ["AHb2", "zzzz", ""].map(|text| element_index.maybe_element(text));

        assert_eq!(elements, [None, None, None]);
    }

    #[test]
    fn the_last_element_of_a_text_wins() {
        let talent_variants = [("AHb1", "AHbd"), ("ahB1", "AHgr")]
            .map(fixture::talent_variant_factory);
        let element_index = ElementIndex::from(talent_variants.to_vec());

        let element = element_index.maybe_element("AHb1");

        assert_eq!(element, Some(&talent_variants[1]));
    }
}
