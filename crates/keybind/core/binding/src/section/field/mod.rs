mod error;
pub mod key;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::SectionFieldError;
use key::FieldKey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SectionField<'text> {
    field_key: FieldKey,
    text: &'text str,
}

impl Layer for SectionField<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for SectionField<'_> {}

impl<'text> SectionField<'text> {
    pub fn field_key(&self) -> FieldKey {
        self.field_key
    }

    pub fn text(&self) -> &'text str {
        self.text
    }
}

impl<'text> TryFrom<&'text str> for SectionField<'text> {
    type Error = SectionFieldError;

    fn try_from(line: &'text str) -> Result<Self, Self::Error> {
        let (key_text, text) = line.split_once('=').ok_or(SectionFieldError::Separator)?;
        let field_key: FieldKey = key_text.trim().parse()?;
        Ok(Self { field_key, text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use key::FieldKeyError;

    #[test]
    fn a_line_is_the_key_and_the_text_of_a_field() {
        let line = "Tip = Damage=5 ";

        let section_field = SectionField::try_from(line).unwrap();

        assert_eq!(section_field.field_key(), FieldKey::Tip);
        assert_eq!(section_field.text(), " Damage=5 ");
    }

    #[test]
    fn a_line_without_a_separator_or_a_known_key_is_an_error() {
        let lines = ["Hotkey", "UnknownField=something"];

        let section_fields = lines.map(SectionField::try_from);

        let field_key_error = FieldKeyError::from("UnknownField");
        let expectation = [
            Err(SectionFieldError::Separator),
            Err(SectionFieldError::from(field_key_error)),
        ];
        assert_eq!(section_fields, expectation);
    }
}
