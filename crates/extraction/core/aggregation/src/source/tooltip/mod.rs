use crate::text::legible_text::LegibleText;
use crate::text::placeholder::PlaceholderText;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::object::text::ObjectText;
use extraction_core_section::assignments::assignment::value::list::ValueList;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Tooltip {
    pub(crate) tips: Vec<String>,
    pub(crate) ubertips: Vec<String>,
    pub(crate) off_tip: Option<String>,
    pub(crate) off_ubertip: Option<String>,
}

impl Layer for Tooltip {
    type Layer = DomainLayer;
}

impl ValueObject for Tooltip {}

impl Tooltip {
    pub(crate) fn resolve_legible_text(game_data: &GameData, text: &str) -> String {
        let resolved_text = Self::resolve_text(game_data, text);
        let legible_text = LegibleText::from(resolved_text);
        String::from(legible_text)
    }

    fn resolve_text(game_data: &GameData, text: &str) -> String {
        let placeholder_text = PlaceholderText::from((game_data, text));
        String::from(placeholder_text)
    }

    fn resolve_list(game_data: &GameData, list: &ValueList) -> Vec<String> {
        list.clone()
            .into_iter()
            .map(|text| Self::resolve_legible_text(game_data, &text))
            .collect()
    }
}

impl From<(&GameData, &ObjectText)> for Tooltip {
    fn from((game_data, object_text): (&GameData, &ObjectText)) -> Self {
        let [off_tip, off_ubertip] = [&object_text.off_tip, &object_text.off_ubertip].map(|text| {
            text.as_deref()
                .map(|text| Self::resolve_text(game_data, text))
        });
        Self {
            tips: Self::resolve_list(game_data, &object_text.tips),
            ubertips: Self::resolve_list(game_data, &object_text.ubertips),
            off_tip,
            off_ubertip,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn the_texts_of_the_off_state_retain_the_codes_of_their_format() {
        let ability_text = "[Adef]\nTip=|cffffcc00D|refend\nUbertip=\"Absorbs <Adef,DataA1>.\"\n\
                            Untip=|cffffcc00S|rtop\nUnubertip=\"Absorbs <Adef,DataA1>.\"\n";
        let game_data = game_data_factory(&[
            ("abilitydata.slk", "alias|DataA1\nAdef|5"),
            ("humanabilitystrings.txt", ability_text),
        ]);
        let object_text = game_data.object_texts.maybe_entry("Adef").unwrap();

        let tooltip = Tooltip::from((&game_data, object_text));

        let expectation = Tooltip {
            tips: Vec::from([String::from("Defend")]),
            ubertips: Vec::from([String::from("Absorbs 5.")]),
            off_tip: Some(String::from("|cffffcc00S|rtop")),
            off_ubertip: Some(String::from("Absorbs 5.")),
        };
        assert_eq!(tooltip, expectation);
    }
}
