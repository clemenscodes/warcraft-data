use crate::image::size::ImageSize;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ImageError {
    PixelByteCount { size: ImageSize, byte_count: usize },
}

impl Layer for ImageError {
    type Layer = ApplicationLayer;
}

impl From<extraction_core_image::ImageError> for ImageError {
    fn from(error: extraction_core_image::ImageError) -> Self {
        match error {
            extraction_core_image::ImageError::PixelByteCount { size, byte_count } => {
                let size = ImageSize::from(size);
                Self::PixelByteCount { size, byte_count }
            }
        }
    }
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
