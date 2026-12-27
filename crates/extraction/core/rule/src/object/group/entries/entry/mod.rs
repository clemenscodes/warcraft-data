use crate::archive_path::ArchivePath;
use crate::entries::Entries;
use crate::object::group::ObjectGroup;
use extraction_core_section::text::SourceText;

pub trait GroupEntry: Sized {
    fn recognizes_group(path: &ArchivePath, group: ObjectGroup) -> bool;

    fn parse_entries(source_text: &SourceText) -> Entries<Self>;
}
