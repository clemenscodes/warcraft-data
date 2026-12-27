use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::Serialize;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize)]
#[serde(transparent)]
pub struct PlayerName {
    text: String,
}

impl Layer for PlayerName {
    type Layer = DomainLayer;
}

impl ValueObject for PlayerName {}

impl PlayerName {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for PlayerName {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for PlayerName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_reads_as_its_text() {
        let text = String::from("Alice");

        let player_name = PlayerName::from(text);

        assert_eq!(player_name.text(), "Alice");
        assert_eq!(player_name.to_string(), "Alice");
    }
}
