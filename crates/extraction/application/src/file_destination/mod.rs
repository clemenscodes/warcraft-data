pub mod path;

use crate::content::FileContent;
use domain_driven_design_application::port::DrivenPort;
use path::DestinationPath;

pub trait FileDestination: DrivenPort {
    type FileDestinationError;

    fn try_write_file(
        &self,
        destination_path: &DestinationPath,
        content: &FileContent,
    ) -> Result<(), Self::FileDestinationError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::content::FileContent;
        use crate::file_destination::path::DestinationPath;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::cell::RefCell;
        use std::collections::BTreeMap;

        #[derive(Default)]
        pub(crate) struct FileDestination {
            pub(crate) error: Option<String>,
            files: RefCell<BTreeMap<DestinationPath, FileContent>>,
        }

        impl FileDestination {
            pub(crate) fn files(&self) -> Vec<(String, Vec<u8>)> {
                self.files
                    .borrow()
                    .iter()
                    .map(|(path, content)| (path.to_string(), content.bytes().to_vec()))
                    .collect()
            }
        }

        impl Layer for FileDestination {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for FileDestination {}

        impl Port for FileDestination {}

        impl DrivenPort for FileDestination {}

        impl crate::file_destination::FileDestination for FileDestination {
            type FileDestinationError = String;

            fn try_write_file(
                &self,
                destination_path: &DestinationPath,
                content: &FileContent,
            ) -> Result<(), Self::FileDestinationError> {
                match &self.error {
                    Some(error) => Err(error.clone()),
                    None => {
                        self.files
                            .borrow_mut()
                            .insert(destination_path.clone(), content.clone());
                        Ok(())
                    }
                }
            }
        }
    }
}
