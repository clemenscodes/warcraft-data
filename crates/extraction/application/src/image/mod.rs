pub mod blizzard_picture;
pub mod color_space;
pub mod decoder;
pub mod encoder;
pub mod size;

pub(crate) mod format;

mod error;

use color_space::ColorSpace;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use size::ImageSize;

pub use error::ImageError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Image {
    content: extraction_core_image::Image,
}

impl Layer for Image {
    type Layer = ApplicationLayer;
}

impl Image {
    pub fn size(&self) -> ImageSize {
        ImageSize::from(self.content.size())
    }

    pub fn color_space(&self) -> ColorSpace {
        ColorSpace::from(self.content.color_space())
    }

    pub fn pixel_bytes(&self) -> &[u8] {
        self.content.pixel_bytes()
    }
}

impl From<extraction_core_image::Image> for Image {
    fn from(content: extraction_core_image::Image) -> Self {
        Self { content }
    }
}

impl TryFrom<(ImageSize, ColorSpace, Vec<u8>)> for Image {
    type Error = ImageError;

    fn try_from(
        (size, color_space, pixel_bytes): (ImageSize, ColorSpace, Vec<u8>),
    ) -> Result<Self, Self::Error> {
        let image_size = extraction_core_image::size::ImageSize::from(size);
        let image_color_space = extraction_core_image::color_space::ColorSpace::from(color_space);
        extraction_core_image::Image::try_from((image_size, image_color_space, pixel_bytes))
            .map(Self::from)
            .map_err(ImageError::from)
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::image::Image;
        use crate::image::color_space::ColorSpace;
        use crate::image::size::ImageSize;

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
    fn an_image_contains_the_pixels_it_is_made_of_without_a_copy() {
        let size = ImageSize::from((1, 1));
        let pixel_bytes = vec![0; 4];
        let expectation = pixel_bytes.as_ptr();

        let image = Image::try_from((size, ColorSpace::LinearLight, pixel_bytes)).unwrap();

        assert_eq!(image.pixel_bytes().as_ptr(), expectation);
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
