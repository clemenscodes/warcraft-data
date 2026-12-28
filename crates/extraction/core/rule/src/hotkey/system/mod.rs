use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::section_values::SectionValues;
use crate::source_file::SourceFile;
use alloc::string::ToString;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_record::system_hotkey::SystemHotkeyClass;
use extraction_core_record::system_hotkey::SystemHotkeyRecord;
use extraction_core_record::system_hotkey::modifier::HotkeyModifier;
use extraction_core_section::Section;
use extraction_core_section::text::{HeaderSyntax, SectionedText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SystemHotkeys {
    records: Vec<SystemHotkeyRecord>,
}

impl Layer for SystemHotkeys {
    type Layer = DomainLayer;
}

impl ValueObject for SystemHotkeys {}

impl SystemHotkeys {
    pub fn records(&self) -> &[SystemHotkeyRecord] {
        &self.records
    }

    fn maybe_class(section: &Section) -> Option<SystemHotkeyClass> {
        let classes = section.assignments().into_iter().flat_map(|assignment| {
            match assignment.key().lowercase_text().trim() {
                "menucommand" => Some(SystemHotkeyClass::Menu),
                "ctrlgroupcommand" => Some(SystemHotkeyClass::ControlGroup),
                "gamecommand" => Some(SystemHotkeyClass::Game),
                "cameracommand" => Some(SystemHotkeyClass::Camera),
                "observercommand" => Some(SystemHotkeyClass::Observer),
                "replaycommand" => Some(SystemHotkeyClass::Replay),
                _ => None,
            }
        });
        classes.last()
    }

    fn maybe_record(section: &Section) -> Option<SystemHotkeyRecord> {
        let class = Self::maybe_class(section)?;
        let default_key_code = section
            .filter_values(&["hotkey"])
            .flat_map(|value| value.text().parse())
            .last()?;
        let default_modifier = section
            .filter_values(&["modifier"])
            .next_back()
            .into_iter()
            .flat_map(|value| HotkeyModifier::try_from(value.text()))
            .next()
            .unwrap_or_default();
        let comment = section
            .maybe_remark()
            .map(ToString::to_string)
            .unwrap_or_default();
        Some(SystemHotkeyRecord {
            section: RecordIdentity::from(section.identity().text()),
            comment,
            default_key_code,
            default_modifier,
            class,
        })
    }
}

impl Rule for SystemHotkeys {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_text = path.text().to_ascii_lowercase();
        lowercase_text == "war3.w3mod:customkeys.txt"
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        let records = SectionedText::from((text, HeaderSyntax::LineEnd))
            .sections()
            .flat_map(Self::maybe_record)
            .collect();
        Self { records }
    }

    fn merge_file(self, supplement: Self) -> Self {
        supplement
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;
    use alloc::format;
    use alloc::string::String;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:CustomKeys.txt";

        pub(super) fn system_hotkeys_factory(text: &str) -> SystemHotkeys {
            let source_file = source_file_factory(PATH, text);
            SystemHotkeys::parse_file(&source_file)
        }
    }

    #[test]
    fn the_shipped_file_alone_states_the_system_hotkeys() {
        let paths = [fixture::PATH, "war3.w3mod:units/customkeys.txt"].map(ArchivePath::from);

        let flags = paths.each_ref().map(SystemHotkeys::recognizes_path);

        assert_eq!(flags, [true, false]);
    }

    #[test]
    fn a_section_states_the_key_the_modifier_and_the_class_of_a_hotkey() {
        let text = "// Quick save\n[qsav]\nMenuCommand=1\nHotkey=117\nHotkey=x\nModifier=Ctrl\n\
                    [hero]\nGameCommand=1\nHotkey=112\nModifier=unknown\n";

        let system_hotkeys = fixture::system_hotkeys_factory(text);

        let expectation = [
            SystemHotkeyRecord {
                section: RecordIdentity::from("qsav"),
                comment: String::from("Quick save"),
                default_key_code: 117,
                default_modifier: HotkeyModifier::Control,
                class: SystemHotkeyClass::Menu,
            },
            SystemHotkeyRecord {
                section: RecordIdentity::from("hero"),
                comment: String::new(),
                default_key_code: 112,
                default_modifier: HotkeyModifier::Absence,
                class: SystemHotkeyClass::Game,
            },
        ];
        assert_eq!(system_hotkeys.records(), expectation);
    }

    #[test]
    fn every_class_has_a_key_of_its_own() {
        let class_keys = [
            "MenuCommand",
            "CtrlGroupCommand",
            "GameCommand",
            "CameraCommand",
            "ObserverCommand",
            "ReplayCommand",
        ];
        let text = class_keys
            .map(|class_key| format!("[a]\n{class_key}=1\nHotkey=1\n"))
            .concat();

        let system_hotkeys = fixture::system_hotkeys_factory(&text);

        let classes: Vec<SystemHotkeyClass> = system_hotkeys
            .records()
            .iter()
            .map(|record| record.class)
            .collect();
        let expectation = [
            SystemHotkeyClass::Menu,
            SystemHotkeyClass::ControlGroup,
            SystemHotkeyClass::Game,
            SystemHotkeyClass::Camera,
            SystemHotkeyClass::Observer,
            SystemHotkeyClass::Replay,
        ];
        assert_eq!(classes, expectation);
    }

    #[test]
    fn a_section_without_a_class_or_without_a_key_states_nothing() {
        let text = "[AHbz]\nHotkey=66\n[qsav]\nMenuCommand=1\nHotkey=F6\n";

        let system_hotkeys = fixture::system_hotkeys_factory(text);

        assert_eq!(system_hotkeys, SystemHotkeys::default());
    }

    #[test]
    fn the_last_file_replaces_the_system_hotkeys() {
        let system_hotkeys = fixture::system_hotkeys_factory("[a]\nGameCommand=1\nHotkey=1\n");
        let supplement = fixture::system_hotkeys_factory("[b]\nGameCommand=1\nHotkey=2\n");

        let result = system_hotkeys.merge_file(supplement.clone());

        assert_eq!(result, supplement);
    }
}
