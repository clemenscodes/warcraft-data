use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Remark {
    text: String,
}

impl Layer for Remark {
    type Layer = DomainLayer;
}

impl ValueObject for Remark {}

impl Remark {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<&str> for Remark {
    fn from(text: &str) -> Self {
        let text = String::from(text.trim());
        Self { text }
    }
}

impl fmt::Display for Remark {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remark_is_its_text_without_the_blanks_around_it() {
        let text = " Select Hero 1 ";

        let remark = Remark::from(text);

        assert_eq!(remark.text(), "Select Hero 1");
        assert_eq!(remark.to_string(), "Select Hero 1");
    }
}
