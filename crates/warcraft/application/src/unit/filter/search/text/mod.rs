mod result;

use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub(crate) use result::SearchResult;

const MINIMUM_WORD_LENGTH: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct SearchText {
    text: String,
}

impl Layer for SearchText {
    type Layer = ApplicationLayer;
}

impl From<&str> for SearchText {
    fn from(text: &str) -> Self {
        let text = text.trim_start().to_ascii_lowercase();
        Self { text }
    }
}

impl SearchText {
    pub(crate) fn compare_name(&self, unit: ObjectIdentity, name_text: &str) -> SearchResult {
        let has_name = self.text.is_empty()
            || name_text.contains(&self.text)
            || self.has_identity(unit)
            || self.has_words(name_text);
        if has_name {
            SearchResult::Containment
        } else if self.has_characters(name_text) {
            SearchResult::Similarity
        } else {
            SearchResult::Difference
        }
    }

    pub(crate) fn compare_abilities(&self, ability_text: &str) -> SearchResult {
        let has_ability = ability_text.contains(&self.text) || self.has_words(ability_text);
        match has_ability {
            true => SearchResult::Containment,
            false => SearchResult::Difference,
        }
    }

    fn has_identity(&self, unit: ObjectIdentity) -> bool {
        let mut texts = [unit.text().as_bytes(), self.text.as_bytes()];
        texts.sort_by_key(|text| text.len());
        let [short_text, long_text] = texts;
        let segment_length = short_text.len().max(1);
        let mut segments = long_text.windows(segment_length);
        segments.any(|segment| segment.eq_ignore_ascii_case(short_text))
    }

    fn has_words(&self, lowercase_text: &str) -> bool {
        let words = self.text.split_whitespace();
        let mut search_words = words
            .filter(|word| word.len() >= MINIMUM_WORD_LENGTH)
            .peekable();
        search_words.peek().is_some()
            && search_words.all(|search_word| {
                let mut words = lowercase_text.split_whitespace();
                words.any(|word| word == search_word)
            })
    }

    fn has_characters(&self, lowercase_text: &str) -> bool {
        let mut characters = lowercase_text.chars();
        let mut search_characters = self.text.chars();
        search_characters
            .all(|search_character| characters.any(|character| character == search_character))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod helper {
        use super::*;

        pub(super) fn compare_name(
            text: &str,
            unit: &'static str,
            name_text: &str,
        ) -> SearchResult {
            let search_text = SearchText::from(text);
            search_text.compare_name(ObjectIdentity::new(unit), name_text)
        }

        pub(super) fn compare_abilities(text: &str, ability_text: &str) -> SearchResult {
            let search_text = SearchText::from(text);
            search_text.compare_abilities(ability_text)
        }
    }

    #[test]
    fn a_part_of_a_name_is_contained_in_every_case() {
        let result = helper::compare_name("  Foot", "hfoo", "footman");

        assert_eq!(result, SearchResult::Containment);
    }

    #[test]
    fn a_part_of_an_identity_and_a_text_with_an_identity_are_contained() {
        let result = helper::compare_name("HPA", "Hpal", "arthas");

        let counterpart = helper::compare_name("the hpal", "Hpal", "arthas");

        assert_eq!(result, SearchResult::Containment);
        assert_eq!(counterpart, SearchResult::Containment);
    }

    #[test]
    fn a_blank_text_is_contained_in_every_name_and_every_ability() {
        let result = helper::compare_name("   ", "hfoo", "footman");

        assert_eq!(result, SearchResult::Containment);
        assert_eq!(helper::compare_abilities("", ""), SearchResult::Containment);
    }

    #[test]
    fn characters_in_their_order_are_a_similarity() {
        let result = helper::compare_name("wm", "ewsp", "water elemental");

        assert_eq!(result, SearchResult::Similarity);
        assert_eq!(
            helper::compare_name("ftm", "zzzz", "footman"),
            SearchResult::Similarity
        );
        assert_eq!(
            helper::compare_name("mtf", "zzzz", "footman"),
            SearchResult::Difference
        );
    }

    #[test]
    fn an_unrelated_text_is_a_difference() {
        let result = helper::compare_name("zzzq", "hfoo", "footman");

        assert_eq!(result, SearchResult::Difference);
    }

    #[test]
    fn the_abilities_of_a_unit_have_no_similarity() {
        let result = helper::compare_abilities("sc", " slow acsw ");

        assert_eq!(result, SearchResult::Difference);
        assert_eq!(
            helper::compare_abilities("slow", " slow acsw "),
            SearchResult::Containment
        );
    }

    #[test]
    fn every_word_has_to_be_a_word_of_an_ability() {
        let result = helper::compare_abilities("shadow meld", " shadow strike acss ");

        assert_eq!(result, SearchResult::Difference);
        assert_eq!(
            helper::compare_abilities("shadow meld", " shadow meld ashm "),
            SearchResult::Containment
        );
        assert_eq!(
            helper::compare_abilities("meld shadow", " shadow meld ashm "),
            SearchResult::Containment
        );
    }

    #[test]
    fn every_word_has_to_be_a_word_of_a_name() {
        let result = helper::compare_name("hunter shadow", "Oshd", "shadow hunter");

        let counterpart = helper::compare_name("shadow hunter", "nsts", "satyr shadowdancer");

        assert_eq!(result, SearchResult::Containment);
        assert_eq!(counterpart, SearchResult::Difference);
    }
}
