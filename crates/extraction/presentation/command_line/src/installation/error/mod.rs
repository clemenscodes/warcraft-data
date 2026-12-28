use domain_driven_design_application::layer::{Layer, PresentationLayer};
use extraction_infrastructure_archive_casc::ArchiveError;
use std::fmt;
use std::path::PathBuf;

const SUGGESTION: &str = "\
To fix: set W3_CASC=<path to 'Warcraft III/Data'>
     or pass --casc <PATH>
Typical locations:
  Windows: C:\\Program Files (x86)\\Warcraft III\\Data
  Wine:    <WINEPREFIX>/drive_c/Program Files (x86)/Warcraft III/Data";

#[derive(Debug)]
pub(crate) enum InstallationError {
    Absence { path: PathBuf },
    FileType { path: PathBuf },
    Storage { path: PathBuf, error: ArchiveError },
}

impl Layer for InstallationError {
    type Layer = PresentationLayer;
}

impl fmt::Display for InstallationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absence { path } => write!(
                formatter,
                "the storage of the game does not exist: {}\n{SUGGESTION}",
                path.display()
            ),
            Self::FileType { path } => write!(
                formatter,
                "the storage of the game is not a directory: {}\n{SUGGESTION}",
                path.display()
            ),
            Self::Storage { path, error } => write!(
                formatter,
                "no storage of Warcraft III was opened in {}: {error}\n\
                 The directory Data of an installed game was expected there.\n{SUGGESTION}",
                path.display()
            ),
        }
    }
}

impl core::error::Error for InstallationError {}
