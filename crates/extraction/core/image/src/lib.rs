#![no_std]

extern crate alloc;

pub mod blizzard_picture;
pub mod color_space;
pub mod size;

mod error;

use alloc::vec::Vec;
use color_space::ColorSpace;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use size::ImageSize;

pub use error::ImageError;

const PIXEL_BYTE_COUNT: u64 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Image {
    size: ImageSize,
    color_space: ColorSpace,
    pixel_bytes: Vec<u8>,
}

impl Layer for Image {
    type Layer = DomainLayer;
}

impl ValueObject for Image {}

impl Image {
    pub fn size(&self) -> ImageSize {
        self.size
    }

    pub fn color_space(&self) -> ColorSpace {
        self.color_space
    }

    pub fn pixel_bytes(&self) -> &[u8] {
        &self.pixel_bytes
    }
}

impl TryFrom<(ImageSize, ColorSpace, Vec<u8>)> for Image {
    type Error = ImageError;

    fn try_from(
        (size, color_space, pixel_bytes): (ImageSize, ColorSpace, Vec<u8>),
    ) -> Result<Self, Self::Error> {
        let byte_count = pixel_bytes.len();
        let pixel_byte_count = u128::from(size.count_pixels()) * u128::from(PIXEL_BYTE_COUNT);
        if u128::try_from(byte_count) == Ok(pixel_byte_count) {
            let image = Self {
                size,
                color_space,
                pixel_bytes,
            };
            Ok(image)
        } else {
            Err(ImageError::PixelByteCount { size, byte_count })
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use alloc::vec;

    pub mod fixture {
        use crate::Image;
        use crate::color_space::ColorSpace;
        use crate::size::ImageSize;
        use alloc::vec;

        pub fn image_factory() -> Image {
            let size = ImageSize::from((2, 1));
            let pixel_bytes = vec![255, 0, 0, 255, 0, 0, 255, 128];
            Image::try_from((size, ColorSpace::LinearLight, pixel_bytes)).unwrap()
        }
    }

    #[test]
    fn an_image_yields_its_size_its_color_space_and_its_pixels() {
        let size = ImageSize::from((2, 1));

        let image = fixture::image_factory();

        assert_eq!(image.size(), size);
        assert_eq!(image.color_space(), ColorSpace::LinearLight);
        assert_eq!(image.pixel_bytes(), [255, 0, 0, 255, 0, 0, 255, 128]);
    }

    #[test]
    fn an_image_with_too_few_pixels_is_an_error() {
        let size = ImageSize::from((2, 1));
        let pixel_bytes = vec![255, 0, 0, 255];

        let error = Image::try_from((size, ColorSpace::StandardRedGreenBlue, pixel_bytes))
            .unwrap_err();

        let expectation = ImageError::PixelByteCount {
            size,
            byte_count: 4,
        };
        assert_eq!(error, expectation);
    }
}
