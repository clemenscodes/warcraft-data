mod error;
mod pixel_format;

use ddsfile::Dds;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use extraction_application::content::FileContent;
use extraction_application::image::Image;
use extraction_application::image::decoder;
use extraction_application::image::size::ImageSize;
use pixel_format::PixelFormat;

pub use error::ImageDecoderError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ImageDecoder;

impl Layer for ImageDecoder {
    type Layer = InfrastructureLayer;
}

impl Adapter for ImageDecoder {}

impl Port for ImageDecoder {}

impl DrivenPort for ImageDecoder {}

impl decoder::ImageDecoder for ImageDecoder {
    type ImageDecoderError = ImageDecoderError;

    fn try_decode_image(&self, content: &FileContent) -> Result<Image, Self::ImageDecoderError> {
        let surface = Dds::read(content.bytes())?;
        let block_bytes = surface.get_data(0)?;
        let pixel_format = PixelFormat::try_from(surface.get_dxgi_format())?;
        let size = ImageSize::from((surface.get_width(), surface.get_height()));
        let block_compression = pixel_format.block_compression();
        let pixel_bytes = block_compression.decode_blocks(size, block_bytes);
        let image = Image::try_from((size, pixel_format.color_space(), pixel_bytes))?;
        Ok(image)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ddsfile::{AlphaMode, D3D10ResourceDimension, DxgiFormat, NewDxgiParams};
    use extraction_application::image::color_space::ColorSpace;
    use extraction_application::image::decoder::ImageDecoder as _;

    mod fixture {
        use super::*;

        pub(super) fn surface_factory(size: ImageSize, format: DxgiFormat, depth: u32) -> Dds {
            Dds::new_dxgi(NewDxgiParams {
                height: size.height(),
                width: size.width(),
                depth: Some(depth),
                format,
                mipmap_levels: None,
                array_layers: None,
                caps2: None,
                is_cubemap: false,
                resource_dimension: D3D10ResourceDimension::Texture2D,
                alpha_mode: AlphaMode::Straight,
            })
            .unwrap()
        }
    }

    mod helper {
        use super::*;

        pub(super) fn try_decode_image(surface: &Dds) -> Result<Image, ImageDecoderError> {
            let mut bytes = Vec::new();
            surface.write(&mut bytes).unwrap();
            ImageDecoder.try_decode_image(&FileContent::from(bytes))
        }
    }

    #[test]
    fn a_surface_of_color_blocks_is_an_image() {
        let size = ImageSize::from((4, 4));
        let mut surface = fixture::surface_factory(size, DxgiFormat::BC1_UNorm_sRGB, 1);
        surface.data = vec![0x00, 0xF8, 0, 0, 0, 0, 0, 0];

        let image = helper::try_decode_image(&surface).unwrap();

        assert_eq!(image.size(), size);
        assert_eq!(image.color_space(), ColorSpace::StandardRedGreenBlue);
        assert_eq!(image.pixel_bytes(), [255, 0, 0, 255].repeat(16));
    }

    #[test]
    fn a_surface_of_another_format_is_an_error() {
        let size = ImageSize::from((4, 4));
        let surface = fixture::surface_factory(size, DxgiFormat::R8G8B8A8_UNorm, 1);

        let error = helper::try_decode_image(&surface).unwrap_err();

        assert_eq!(
            error.to_string(),
            "the pixel format R8G8B8A8_UNorm is not supported"
        );
    }

    #[test]
    fn a_surface_that_ends_early_is_an_error() {
        let size = ImageSize::from((4, 4));
        let mut surface = fixture::surface_factory(size, DxgiFormat::BC1_UNorm, 1);
        surface.data = vec![0; 4];

        let error = helper::try_decode_image(&surface).unwrap_err();

        assert_eq!(error.to_string(), "Request is out of bounds");
    }

    #[test]
    fn a_surface_without_a_depth_is_an_error() {
        let size = ImageSize::from((4, 4));
        let mut surface = fixture::surface_factory(size, DxgiFormat::BC1_UNorm, 2);
        surface.header.depth = Some(0);

        let error = helper::try_decode_image(&surface).unwrap_err();

        assert!(matches!(error, ImageDecoderError::Image { .. }));
    }

    #[test]
    fn bytes_without_a_surface_are_an_error() {
        let content = FileContent::from(b"BLP1".to_vec());

        let error = ImageDecoder.try_decode_image(&content).unwrap_err();

        assert_eq!(error.to_string(), "Bad Magic Number");
    }
}
