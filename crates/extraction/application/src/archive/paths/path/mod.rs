use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::ffi::OsStr;
use std::fmt;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ArchivePath {
    text: String,
}

impl Layer for ArchivePath {
    type Layer = ApplicationLayer;
}

impl ArchivePath {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn file_name(&self) -> &str {
        Path::new(&self.text)
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or(&self.text)
    }
}

impl From<String> for ArchivePath {
    fn from(text: String) -> Self {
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

    #[test]
    fn a_path_contains_slashes_alone() {
        let texts = [r"path\to\file.slk", "path/to/file.slk", r"a/b\c/d"];

        let archive_paths = texts.map(|text| ArchivePath::from(String::from(text)));

        let path_texts = archive_paths.each_ref().map(ArchivePath::text);
        assert_eq!(
            path_texts,
            ["path/to/file.slk", "path/to/file.slk", "a/b/c/d"]
        );
    }

    #[test]
    fn the_name_of_a_file_is_the_last_segment_of_its_path() {
        let texts = ["path/to/file.slk", "file.slk", ""];

        let archive_paths = texts.map(|text| ArchivePath::from(String::from(text)));

        let file_names = archive_paths.each_ref().map(ArchivePath::file_name);
        assert_eq!(file_names, ["file.slk", "file.slk", ""]);
    }
}
