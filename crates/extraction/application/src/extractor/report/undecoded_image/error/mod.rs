use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use extraction_core_image::blizzard_picture::BlizzardPictureError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError<ImageDecoderError> {
    BlizzardPicture { error: BlizzardPictureError },
    ImageDecoder { error: ImageDecoderError },
}

impl<ImageDecoderError> Layer for DecodeError<ImageDecoderError> {
    type Layer = ApplicationLayer;
}

impl<ImageDecoderError: fmt::Display> fmt::Display for DecodeError<ImageDecoderError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BlizzardPicture { error } => write!(formatter, "{error}"),
            Self::ImageDecoder { error } => write!(formatter, "{error}"),
        }
    }
}

impl<ImageDecoderError: fmt::Debug + fmt::Display> core::error::Error
    for DecodeError<ImageDecoderError>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_a_decoder_reads_as_that_error() {
        let errors = [
            DecodeError::BlizzardPicture {
                error: BlizzardPictureError::Signature,
            },
            DecodeError::ImageDecoder {
                error: String::from("the image is empty"),
            },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = ["the bytes do not start with BLP1", "the image is empty"];
        assert_eq!(texts, expectation);
    }
}
