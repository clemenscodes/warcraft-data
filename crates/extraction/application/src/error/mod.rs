use crate::archive::paths::path::ArchivePath;
use crate::file_destination::path::DestinationPath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExtractionError<ArchiveError, ImageEncoderError, FileDestinationError> {
    ArchiveIndex {
        error: ArchiveError,
    },
    ArchiveFile {
        archive_path: ArchivePath,
        error: ArchiveError,
    },
    ImageEncoder {
        archive_path: ArchivePath,
        error: ImageEncoderError,
    },
    FileDestination {
        destination_path: DestinationPath,
        error: FileDestinationError,
    },
}

impl<ArchiveError, ImageEncoderError, FileDestinationError> Layer
    for ExtractionError<ArchiveError, ImageEncoderError, FileDestinationError>
{
    type Layer = ApplicationLayer;
}

impl<ArchiveError, ImageEncoderError, FileDestinationError> fmt::Display
    for ExtractionError<ArchiveError, ImageEncoderError, FileDestinationError>
where
    ArchiveError: fmt::Display,
    ImageEncoderError: fmt::Display,
    FileDestinationError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArchiveIndex { error } => {
                write!(formatter, "the archive lists no paths: {error}")
            }
            Self::ArchiveFile {
                archive_path,
                error,
            } => write!(formatter, "the archive yields no {archive_path}: {error}"),
            Self::ImageEncoder {
                archive_path,
                error,
            } => write!(
                formatter,
                "the image {archive_path} cannot be encoded: {error}"
            ),
            Self::FileDestination {
                destination_path,
                error,
            } => write!(formatter, "{destination_path} cannot be created: {error}"),
        }
    }
}

impl<ArchiveError, ImageEncoderError, FileDestinationError> core::error::Error
    for ExtractionError<ArchiveError, ImageEncoderError, FileDestinationError>
where
    ArchiveError: fmt::Debug + fmt::Display,
    ImageEncoderError: fmt::Debug + fmt::Display,
    FileDestinationError: fmt::Debug + fmt::Display,
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_names_its_path_and_the_error_of_its_port() {
        let archive_path = ArchivePath::from(String::from("a.dds"));
        let destination_path = DestinationPath::from(&archive_path);
        let errors: [ExtractionError<&str, &str, &str>; 4] = [
            ExtractionError::ArchiveIndex { error: "closed" },
            ExtractionError::ArchiveFile {
                archive_path: archive_path.clone(),
                error: "absent",
            },
            ExtractionError::ImageEncoder {
                archive_path,
                error: "too large",
            },
            ExtractionError::FileDestination {
                destination_path,
                error: "full",
            },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the archive lists no paths: closed",
            "the archive yields no a.dds: absent",
            "the image a.dds cannot be encoded: too large",
            "a.dds cannot be created: full",
        ];
        assert_eq!(texts, expectation);
    }
}
