use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::section_values::SectionValues;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::coordinate::Coordinate;
use extraction_core_section::Section;
use extraction_core_section::assignments::assignment::value::Value;
use extraction_core_section::text::{HeaderSyntax, SectionedText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandButton {
    pub position: Option<Coordinate>,
    pub icon: Option<String>,
    pub tip: Option<String>,
    pub ubertip: Option<String>,
}

impl Layer for CommandButton {
    type Layer = DomainLayer;
}

impl ValueObject for CommandButton {}

impl CommandButton {
    fn maybe_last_text(section: &Section, key_text: &str) -> Option<String> {
        section
            .filter_values(&[key_text])
            .map(Value::strip_quotes)
            .rfind(|text| !text.is_empty())
            .map(String::from)
    }
}

impl From<&Section> for CommandButton {
    fn from(section: &Section) -> Self {
        let position = section
            .filter_values(&["buttonpos"])
            .next_back()
            .into_iter()
            .flat_map(|value| value.text().parse())
            .next();
        let icon = section
            .filter_values(&["art"])
            .map(Value::text)
            .rfind(|text| !text.is_empty())
            .map(String::from);
        Self {
            position,
            icon,
            tip: Self::maybe_last_text(section, "tip"),
            ubertip: Self::maybe_last_text(section, "ubertip"),
        }
    }
}

impl Entry for CommandButton {
    fn merge_entry(self, supplement: Self) -> Self {
        Self {
            position: self.position.or(supplement.position),
            icon: self.icon.or(supplement.icon),
            tip: self.tip.or(supplement.tip),
            ubertip: self.ubertip.or(supplement.ubertip),
        }
    }
}

impl Rule for Entries<CommandButton> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        match path.file_name() {
            "commandfunc.txt" => path.is_base_file(),
            "commandstrings.txt" => path.is_english_file(),
            _ => false,
        }
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        SectionedText::from((text, HeaderSyntax::LineEnd))
            .join_preamble()
            .sections()
            .rev()
            .map(|section| {
                let identity_text = String::from(section.identity().trimmed_text());
                (identity_text, CommandButton::from(section))
            })
            .filter(|(_, button)| *button != CommandButton::default())
            .collect()
    }

    fn merge_file(self, supplement: Self) -> Self {
        self.merge_entries(supplement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/commandfunc.txt";

        pub(super) fn buttons_factory(text: &str) -> Entries<CommandButton> {
            let source_file = source_file_factory(PATH, text);
            Entries::parse_file(&source_file)
        }
    }

    #[test]
    fn a_base_file_and_an_english_file_state_the_buttons_of_commands() {
        let paths = [
            fixture::PATH,
            "x/enus.w3mod:units/commandstrings.txt",
            "x/enus.w3mod:units/commandfunc.txt",
            "x/zhcn.w3mod:units/commandstrings.txt",
            "war3.w3mod:units/itemfunc.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<CommandButton>::recognizes_path);

        assert_eq!(flags, [true, true, false, false, false]);
    }

    #[test]
    fn the_last_value_of_a_section_wins_and_an_empty_text_is_none() {
        let text = r#"[CmdMove]
Buttonpos=1,1
Buttonpos=0,0
Art=CommandMove
Art=
Tip="Move"
Tip=""
Ubertip="Orders, "all" of them""#;

        let buttons = fixture::buttons_factory(text);

        let expectation = CommandButton {
            position: "0,0".parse().ok(),
            icon: Some(String::from("CommandMove")),
            tip: Some(String::from("Move")),
            ubertip: Some(String::from(r#"Orders, "all" of them"#)),
        };
        assert_eq!(buttons.maybe_entry("CmdMove"), Some(&expectation));
    }

    #[test]
    fn the_first_section_with_a_button_wins() {
        let text = "[CmdMove]\nButtonpos=0,0\nButtonpos=9,9\n[CmdMove]\nTip=Move\n[CmdMove]\nTip=Stop\n";

        let buttons = fixture::buttons_factory(text);

        let expectation = CommandButton {
            tip: Some(String::from("Move")),
            ..CommandButton::default()
        };
        assert_eq!(buttons.maybe_entry("CmdMove"), Some(&expectation));
    }

    #[test]
    fn a_supplement_adds_what_a_button_lacks() {
        let buttons = fixture::buttons_factory("[CmdMove]\nTip=Move\n");
        let supplement = fixture::buttons_factory("[CmdMove]\nTip=Stop\nArt=CommandMove\n");

        let result = buttons.merge_file(supplement);

        let expectation = CommandButton {
            icon: Some(String::from("CommandMove")),
            tip: Some(String::from("Move")),
            ..CommandButton::default()
        };
        assert_eq!(result.maybe_entry("CmdMove"), Some(&expectation));
    }
}
