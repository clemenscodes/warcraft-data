use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    text: String,
}

impl Layer for Key {
    type Layer = DomainLayer;
}

impl ValueObject for Key {}

impl Key {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn trimmed_text(&self) -> &str {
        self.text.trim()
    }

    pub fn lowercase_text(&self) -> String {
        self.trimmed_text().to_ascii_lowercase()
    }
}

impl From<&str> for Key {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_yields_its_text_its_trimmed_text_and_its_lowercase_text() {
        let text = "ButtonPos ";

        let key = Key::from(text);

        assert_eq!(key.text(), "ButtonPos ");
        assert_eq!(key.trimmed_text(), "ButtonPos");
        assert_eq!(key.lowercase_text(), "buttonpos");
    }
}
