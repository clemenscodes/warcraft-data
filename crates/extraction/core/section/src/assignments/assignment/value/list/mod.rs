use super::{QUOTE, SEPARATOR, Value};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::slice;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ValueList {
    texts: Vec<String>,
}

impl Layer for ValueList {
    type Layer = DomainLayer;
}

impl ValueObject for ValueList {}

impl ValueList {
    pub fn text_count(&self) -> usize {
        self.texts.len()
    }

    pub fn maybe_first_text(&self) -> Option<&str> {
        self.texts.first().map(String::as_str)
    }

    pub fn replace_backslashes(self) -> Self {
        let Self { texts } = self;
        let texts = texts
            .into_iter()
            .map(|text| text.replace('\\', "/"))
            .collect();
        Self { texts }
    }
}

impl From<&Value> for ValueList {
    fn from(value: &Value) -> Self {
        let mut texts = Vec::new();
        let mut segment = String::new();
        let mut quotation = false;
        for character in value.text().chars() {
            match character {
                QUOTE => quotation = !quotation,
                SEPARATOR if !quotation => {
                    texts.push(segment);
                    segment = String::new();
                }
                _ => segment.push(character),
            }
        }
        texts.push(segment);
        Self::from_iter(texts)
    }
}

impl FromIterator<String> for ValueList {
    fn from_iter<Sequence: IntoIterator<Item = String>>(sequence: Sequence) -> Self {
        let texts = sequence
            .into_iter()
            .map(|text| String::from(text.trim()))
            .filter(|text| !text.is_empty())
            .collect();
        Self { texts }
    }
}

impl IntoIterator for ValueList {
    type Item = String;
    type IntoIter = vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.texts.into_iter()
    }
}

impl<'list> IntoIterator for &'list ValueList {
    type Item = &'list String;
    type IntoIter = slice::Iter<'list, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.texts.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod helper {
        use super::*;

        pub(super) fn list_texts(text: &str) -> Vec<String> {
            let value = Value::from(text);
            let list = ValueList::from(&value);
            list.into_iter().collect()
        }
    }

    #[test]
    fn a_list_contains_the_texts_between_the_separators() {
        let text = "a,b,c";

        let texts = helper::list_texts(text);

        assert_eq!(texts, ["a", "b", "c"]);
    }

    #[test]
    fn a_text_of_a_list_has_no_blanks_around_it() {
        let text = "  a  ,  b  ";

        let texts = helper::list_texts(text);

        assert_eq!(texts, ["a", "b"]);
    }

    #[test]
    fn a_separator_between_quotes_belongs_to_the_text() {
        let text = r#""a,b",c"#;

        let texts = helper::list_texts(text);

        assert_eq!(texts, ["a,b", "c"]);
    }

    #[test]
    fn a_text_of_a_list_has_no_quotes() {
        let text = r#""a","b""#;

        let texts = helper::list_texts(text);

        assert_eq!(texts, ["a", "b"]);
    }

    #[test]
    fn a_list_contains_no_empty_text() {
        let text = "a,,b";

        let texts = helper::list_texts(text);

        assert_eq!(texts, ["a", "b"]);
    }

    #[test]
    fn the_list_of_an_empty_value_is_empty() {
        let value = Value::from("");

        let list = ValueList::from(&value);

        assert_eq!(list.text_count(), 0);
        assert_eq!(list.maybe_first_text(), None);
        assert_eq!(list, ValueList::default());
    }

    #[test]
    fn a_value_without_a_separator_is_a_list_of_one_text() {
        let value = Value::from("only");

        let list = ValueList::from(&value);

        let texts: Vec<&String> = (&list).into_iter().collect();
        assert_eq!(texts, ["only"]);
        assert_eq!(list.text_count(), 1);
        assert_eq!(list.maybe_first_text(), Some("only"));
    }

    #[test]
    fn a_list_of_paths_contains_slashes_alone() {
        let value = Value::from(r#""icons\custom\a.blp""#);
        let list = ValueList::from(&value);

        let paths = list.replace_backslashes();

        assert_eq!(paths.maybe_first_text(), Some("icons/custom/a.blp"));
    }
}
