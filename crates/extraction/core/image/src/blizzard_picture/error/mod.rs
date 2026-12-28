use core::fmt;
use core::num::TryFromIntError;
use domain_driven_design_application::layer::{DomainLayer, Layer};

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
    type Layer = DomainLayer;
}

impl From<TryFromIntError> for BlizzardPictureError {
    fn from(error: TryFromIntError) -> Self {
        Self::Offset { error }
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
    use alloc::string::ToString;

    #[test]
    fn every_error_reads_as_what_the_picture_lacks() {
        let error = u8::try_from(256).unwrap_err();
        let errors = [
            BlizzardPictureError::Signature,
            BlizzardPictureError::Compression { compression: 0 },
            BlizzardPictureError::AlphaDepth { bit_count: 3 },
            BlizzardPictureError::from(error),
            BlizzardPictureError::Truncation {
                offset: 156,
                length: 1024,
                byte_count: 200,
            },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the bytes do not start with BLP1",
            "the picture has the compression 0 and no palette",
            "an alpha of 3 bits is not part of the format",
            "an offset of the picture exceeds the memory: out of range integral type conversion attempted",
            "the picture needs 1024 bytes from the offset 156 and has 200",
        ];
        assert_eq!(texts, expectation);
    }
}
