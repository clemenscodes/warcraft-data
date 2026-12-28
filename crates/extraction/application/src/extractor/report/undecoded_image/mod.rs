mod error;

use crate::archive::paths::path::ArchivePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

pub use error::DecodeError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndecodedImage<ImageDecoderError> {
    archive_path: ArchivePath,
    error: DecodeError<ImageDecoderError>,
}

impl<ImageDecoderError> Layer for UndecodedImage<ImageDecoderError> {
    type Layer = ApplicationLayer;
}

impl<ImageDecoderError> UndecodedImage<ImageDecoderError> {
    pub fn archive_path(&self) -> &ArchivePath {
        &self.archive_path
    }

    pub fn error(&self) -> &DecodeError<ImageDecoderError> {
        &self.error
    }
}

impl<ImageDecoderError> From<(ArchivePath, DecodeError<ImageDecoderError>)>
    for UndecodedImage<ImageDecoderError>
{
    fn from((archive_path, error): (ArchivePath, DecodeError<ImageDecoderError>)) -> Self {
        Self {
            archive_path,
            error,
        }
    }
}

impl<ImageDecoderError: fmt::Display> fmt::Display for UndecodedImage<ImageDecoderError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            archive_path,
            error,
        } = self;
        write!(formatter, "{archive_path} is no image: {error}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_undecoded_image_names_its_path_and_its_error() {
        let archive_path = ArchivePath::from(String::from("a.dds"));
        let error = DecodeError::ImageDecoder {
            error: String::from("the image is empty"),
        };

        let image = UndecodedImage::from((archive_path.clone(), error.clone()));

        assert_eq!(image.archive_path(), &archive_path);
        assert_eq!(image.error(), &error);
        assert_eq!(image.to_string(), "a.dds is no image: the image is empty");
    }
}
