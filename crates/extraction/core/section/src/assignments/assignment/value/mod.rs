pub mod list;

use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

use list::ValueList;

const QUOTE: char = '"';
const REMARK_PREFIX: &str = "//";
const SEPARATOR: char = ',';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Value {
    text: String,
}

impl Layer for Value {
    type Layer = DomainLayer;
}

impl ValueObject for Value {}

impl Value {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn strip_remark(&self) -> &str {
        let text = self.text();
        text.split_once(REMARK_PREFIX)
            .map_or(text, |(prefix, _)| prefix.trim())
    }

    pub fn strip_quotes(&self) -> &str {
        let text = self.text();
        text.strip_prefix(QUOTE)
            .and_then(|suffix| suffix.strip_suffix(QUOTE))
            .unwrap_or(text)
    }

    pub fn parse_first_text(&self) -> &str {
        let text = self.text();
        match text.strip_prefix(QUOTE) {
            Some(suffix) => suffix
                .split_once(QUOTE)
                .map_or(suffix, |(prefix, _)| prefix),
            None => text
                .split_once(SEPARATOR)
                .map_or(text, |(prefix, _)| prefix.trim()),
        }
    }

    pub fn parse_first_path(&self) -> String {
        let text = self.text();
        text.split(SEPARATOR)
            .map(str::trim)
            .find(|segment| !segment.is_empty())
            .unwrap_or(text)
            .replace('\\', "/")
    }

    pub fn parse_list(&self) -> ValueList {
        ValueList::from(self)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        let text = String::from(text.trim());
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_its_text_without_the_blanks_around_it() {
        let text = "  0,2 ";

        let value = Value::from(text);

        assert_eq!(value.text(), "0,2");
    }

    #[test]
    fn the_text_before_a_remark_ends_at_the_remark() {
        let value = Value::from("Q // the first key");

        let text = value.strip_remark();

        assert_eq!(text, "Q");
    }

    #[test]
    fn a_value_that_is_a_remark_alone_has_no_text_before_it() {
        let value = Value::from("// nothing");

        let text = value.strip_remark();

        assert_eq!(text, "");
    }

    #[test]
    fn the_text_before_a_remark_is_the_text_where_no_remark_follows() {
        let value = Value::from("Q");

        let text = value.strip_remark();

        assert_eq!(text, "Q");
    }

    #[test]
    fn an_unquoted_text_has_no_quotes_around_it() {
        let value = Value::from(r#""Move, or "follow"""#);

        let text = value.strip_quotes();

        assert_eq!(text, r#"Move, or "follow""#);
    }

    #[test]
    fn a_quote_without_its_pair_stays_in_the_unquoted_text() {
        let values = [r#""Move"#, "Move"].map(Value::from);

        let texts = values.each_ref().map(Value::strip_quotes);

        assert_eq!(texts, [r#""Move"#, "Move"]);
    }

    #[test]
    fn the_first_quoted_text_ends_at_the_closing_quote() {
        let value = Value::from(r#"" Train, Footman ","Second""#);

        let text = value.parse_first_text();

        assert_eq!(text, " Train, Footman ");
    }

    #[test]
    fn the_first_quoted_text_without_a_closing_quote_ends_with_the_value() {
        let value = Value::from(r#""Footman"#);

        let text = value.parse_first_text();

        assert_eq!(text, "Footman");
    }

    #[test]
    fn the_first_quoted_text_of_a_value_without_quotes_ends_at_the_separator() {
        let values = ["Footman , Knight", "Footman"].map(Value::from);

        let texts = values.each_ref().map(Value::parse_first_text);

        assert_eq!(texts, ["Footman", "Footman"]);
    }

    #[test]
    fn the_first_path_is_the_first_segment_with_a_text_and_contains_slashes_alone() {
        let value = Value::from(r" , icons\a.blp , icons\b.blp");

        let text = value.parse_first_path();

        assert_eq!(text, "icons/a.blp");
    }

    #[test]
    fn the_first_path_of_a_value_without_a_segment_is_the_value() {
        let value = Value::from(" , ");

        let text = value.parse_first_path();

        assert_eq!(text, ",");
    }

    #[test]
    fn a_value_yields_its_list() {
        let value = Value::from("a,b");

        let list = value.parse_list();

        assert_eq!(list, ValueList::from(&value));
    }
}
