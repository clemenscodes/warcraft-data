use crate::aggregator::aggregation::AggregationError;
use crate::aggregator::source_file::SourceFileError;
use crate::archive::paths::path::ArchivePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AggregatorError<ArchiveError, CatalogDestinationError> {
    ArchiveIndex {
        error: ArchiveError,
    },
    ArchiveFile {
        archive_path: ArchivePath,
        error: ArchiveError,
    },
    SourceFile {
        error: SourceFileError,
    },
    Aggregation {
        error: AggregationError,
    },
    CatalogDestination {
        error: CatalogDestinationError,
    },
}

impl<ArchiveError, CatalogDestinationError> Layer
    for AggregatorError<ArchiveError, CatalogDestinationError>
{
    type Layer = ApplicationLayer;
}

impl<ArchiveError, CatalogDestinationError> fmt::Display
    for AggregatorError<ArchiveError, CatalogDestinationError>
where
    ArchiveError: fmt::Display,
    CatalogDestinationError: fmt::Display,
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
            Self::SourceFile { error } => fmt::Display::fmt(error, formatter),
            Self::Aggregation { error } => fmt::Display::fmt(error, formatter),
            Self::CatalogDestination { error } => {
                write!(formatter, "the catalog cannot be created: {error}")
            }
        }
    }
}

impl<ArchiveError, CatalogDestinationError> core::error::Error
    for AggregatorError<ArchiveError, CatalogDestinationError>
where
    ArchiveError: fmt::Debug + fmt::Display,
    CatalogDestinationError: fmt::Debug + fmt::Display,
{
}

#[cfg(test)]
mod tests {
    use super::*;
    use extraction_core_rule::archive_path;
    use extraction_core_rule::source_file::SourceFile;

    #[test]
    fn every_error_names_its_cause() {
        let source_path = archive_path::ArchivePath::from("units/a.txt");
        let source_error = SourceFile::try_from((source_path, &[0xFF][..]))
            .map_err(SourceFileError::from)
            .unwrap_err();
        let source_text = source_error.to_string();
        let aggregation_error = AggregationError::UnitAbsence;
        let aggregation_text = aggregation_error.to_string();
        let errors: [AggregatorError<&str, &str>; 5] = [
            AggregatorError::ArchiveIndex { error: "closed" },
            AggregatorError::ArchiveFile {
                archive_path: ArchivePath::from(String::from("units/a.txt")),
                error: "absent",
            },
            AggregatorError::SourceFile {
                error: source_error,
            },
            AggregatorError::Aggregation {
                error: aggregation_error,
            },
            AggregatorError::CatalogDestination { error: "full" },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the archive lists no paths: closed",
            "the archive yields no units/a.txt: absent",
            source_text.as_str(),
            aggregation_text.as_str(),
            "the catalog cannot be created: full",
        ];
        assert_eq!(texts, expectation);
    }
}
