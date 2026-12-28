use alloc::string::String;
use core::fmt;
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SectionIdentity {
    text: String,
}

impl Layer for SectionIdentity {
    type Layer = DomainLayer;
}

impl ValueObject for SectionIdentity {}

impl Identifier for SectionIdentity {}

impl SectionIdentity {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn trimmed_text(&self) -> &str {
        self.text.trim()
    }
}

impl From<&str> for SectionIdentity {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for SectionIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_identity_yields_its_text_with_and_without_the_blanks_around_it() {
        let text = " hfoo ";

        let identity = SectionIdentity::from(text);

        assert_eq!(identity.text(), " hfoo ");
        assert_eq!(identity.trimmed_text(), "hfoo");
        assert_eq!(identity.to_string(), " hfoo ");
    }
}
