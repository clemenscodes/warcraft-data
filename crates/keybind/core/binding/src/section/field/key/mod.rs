mod error;

use alloc::format;
use alloc::string::String;
use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use error::FieldKeyError;

const ICON_ALIAS: &str = "Art";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum FieldKey {
    Hotkey,
    OffHotkey,
    ResearchHotkey,
    ButtonPosition,
    OffButtonPosition,
    ResearchButtonPosition,
    Tip,
    OffTip,
    ResearchTip,
    Ubertip,
    OffUbertip,
    ResearchUbertip,
    Icon,
    OffIcon,
    Modifier,
}

impl Layer for FieldKey {
    type Layer = DomainLayer;
}

impl ValueObject for FieldKey {}

impl FieldKey {
    const FIELD_KEYS: [Self; 15] = [
        Self::Hotkey,
        Self::OffHotkey,
        Self::ResearchHotkey,
        Self::ButtonPosition,
        Self::OffButtonPosition,
        Self::ResearchButtonPosition,
        Self::Tip,
        Self::OffTip,
        Self::ResearchTip,
        Self::Ubertip,
        Self::OffUbertip,
        Self::ResearchUbertip,
        Self::Icon,
        Self::OffIcon,
        Self::Modifier,
    ];

    pub fn text(&self) -> &'static str {
        match self {
            Self::Hotkey => "Hotkey",
            Self::OffHotkey => "Unhotkey",
            Self::ResearchHotkey => "Researchhotkey",
            Self::ButtonPosition => "Buttonpos",
            Self::OffButtonPosition => "Unbuttonpos",
            Self::ResearchButtonPosition => "Researchbuttonpos",
            Self::Tip => "Tip",
            Self::OffTip => "UnTip",
            Self::ResearchTip => "Researchtip",
            Self::Ubertip => "Ubertip",
            Self::OffUbertip => "Unubertip",
            Self::ResearchUbertip => "Researchubertip",
            Self::Icon => "Icon",
            Self::OffIcon => "UnArt",
            Self::Modifier => "Modifier",
        }
    }

    pub fn compose_line<Value: fmt::Display>(&self, maybe_value: Option<Value>) -> String {
        match maybe_value {
            Some(value) => format!("{self}={value}\n"),
            None => String::new(),
        }
    }
}

impl FromStr for FieldKey {
    type Err = FieldKeyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.eq_ignore_ascii_case(ICON_ALIAS) {
            return Ok(Self::Icon);
        }
        Self::FIELD_KEYS
            .into_iter()
            .find(|field_key| field_key.text().eq_ignore_ascii_case(text))
            .ok_or_else(|| FieldKeyError::from(text))
    }
}

impl fmt::Display for FieldKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn every_key_is_made_of_the_text_it_reads_as_in_any_case() {
        let texts = FieldKey::FIELD_KEYS.map(|field_key| field_key.to_string());

        let field_keys = texts.map(|text| text.to_ascii_uppercase().parse());

        assert_eq!(field_keys, FieldKey::FIELD_KEYS.map(Ok));
    }

    #[test]
    fn the_key_of_the_art_is_the_key_of_the_icon() {
        let text = "art";

        let field_key = FieldKey::from_str(text);

        assert_eq!(field_key, Ok(FieldKey::Icon));
    }

    #[test]
    fn a_text_that_names_no_field_is_an_error() {
        let text = "UnknownField";

        let field_key = FieldKey::from_str(text);

        assert_eq!(field_key, Err(FieldKeyError::from(text)));
    }

    #[test]
    fn only_a_field_with_a_value_has_a_line() {
        let maybe_values = [Some("Holy Light"), None];

        let lines = maybe_values.map(|maybe_value| FieldKey::Tip.compose_line(maybe_value));

        assert_eq!(lines, ["Tip=Holy Light\n", ""]);
    }
}
