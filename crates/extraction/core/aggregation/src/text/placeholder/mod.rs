mod value;

use crate::source::cells::SourceCells;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_rule::game_data::GameData;
use value::PlaceholderValue;

const UNKNOWN_VALUE: &str = "?";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct PlaceholderText {
    text: String,
}

impl Layer for PlaceholderText {
    type Layer = DomainLayer;
}

impl ValueObject for PlaceholderText {}

impl PlaceholderText {
    fn resolve_placeholder(game_data: &GameData, placeholder: &str) -> String {
        match placeholder.split_once(',') {
            Some((identity_text, suffix)) => {
                let (column_name, format_text) = suffix.split_once(',').unwrap_or((suffix, ""));
                let cells = SourceCells::from((game_data, identity_text.trim()));
                cells.maybe_text(column_name.trim()).map_or_else(
                    || String::from(UNKNOWN_VALUE),
                    |cell| PlaceholderValue::from((cell, format_text.trim())).to_string(),
                )
            }
            None => format!("<{placeholder}>"),
        }
    }
}

impl From<(&GameData, &str)> for PlaceholderText {
    fn from((game_data, source_text): (&GameData, &str)) -> Self {
        let mut text = String::with_capacity(source_text.len());
        let mut remainder = source_text;
        while let Some((prefix, suffix)) = remainder.split_once('<') {
            text.push_str(prefix);
            remainder = match suffix.split_once('>') {
                Some((placeholder, suffix)) => {
                    let value_text = Self::resolve_placeholder(game_data, placeholder);
                    text.push_str(&value_text);
                    suffix
                }
                None => {
                    text.push('<');
                    suffix
                }
            };
        }
        text.push_str(remainder);
        Self { text }
    }
}

impl From<PlaceholderText> for String {
    fn from(placeholder_text: PlaceholderText) -> Self {
        placeholder_text.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn a_placeholder_yields_the_cell_it_names() {
        let table_text = "alias|DataA1|Dur1\nAHhb|0.25|-";
        let game_data = game_data_factory(&[("abilitydata.slk", table_text)]);
        let text = "Heals <AHhb,DataA1,%>% in < ahhb , DataA1 >, <AHhb,Dur1> <Aslo,Dur1> <br> 1 < 2";

        let placeholder_text = PlaceholderText::from((&game_data, text));

        let expectation = "Heals 25% in 0.25, ? ? <br> 1 < 2";
        assert_eq!(String::from(placeholder_text), expectation);
    }
}
