#![no_std]

extern crate alloc;

pub mod ability;
pub mod archive_path;
pub mod command_button;
pub mod constants;
pub mod entries;
pub mod game_data;
pub mod hotkey;
pub mod icons;
pub mod item;
mod list_text;
pub mod object;
pub mod race_prefix;
mod row_cells;
mod section_values;
pub mod source_file;
pub mod thousandths;
pub mod unit;
pub mod upgrade;

use archive_path::ArchivePath;
use source_file::SourceFile;

pub trait Rule: Default {
    fn recognizes_path(path: &ArchivePath) -> bool;

    fn parse_file(source_file: &SourceFile) -> Self;

    fn merge_file(self, supplement: Self) -> Self;

    fn accepts_path(&self, path: &ArchivePath) -> bool {
        Self::recognizes_path(path)
    }

    fn append_file(self, source_file: &SourceFile) -> Self {
        let path = source_file.path();
        if Self::recognizes_path(path) {
            let supplement = Self::parse_file(source_file);
            self.merge_file(supplement)
        } else {
            self
        }
    }
}
