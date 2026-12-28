use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const BASE_DIRECTORY: &str = "war3.w3mod:units";
const ENGLISH_DIRECTORY: &str = "enus.w3mod:units";
const GAME_PREFIX: &str = "war3.w3mod:";
const OBSOLETE_PREFIX: &str = "notused_";
const UNIT_DIRECTORY: &str = "w3mod:units/";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ArchivePath {
    text: String,
}

impl Layer for ArchivePath {
    type Layer = DomainLayer;
}

impl ValueObject for ArchivePath {}

impl ArchivePath {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn file_name(&self) -> &str {
        self.text.rsplit('/').next().unwrap_or(&self.text)
    }

    pub fn is_base_file(&self) -> bool {
        self.text.starts_with(BASE_DIRECTORY)
    }

    pub fn is_english_file(&self) -> bool {
        self.text.contains(ENGLISH_DIRECTORY)
    }

    pub fn is_obsolete_file(&self) -> bool {
        let lowercase_name = self.file_name().to_ascii_lowercase();
        lowercase_name.starts_with(OBSOLETE_PREFIX)
    }

    pub fn is_balance_file(&self) -> bool {
        self.text.starts_with(GAME_PREFIX)
            && self.text.contains(UNIT_DIRECTORY)
            && !self.is_obsolete_file()
    }
}

impl From<&str> for ArchivePath {
    fn from(text: &str) -> Self {
        let text = text.replace('\\', "/");
        Self { text }
    }
}

impl fmt::Display for ArchivePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_file_name_of_a_path_follows_its_last_slash() {
        let paths = ["path/to/file.slk", "file.slk", ""].map(ArchivePath::from);

        let file_names = paths.each_ref().map(ArchivePath::file_name);

        assert_eq!(file_names, ["file.slk", "file.slk", ""]);
    }

    #[test]
    fn a_path_contains_slashes_alone() {
        let texts = [r"path\to\file.slk", "path/to/file.slk", r"a/b\c/d"];

        let path_texts = texts.map(|text| ArchivePath::from(text).to_string());

        let expectation = ["path/to/file.slk", "path/to/file.slk", "a/b/c/d"];
        assert_eq!(path_texts, expectation);
    }

    #[test]
    fn a_base_file_belongs_to_no_overlay_of_the_balance() {
        let paths = [
            "war3.w3mod:units/unitbalance.slk",
            "war3.w3mod:_balance/custom_v1.w3mod:units/unitbalance.slk",
            "other.w3mod:units/unitbalance.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(ArchivePath::is_base_file);

        assert_eq!(flags, [true, false, false]);
    }

    #[test]
    fn a_balance_file_is_a_base_file_or_belongs_to_an_overlay() {
        let paths = [
            "war3.w3mod:units/unitabilities.slk",
            "war3.w3mod:_balance/melee_v0.w3mod:units/unitabilities.slk",
            "war3.w3mod:_balance/melee_v0.w3mod:units/NotUsed_unitabilities.slk",
            "war3.w3mod:scripts/unitabilities.slk",
            "other.w3mod:_balance/custom_v1.w3mod:units/unitabilities.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(ArchivePath::is_balance_file);

        assert_eq!(flags, [true, true, false, false, false]);
    }

    #[test]
    fn an_english_file_belongs_to_the_english_language() {
        let paths = [
            "x/enus.w3mod:units/humanunitstrings.txt",
            "x/zhcn.w3mod:units/humanunitstrings.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(ArchivePath::is_english_file);

        assert_eq!(flags, [true, false]);
    }
}
