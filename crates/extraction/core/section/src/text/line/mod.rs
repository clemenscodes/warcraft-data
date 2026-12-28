use super::HeaderSyntax;
use crate::assignments::assignment::Assignment;
use crate::identity::SectionIdentity;
use crate::remark::Remark;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const CLOSING_BRACKET: char = ']';
const EQUALS_SIGN: char = '=';
const OPENING_BRACKET: char = '[';
const REMARK_PREFIX: &str = "//";
const SEMICOLON: char = ';';
const SLASH: char = '/';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Line {
    Header { section_identity: SectionIdentity },
    OpenHeader,
    Remark { remark: Remark },
    Assignment { assignment: Assignment },
    Blank,
}

impl Layer for Line {
    type Layer = DomainLayer;
}

impl ValueObject for Line {}

impl From<(&str, HeaderSyntax)> for Line {
    fn from((text, header_syntax): (&str, HeaderSyntax)) -> Self {
        let trimmed_text = text.trim();
        if let Some(remark_text) = trimmed_text.strip_prefix(REMARK_PREFIX) {
            return Self::from(Remark::from(remark_text));
        }
        if trimmed_text.starts_with(SEMICOLON) {
            return Self::Blank;
        }
        let Some(header_text) = trimmed_text.strip_prefix(OPENING_BRACKET) else {
            return Self::from(trimmed_text);
        };
        let identity_text = match header_syntax {
            HeaderSyntax::LineEnd => header_text.strip_suffix(CLOSING_BRACKET),
            HeaderSyntax::ClosingBracket | HeaderSyntax::OpeningBracket => header_text
                .split_once(CLOSING_BRACKET)
                .map(|(identity_text, _)| identity_text),
        };
        match (identity_text, header_syntax) {
            (Some(identity_text), _) => {
                let section_identity = SectionIdentity::from(identity_text);
                Self::Header { section_identity }
            }
            (None, HeaderSyntax::OpeningBracket) => Self::OpenHeader,
            (None, HeaderSyntax::LineEnd | HeaderSyntax::ClosingBracket) => {
                Self::from(trimmed_text)
            }
        }
    }
}

impl From<Remark> for Line {
    fn from(remark: Remark) -> Self {
        let text = remark.text();
        if text.is_empty() || text.starts_with(SLASH) {
            Self::Blank
        } else {
            Self::Remark { remark }
        }
    }
}

impl From<&str> for Line {
    fn from(text: &str) -> Self {
        match text.split_once(EQUALS_SIGN) {
            Some((key_text, value_text)) => {
                let assignment = Assignment::from((key_text, value_text));
                Self::Assignment { assignment }
            }
            None => Self::Blank,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_of_an_assignment_starts_after_the_first_equals_sign() {
        let text = "  Tip=a=b  ";

        let line = Line::from((text, HeaderSyntax::LineEnd));

        let assignment = Assignment::from(("Tip", "a=b"));
        assert_eq!(line, Line::Assignment { assignment });
    }
}
