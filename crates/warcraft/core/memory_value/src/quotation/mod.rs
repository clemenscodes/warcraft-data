use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Quotation {
    text: String,
}

impl Layer for Quotation {
    type Layer = DomainLayer;
}

impl ValueObject for Quotation {}

impl From<String> for Quotation {
    fn from(text: String) -> Self {
        let mut quotation = String::from('"');
        for character in text.chars() {
            match character {
                '"' => quotation.push_str(r#"\""#),
                '\\' => quotation.push_str(r"\\"),
                '\n' => quotation.push_str(r"\n"),
                '\r' => quotation.push_str(r"\r"),
                '\t' => quotation.push_str(r"\t"),
                '\u{8}' => quotation.push_str(r"\b"),
                '\u{C}' => quotation.push_str(r"\f"),
                '\0'..=' ' if character != ' ' => {
                    let code = u32::from(character);
                    let escape = format!("\\u{code:04x}");
                    quotation.push_str(&escape);
                }
                _ => quotation.push(character),
            }
        }
        quotation.push('"');
        Self { text: quotation }
    }
}

impl fmt::Display for Quotation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quotation_reads_as_json_writes_its_text() {
        let characters = ('\0'..='\u{FF}').chain(['\u{2028}', '\u{FFFD}', '\u{1F600}']);
        let text = String::from_iter(characters);

        let quotation = Quotation::from(text.clone());

        let expectation = serde_json::to_string_pretty(&text).unwrap();
        assert_eq!(quotation.to_string(), expectation);
    }
}
