mod block_compression;

use crate::error::ImageDecoderError;
use block_compression::BlockCompression;
use ddsfile::DxgiFormat;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::image::color_space::ColorSpace;

#[derive(Clone, Debug, PartialEq, Eq, Copy)]
pub(crate) struct PixelFormat {
    block_compression: BlockCompression,
    color_space: ColorSpace,
}

impl Layer for PixelFormat {
    type Layer = InfrastructureLayer;
}

impl PixelFormat {
    pub(crate) fn block_compression(&self) -> BlockCompression {
        self.block_compression
    }

    pub(crate) fn color_space(&self) -> ColorSpace {
        self.color_space
    }
}

impl TryFrom<Option<DxgiFormat>> for PixelFormat {
    type Error = ImageDecoderError;

    fn try_from(maybe_format: Option<DxgiFormat>) -> Result<Self, Self::Error> {
        let (block_compression, color_space) = match maybe_format {
            Some(DxgiFormat::BC1_UNorm) => (BlockCompression::Color, ColorSpace::LinearLight),
            Some(DxgiFormat::BC1_UNorm_sRGB) => {
                (BlockCompression::Color, ColorSpace::StandardRedGreenBlue)
            }
            Some(DxgiFormat::BC3_UNorm) => (BlockCompression::AlphaColor, ColorSpace::LinearLight),
            Some(DxgiFormat::BC3_UNorm_sRGB) => (
                BlockCompression::AlphaColor,
                ColorSpace::StandardRedGreenBlue,
            ),
            maybe_format => return Err(ImageDecoderError::PixelFormat { maybe_format }),
        };
        Ok(Self {
            block_compression,
            color_space,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_states_its_compression_and_its_color_space() {
        let formats = [
            DxgiFormat::BC1_UNorm,
            DxgiFormat::BC1_UNorm_sRGB,
            DxgiFormat::BC3_UNorm,
            DxgiFormat::BC3_UNorm_sRGB,
        ];

        let pixel_formats = formats.map(|format| {
            let pixel_format = PixelFormat::try_from(Some(format)).unwrap();
            (pixel_format.block_compression(), pixel_format.color_space())
        });

        let expectation = [
            (BlockCompression::Color, ColorSpace::LinearLight),
            (BlockCompression::Color, ColorSpace::StandardRedGreenBlue),
            (BlockCompression::AlphaColor, ColorSpace::LinearLight),
            (
                BlockCompression::AlphaColor,
                ColorSpace::StandardRedGreenBlue,
            ),
        ];
        assert_eq!(pixel_formats, expectation);
    }
}
