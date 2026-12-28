pub mod paths;

use crate::content::FileContent;
use domain_driven_design_application::port::DrivenPort;
use paths::ArchivePaths;
use paths::path::ArchivePath;

pub trait Archive: DrivenPort {
    type ArchiveError;

    fn try_list_paths(&self) -> Result<ArchivePaths, Self::ArchiveError>;

    fn try_read_file(&self, archive_path: &ArchivePath) -> Result<FileContent, Self::ArchiveError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::archive::paths::ArchivePaths;
        use crate::archive::paths::path::ArchivePath;
        use crate::content::FileContent;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::collections::BTreeMap;

        pub(crate) struct Archive {
            files: BTreeMap<ArchivePath, Option<FileContent>>,
        }

        impl Layer for Archive {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Archive {}

        impl Port for Archive {}

        impl DrivenPort for Archive {}

        impl crate::archive::Archive for Archive {
            type ArchiveError = String;

            fn try_list_paths(&self) -> Result<ArchivePaths, Self::ArchiveError> {
                if self.files.is_empty() {
                    Err(String::from("the archive is empty"))
                } else {
                    Ok(self.files.keys().cloned().collect())
                }
            }

            fn try_read_file(
                &self,
                archive_path: &ArchivePath,
            ) -> Result<FileContent, Self::ArchiveError> {
                self.files
                    .get(archive_path)
                    .cloned()
                    .flatten()
                    .ok_or(String::from("the file is absent"))
            }
        }

        impl<const LENGTH: usize> From<[(&str, Option<Vec<u8>>); LENGTH]> for Archive {
            fn from(files: [(&str, Option<Vec<u8>>); LENGTH]) -> Self {
                let files = files
                    .into_iter()
                    .map(|(text, bytes)| {
                        let archive_path = ArchivePath::from(String::from(text));
                        (archive_path, bytes.map(FileContent::from))
                    })
                    .collect();
                Self { files }
            }
        }
    }
}
