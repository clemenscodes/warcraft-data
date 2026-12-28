use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_image::blizzard_picture;
use std::fmt;
use std::num::TryFromIntError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlizzardPictureError {
    Signature,
    Compression {
        compression: u32,
    },
    AlphaDepth {
        bit_count: u32,
    },
    Offset {
        error: TryFromIntError,
    },
    Truncation {
        offset: u64,
        length: u64,
        byte_count: usize,
    },
}

impl Layer for BlizzardPictureError {
    type Layer = ApplicationLayer;
}

impl From<blizzard_picture::BlizzardPictureError> for BlizzardPictureError {
    fn from(error: blizzard_picture::BlizzardPictureError) -> Self {
        match error {
            blizzard_picture::BlizzardPictureError::Signature => Self::Signature,
            blizzard_picture::BlizzardPictureError::Compression { compression } => {
                Self::Compression { compression }
            }
            blizzard_picture::BlizzardPictureError::AlphaDepth { bit_count } => {
                Self::AlphaDepth { bit_count }
            }
            blizzard_picture::BlizzardPictureError::Offset { error } => Self::Offset { error },
            blizzard_picture::BlizzardPictureError::Truncation {
                offset,
                length,
                byte_count,
            } => Self::Truncation {
                offset,
                length,
                byte_count,
            },
        }
    }
}

impl fmt::Display for BlizzardPictureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signature => write!(formatter, "the bytes do not start with BLP1"),
            Self::Compression { compression } => write!(
                formatter,
                "the picture has the compression {compression} and no palette"
            ),
            Self::AlphaDepth { bit_count } => write!(
                formatter,
                "an alpha of {bit_count} bits is not part of the format"
            ),
            Self::Offset { error } => write!(
                formatter,
                "an offset of the picture exceeds the memory: {error}"
            ),
            Self::Truncation {
                offset,
                length,
                byte_count,
            } => write!(
                formatter,
                "the picture needs {length} bytes from the offset {offset} and has {byte_count}"
            ),
        }
    }
}

impl core::error::Error for BlizzardPictureError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_reads_as_the_error_of_the_core() {
        let error = u8::try_from(256).unwrap_err();
        let picture_errors = [
            blizzard_picture::BlizzardPictureError::Signature,
            blizzard_picture::BlizzardPictureError::Compression { compression: 0 },
            blizzard_picture::BlizzardPictureError::AlphaDepth { bit_count: 3 },
            blizzard_picture::BlizzardPictureError::from(error),
            blizzard_picture::BlizzardPictureError::Truncation {
                offset: 156,
                length: 1024,
                byte_count: 200,
            },
        ];

        let errors = picture_errors.clone().map(BlizzardPictureError::from);

        let texts = errors.map(|error| error.to_string());
        assert_eq!(texts, picture_errors.map(|error| error.to_string()));
    }
}
