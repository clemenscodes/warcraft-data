use crate::entries::Entries;
use alloc::format;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_section::assignments::assignment::value::Value;
use extraction_core_section::text::{HeaderSyntax, SectionedText, SourceText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Icons {
    paths: Entries<String>,
}

impl Layer for Icons {
    type Layer = DomainLayer;
}

impl ValueObject for Icons {}

impl Icons {
    pub fn maybe_path(&self, identity_text: &str) -> Option<&str> {
        self.paths
            .maybe_similar_entry(identity_text)
            .map(String::as_str)
    }
}

impl From<(&SourceText, &str)> for Icons {
    fn from((source_text, key_text): (&SourceText, &str)) -> Self {
        let stripped_text = source_text.clone().strip_byte_order_mark();
        let sectioned_text = SectionedText::from((&stripped_text, HeaderSyntax::ClosingBracket));
        let standard_key = format!("{key_text}:sd");
        let paths = sectioned_text
            .join_preamble()
            .sections()
            .scan(None, |surplus_value: &mut Option<&Value>, section| {
                let assignments = section.assignments();
                let value = assignments.maybe_last_value(key_text);
                let standard_value = assignments
                    .maybe_last_value(&standard_key)
                    .or(*surplus_value);
                *surplus_value = value.and(standard_value);
                let path = value.or(standard_value).map(Value::parse_first_path);
                let identity_text = String::from(section.identity().text());
                Some((identity_text, path))
            })
            .flat_map(|(identity_text, path)| path.map(|path| (identity_text, path)))
            .collect();
        Self { paths }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

        pub(super) fn icons_factory(text: &str) -> Icons {
            let source_text = SourceText::from(text);
            Icons::from((&source_text, "Art"))
        }
    }

    #[test]
    fn an_icon_wins_over_its_standard_definition() {
        let text = r"[hpea]
Art=ReplaceableTextures\CommandButtons\BTNPeasant.blp
Art:sd=ReplaceableTextures\CommandButtons\BTNPeasantSD.blp
";

        let icons = fixture::icons_factory(text);

        let expectation = "ReplaceableTextures/CommandButtons/BTNPeasant.blp";
        assert_eq!(icons.maybe_path("hpea"), Some(expectation));
        assert_eq!(icons.maybe_path("HPEA"), Some(expectation));
    }

    #[test]
    fn a_section_without_an_icon_has_that_of_its_standard_definition() {
        let text = r"[hpea]
Art:sd=ReplaceableTextures\CommandButtons\BTNPeasantSD.blp
";

        let icons = fixture::icons_factory(text);

        let expectation = "ReplaceableTextures/CommandButtons/BTNPeasantSD.blp";
        assert_eq!(icons.maybe_path("hpea"), Some(expectation));
    }

    #[test]
    fn a_section_without_any_icon_has_no_entry() {
        let text = "[hpea]\nOther=value\n";

        let icons = fixture::icons_factory(text);

        assert_eq!(icons, Icons::default());
    }

    #[test]
    fn the_byte_order_mark_belongs_to_no_section() {
        let text = "\u{FEFF}[hpea] remark\nArt=a\\b.blp,c.blp\n";

        let icons = fixture::icons_factory(text);

        assert_eq!(icons.maybe_path("hpea"), Some("a/b.blp"));
    }

    #[test]
    fn a_surplus_standard_definition_belongs_to_the_next_section_without_an_icon() {
        let text = "[a]\nArt=1\nArt:sd=2\n[b]\nArt=3\n[c]\nTip=4\n[d]\nTip=5\n";

        let icons = fixture::icons_factory(text);

        let paths = ["a", "b", "c", "d"].map(|identity_text| icons.maybe_path(identity_text));
        assert_eq!(paths, [Some("1"), Some("3"), Some("2"), None]);
    }
}
