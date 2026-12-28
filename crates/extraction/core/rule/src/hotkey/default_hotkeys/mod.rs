use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::hotkey::file::FileHotkeys;
use crate::source_file::SourceFile;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct DefaultHotkeys {
    file_hotkeys: FileHotkeys,
}

impl Layer for DefaultHotkeys {
    type Layer = DomainLayer;
}

impl ValueObject for DefaultHotkeys {}

impl DefaultHotkeys {
    pub fn file_hotkeys(&self) -> &FileHotkeys {
        &self.file_hotkeys
    }
}

impl Rule for DefaultHotkeys {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_text = path.text().to_ascii_lowercase();
        lowercase_text == "war3.w3mod:customkeys.txt"
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let file_hotkeys = FileHotkeys::from(source_file.text());
        Self { file_hotkeys }
    }

    fn merge_file(self, supplement: Self) -> Self {
        supplement
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;

    const PATH: &str = "war3.w3mod:customkeys.txt";

    #[test]
    fn the_shipped_file_alone_states_the_default_hotkeys() {
        let paths = [
            "war3.w3mod:CustomKeys.txt",
            r"War3.w3mod:_locales\enUS.w3mod:units\HumanAbilityStrings.txt",
            "war3.w3mod:_locales/zhcn.w3mod:units/humanabilitystrings.txt",
            "war3.w3mod:_locales/enus.w3mod:units/readme.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(DefaultHotkeys::recognizes_path);

        assert_eq!(flags, [true, false, false, false]);
    }

    #[test]
    fn the_hotkeys_of_the_last_file_replace_those_of_the_first() {
        let hotkey_file = source_file_factory(PATH, "[AHbz]\nHotkey=B\nUnhotkey=U\n");
        let supplement_file = source_file_factory(PATH, "[AHbz]\nHotkey=C\n");
        let hotkeys = DefaultHotkeys::parse_file(&hotkey_file);
        let supplement = DefaultHotkeys::parse_file(&supplement_file);

        let result = hotkeys.merge_file(supplement.clone());

        assert_eq!(result, supplement);
        assert_eq!(result.file_hotkeys().hotkeys().entry_count(), 1);
    }
}
