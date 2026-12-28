mod error;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use extraction_application::content::FileContent;
use extraction_application::image::Image;
use extraction_application::image::encoder;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder as _};

pub use error::ImageEncoderError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ImageEncoder;

impl Layer for ImageEncoder {
    type Layer = InfrastructureLayer;
}

impl Adapter for ImageEncoder {}

impl Port for ImageEncoder {}

impl DrivenPort for ImageEncoder {}

impl encoder::ImageEncoder for ImageEncoder {
    type ImageEncoderError = ImageEncoderError;

    fn file_extension(&self) -> &str {
        "png"
    }

    fn try_encode_image(&self, image: &Image) -> Result<FileContent, Self::ImageEncoderError> {
        let size = image.size();
        let mut bytes = Vec::new();
        PngEncoder::new(&mut bytes)
            .write_image(
                image.pixel_bytes(),
                size.width(),
                size.height(),
                ExtendedColorType::Rgba8,
            )
            .map_err(ImageEncoderError::from)?;
        Ok(FileContent::from(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use extraction_application::image::color_space::ColorSpace;
    use extraction_application::image::encoder::ImageEncoder as _;
    use extraction_application::image::size::ImageSize;
    use extraction_application::image::tests::fixture::image_factory;

    #[test]
    fn an_encoded_image_decodes_into_its_pixels() {
        let image = image_factory();

        let content = ImageEncoder.try_encode_image(&image).unwrap();

        let picture = image::load_from_memory(content.bytes())
            .unwrap()
            .into_rgba8();
        assert_eq!(picture.dimensions(), (2, 1));
        assert_eq!(picture.into_raw(), image.pixel_bytes());
        assert_eq!(ImageEncoder.file_extension(), "png");
    }

    #[test]
    fn an_image_without_pixels_is_an_error() {
        let size = ImageSize::from((0, 0));
        let image = Image::try_from((size, ColorSpace::LinearLight, Vec::new())).unwrap();

        let error = ImageEncoder.try_encode_image(&image).unwrap_err();

        assert!(error.to_string().contains("Zero width"));
    }
}
