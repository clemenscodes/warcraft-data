use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::hotkey::file::FileHotkeys;
use crate::source_file::SourceFile;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const ENGLISH_PREFIX: &str = "war3.w3mod:_locales/enus.w3mod:units/";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LocalizedHotkeys {
    file_hotkeys: FileHotkeys,
}

impl Layer for LocalizedHotkeys {
    type Layer = DomainLayer;
}

impl ValueObject for LocalizedHotkeys {}

impl LocalizedHotkeys {
    pub fn file_hotkeys(&self) -> &FileHotkeys {
        &self.file_hotkeys
    }
}

impl Rule for LocalizedHotkeys {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_text = path.text().to_ascii_lowercase();
        lowercase_text.starts_with(ENGLISH_PREFIX) && lowercase_text.ends_with("strings.txt")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let file_hotkeys = FileHotkeys::from(source_file.text());
        Self { file_hotkeys }
    }

    fn merge_file(self, supplement: Self) -> Self {
        let file_hotkeys = self.file_hotkeys.merge_hotkeys(supplement.file_hotkeys);
        Self { file_hotkeys }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;

    const PATH: &str = "war3.w3mod:_locales/enus.w3mod:units/humanabilitystrings.txt";

    #[test]
    fn the_english_files_alone_state_the_localized_hotkeys() {
        let paths = [
            "war3.w3mod:CustomKeys.txt",
            r"War3.w3mod:_locales\enUS.w3mod:units\HumanAbilityStrings.txt",
            "war3.w3mod:_locales/zhcn.w3mod:units/humanabilitystrings.txt",
            "war3.w3mod:_locales/enus.w3mod:units/readme.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(LocalizedHotkeys::recognizes_path);

        assert_eq!(flags, [false, true, false, false]);
    }

    #[test]
    fn the_hotkeys_of_the_last_file_win_over_those_of_the_first() {
        let hotkey_file = source_file_factory(PATH, "[AHbz]\nHotkey=B\nUnhotkey=U\n");
        let supplement_file = source_file_factory(PATH, "[AHbz]\nHotkey=C\n");
        let hotkeys = LocalizedHotkeys::parse_file(&hotkey_file);
        let supplement = LocalizedHotkeys::parse_file(&supplement_file);

        let result = hotkeys.merge_file(supplement);

        let source_file = source_file_factory(PATH, "[AHbz]\nHotkey=C\nUnhotkey=U\n");
        let expectation = LocalizedHotkeys::parse_file(&source_file);
        assert_eq!(result, expectation);
        assert_eq!(result.file_hotkeys().hotkeys().entry_count(), 1);
    }
}
