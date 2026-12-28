use crate::size::ImageSize;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ImageError {
    PixelByteCount { size: ImageSize, byte_count: usize },
}

impl Layer for ImageError {
    type Layer = DomainLayer;
}

impl fmt::Display for ImageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PixelByteCount { size, byte_count } => write!(
                formatter,
                "{byte_count} bytes are not the pixels of an image of {size}"
            ),
        }
    }
}

impl core::error::Error for ImageError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_error_of_the_pixels_names_the_size_and_the_count_of_the_bytes() {
        let size = ImageSize::from((2, 1));
        let error = ImageError::PixelByteCount {
            size,
            byte_count: 4,
        };

        let text = error.to_string();

        assert_eq!(text, "4 bytes are not the pixels of an image of 2x1");
    }
}
