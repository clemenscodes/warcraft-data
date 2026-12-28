use ddsfile::DxgiFormat;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::image::ImageError;
use std::fmt;

#[derive(Debug)]
pub enum ImageDecoderError {
    Surface { error: ddsfile::Error },
    PixelFormat { maybe_format: Option<DxgiFormat> },
    Image { error: ImageError },
}

impl Layer for ImageDecoderError {
    type Layer = InfrastructureLayer;
}

impl From<ddsfile::Error> for ImageDecoderError {
    fn from(error: ddsfile::Error) -> Self {
        Self::Surface { error }
    }
}

impl From<ImageError> for ImageDecoderError {
    fn from(error: ImageError) -> Self {
        Self::Image { error }
    }
}

impl fmt::Display for ImageDecoderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface { error } => write!(formatter, "{error}"),
            Self::PixelFormat {
                maybe_format: Some(format),
            } => write!(formatter, "the pixel format {format:?} is not supported"),
            Self::PixelFormat { maybe_format: None } => {
                write!(formatter, "the pixel format has no name")
            }
            Self::Image { error } => write!(formatter, "{error}"),
        }
    }
}

impl core::error::Error for ImageDecoderError {}

#[cfg(test)]
mod tests {
    use super::*;
    use extraction_application::image::size::ImageSize;

    #[test]
    fn every_error_reads_as_its_cause() {
        let image_error = ImageError::PixelByteCount {
            size: ImageSize::from((4, 4)),
            byte_count: 0,
        };
        let expectation = [
            String::from("Bad Magic Number"),
            String::from("the pixel format BC7_UNorm is not supported"),
            String::from("the pixel format has no name"),
            image_error.to_string(),
        ];
        let errors = [
            ImageDecoderError::from(ddsfile::Error::BadMagicNumber),
            ImageDecoderError::PixelFormat {
                maybe_format: Some(DxgiFormat::BC7_UNorm),
            },
            ImageDecoderError::PixelFormat { maybe_format: None },
            ImageDecoderError::from(image_error),
        ];

        let texts = errors.map(|error| error.to_string());

        assert_eq!(texts, expectation);
    }
}
