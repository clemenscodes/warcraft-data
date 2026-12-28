mod error;

use clap::Args;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use error::InstallationError;
use extraction_infrastructure_archive_casc::Archive;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct StorageDirectory {
    path: PathBuf,
}

impl Layer for StorageDirectory {
    type Layer = PresentationLayer;
}

impl FromStr for StorageDirectory {
    type Err = InstallationError;

    fn from_str(path_text: &str) -> Result<Self, Self::Err> {
        let path = PathBuf::from(path_text);
        if !path.exists() {
            Err(InstallationError::Absence { path })
        } else if path.is_dir() {
            Ok(Self { path })
        } else {
            Err(InstallationError::FileType { path })
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Args)]
pub(crate) struct Installation {
    #[arg(
        short = 'c',
        long = "casc",
        env = "W3_CASC",
        value_name = "PATH",
        help = "The directory Data of an installed game"
    )]
    storage_directory: StorageDirectory,
}

impl Layer for Installation {
    type Layer = PresentationLayer;
}

impl Installation {
    pub(crate) fn try_open_archive(&self) -> Result<Archive, InstallationError> {
        let path = &self.storage_directory.path;
        Archive::try_from(path.as_path()).map_err(|error| InstallationError::Storage {
            path: path.clone(),
            error,
        })
    }
}
