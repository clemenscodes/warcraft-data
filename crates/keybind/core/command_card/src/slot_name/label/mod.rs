use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CommandLabel {
    text: String,
}

impl Layer for CommandLabel {
    type Layer = DomainLayer;
}

impl ValueObject for CommandLabel {}

impl From<ObjectIdentity> for CommandLabel {
    fn from(identity: ObjectIdentity) -> Self {
        let identity_text = identity.text();
        let label_text = match identity_text.strip_prefix("Cmd") {
            Some("") | None => identity_text,
            Some(suffix) => suffix,
        };
        let text = String::from(label_text);
        Self { text }
    }
}

impl fmt::Display for CommandLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_label_is_the_identity_of_the_command_without_its_prefix() {
        let identities = ["CmdMove", "Cmd", "Move"].map(ObjectIdentity::from);

        let labels = identities.map(CommandLabel::from);

        assert_eq!(
            labels.map(|label| label.to_string()),
            ["Move", "Cmd", "Move"]
        );
    }
}
