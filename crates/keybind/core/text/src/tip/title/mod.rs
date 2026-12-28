use crate::color_code::ColorlessText;
use crate::tip::Tip;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TipTitle {
    text: String,
}

impl Layer for TipTitle {
    type Layer = DomainLayer;
}

impl ValueObject for TipTitle {}

impl TipTitle {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<&Tip> for TipTitle {
    fn from(tip: &Tip) -> Self {
        let colorless_text = ColorlessText::from(tip.text());
        let tip_text = colorless_text.text().trim();
        let hint_end = tip_text
            .strip_prefix('(')
            .and_then(|hint_text| hint_text.split_once(')'));
        let hintless_text = hint_end.map_or(tip_text, |(_, back_text)| back_text);
        let segment_end = hintless_text.split_once([',', '[']);
        let title_text = segment_end.map_or(hintless_text, |(front_text, _)| front_text);
        let text = String::from(title_text.trim());
        Self { text }
    }
}

impl fmt::Display for TipTitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_title_is_the_first_segment_without_color_codes() {
        let tip = Tip::from(" Train |cffffcc00F|rootman, Train Knight");

        let tip_title = TipTitle::from(&tip);

        assert_eq!(tip_title.text(), "Train Footman");
        assert_eq!(tip_title.to_string(), "Train Footman");
    }

    #[test]
    fn a_title_leaves_out_the_hint_of_the_hotkey_and_the_level() {
        let tip = Tip::from("(|cffffcc00T|r) Storm Bolt - [Level 1]");

        let tip_title = TipTitle::from(&tip);

        assert_eq!(tip_title.text(), "Storm Bolt -");
    }

    #[test]
    fn a_parenthesis_without_an_end_stays_in_the_title() {
        let tip = Tip::from("(T Storm Bolt");

        let tip_title = TipTitle::from(&tip);

        assert_eq!(tip_title.text(), "(T Storm Bolt");
    }
}
