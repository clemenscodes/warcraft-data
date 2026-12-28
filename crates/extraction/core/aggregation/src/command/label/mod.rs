use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const COMMAND_PREFIX: &str = "Cmd";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct ButtonLabel {
    text: String,
}

impl Layer for ButtonLabel {
    type Layer = DomainLayer;
}

impl ValueObject for ButtonLabel {}

impl From<&str> for ButtonLabel {
    fn from(identity_text: &str) -> Self {
        let label_text = identity_text
            .strip_prefix(COMMAND_PREFIX)
            .filter(|label_text| !label_text.is_empty())
            .unwrap_or(identity_text);
        let text = label_text
            .char_indices()
            .fold(String::new(), |mut text, (index, character)| {
                if index > 0 && character.is_ascii_uppercase() {
                    text.push(' ');
                }
                text.push(character);
                text
            });
        Self { text }
    }
}

impl From<ButtonLabel> for String {
    fn from(label: ButtonLabel) -> Self {
        label.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_consists_of_the_words_after_the_prefix() {
        let identities = ["CmdSelectSkill", "CmdMove", "Cmd", "Patrol"];

        let labels = identities.map(|text| String::from(ButtonLabel::from(text)));

        assert_eq!(labels, ["Select Skill", "Move", "Cmd", "Patrol"]);
    }
}
