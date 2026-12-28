pub mod field;
mod kind;
mod line;

use alloc::vec::Vec;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use field::SectionField;
use field::key::FieldKey;
pub use kind::SectionKind;
pub use line::SectionLine;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Section<'text> {
    section_kind: SectionKind,
    section_fields: Vec<SectionField<'text>>,
}

impl Layer for Section<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for Section<'_> {}

impl<'text> Section<'text> {
    pub fn section_kind(&self) -> SectionKind {
        self.section_kind
    }

    pub fn texts(&self, field_key: FieldKey) -> impl Iterator<Item = &'text str> {
        let section_fields = self.section_fields.iter();
        section_fields
            .filter(move |section_field| section_field.field_key() == field_key)
            .map(SectionField::text)
    }

    pub fn maybe_value<Value: FromStr>(&self, field_key: FieldKey) -> Option<Value> {
        self.texts(field_key).flat_map(str::parse).next()
    }

    pub fn add_field(self, section_field: SectionField<'text>) -> Self {
        let Self {
            section_kind,
            mut section_fields,
        } = self;
        section_fields.push(section_field);
        Self {
            section_kind,
            section_fields,
        }
    }
}

impl From<SectionKind> for Section<'_> {
    fn from(section_kind: SectionKind) -> Self {
        let section_fields = Vec::new();
        Self {
            section_kind,
            section_fields,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_hotkey::Hotkey;

    mod fixture {
        use super::{Section, SectionField, SectionKind};

        pub fn section_factory(text: &str) -> Section<'_> {
            let section_fields = text
                .lines()
                .map(|line| SectionField::try_from(line).unwrap());
            section_fields.fold(Section::from(SectionKind::Ability), Section::add_field)
        }
    }

    #[test]
    fn the_texts_of_a_field_are_in_the_order_of_the_section() {
        let section = fixture::section_factory("Tip=Holy Light\nHotkey=Q\nTip=Cancel");

        let texts = Vec::from_iter(section.texts(FieldKey::Tip));

        assert_eq!(texts, ["Holy Light", "Cancel"]);
        assert_eq!(section.section_kind(), SectionKind::Ability);
    }

    #[test]
    fn the_first_text_that_parses_is_the_value_of_a_field() {
        let section = fixture::section_factory("Hotkey=Escape\nHotkey=W\nHotkey=Q");

        let hotkey: Option<Hotkey> = section.maybe_value(FieldKey::Hotkey);

        assert_eq!(hotkey, Some("W".parse().unwrap()));
    }

    #[test]
    fn a_field_without_a_text_that_parses_has_no_value() {
        let section = fixture::section_factory("Hotkey=");

        let hotkeys: [Option<Hotkey>; 2] = [FieldKey::Hotkey, FieldKey::OffHotkey]
            .map(|field_key| section.maybe_value(field_key));

        assert_eq!(hotkeys, [None, None]);
    }
}
