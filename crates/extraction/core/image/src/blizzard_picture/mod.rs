mod alpha_depth;
mod bytes;
mod error;
mod header;

use crate::Image;
use crate::color_space::ColorSpace;
use crate::size::ImageSize;
use alloc::vec::Vec;
use bytes::PictureBytes;
use core::iter;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use header::PictureHeader;

pub use error::BlizzardPictureError;

const PALETTE_OFFSET: u64 = 156;
const PALETTE_BYTE_COUNT: u64 = 1024;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlizzardPicture {
    size: ImageSize,
    pixel_bytes: Vec<u8>,
}

impl Layer for BlizzardPicture {
    type Layer = DomainLayer;
}

impl ValueObject for BlizzardPicture {}

impl TryFrom<&[u8]> for BlizzardPicture {
    type Error = BlizzardPictureError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        let picture_bytes = PictureBytes::from(bytes);
        let header = PictureHeader::try_from(picture_bytes)?;
        let size = header.size();
        let alpha_depth = header.alpha_depth();
        let pixel_count = size.count_pixels();
        let index_offset = header.mipmap_offset();
        let alpha_offset = index_offset.saturating_add(pixel_count);
        let alpha_byte_count = alpha_depth.count_bytes(pixel_count);
        let palette_bytes = picture_bytes.try_slice_bytes(PALETTE_OFFSET, PALETTE_BYTE_COUNT)?;
        let palette_indices = picture_bytes.try_slice_bytes(index_offset, pixel_count)?;
        let alpha_bytes = picture_bytes.try_slice_bytes(alpha_offset, alpha_byte_count)?;
        let (palette, _) = palette_bytes.as_chunks();
        let alphas = alpha_bytes
            .iter()
            .flat_map(|alpha_byte| alpha_depth.unpack_alphas(*alpha_byte))
            .chain(iter::repeat(u8::MAX));
        let pixel_bytes = palette_indices
            .iter()
            .zip(alphas)
            .flat_map(|(palette_index, alpha)| {
                let [blue, green, red, _] = palette[usize::from(*palette_index)];
                [red, green, blue, alpha]
            })
            .collect();
        Ok(Self { size, pixel_bytes })
    }
}

impl From<BlizzardPicture> for Image {
    fn from(picture: BlizzardPicture) -> Self {
        let BlizzardPicture { size, pixel_bytes } = picture;
        Self {
            size,
            color_space: ColorSpace::LinearLight,
            pixel_bytes,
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
        use alloc::vec::Vec;
        pub fn picture_header_factory(bit_count: u32, width: u32, height: u32) -> Vec<u8> {
            let palette_offset = 156;
            let mipmap_offset: u32 = 1180;
            let integers = [1, bit_count, width, height, 4, 1, mipmap_offset];
            let integer_bytes = integers.into_iter().flat_map(u32::to_le_bytes);
            let mut bytes: Vec<u8> = b"BLP1".iter().copied().chain(integer_bytes).collect();
            bytes.resize(palette_offset, 0);
            bytes.extend([0, 0, 0, 0, 0, 0, 255, 0, 255, 0, 0, 0]);
            bytes.resize(1180, 0);
            bytes
        }

        pub fn picture_bytes_factory() -> Vec<u8> {
            let mut bytes = picture_header_factory(8, 2, 1);
            bytes.extend([1, 2, 255, 128]);
            bytes
        }
    }

    #[test]
    fn a_picture_has_the_colors_of_its_palette_and_the_alpha_after_its_indices() {
        let bytes = fixture::picture_bytes_factory();

        let picture = BlizzardPicture::try_from(bytes.as_slice()).unwrap();

        let image = Image::from(picture);
        assert_eq!(image.size(), ImageSize::from((2, 1)));
        assert_eq!(image.color_space(), ColorSpace::LinearLight);
        assert_eq!(image.pixel_bytes(), [255, 0, 0, 255, 0, 0, 255, 128]);
    }

    #[test]
    fn an_alpha_of_four_bits_starts_with_the_low_bits_of_its_byte() {
        let mut bytes = fixture::picture_header_factory(4, 2, 1);
        bytes.extend([1, 1, 0x0F]);

        let picture = BlizzardPicture::try_from(bytes.as_slice()).unwrap();

        assert_eq!(picture.pixel_bytes, vec![255, 0, 0, 255, 255, 0, 0, 0]);
    }

    #[test]
    fn a_picture_without_an_alpha_is_opaque_although_the_alpha_of_its_palette_is_zero() {
        let mut bytes = fixture::picture_header_factory(0, 1, 1);
        bytes.extend([2]);

        let picture = BlizzardPicture::try_from(bytes.as_slice()).unwrap();

        assert_eq!(picture.pixel_bytes, vec![0, 0, 255, 255]);
    }

    #[test]
    fn a_header_that_is_no_picture_is_an_error() {
        let bytes = b"DDS ".as_slice();

        let error = BlizzardPicture::try_from(bytes);

        assert_eq!(error, Err(BlizzardPictureError::Signature));
    }

    #[test]
    fn a_picture_that_ends_in_its_palette_its_indices_or_its_alpha_is_an_error() {
        let bytes = fixture::picture_bytes_factory();
        let byte_counts = [200, 1181, 1183];

        let errors = byte_counts.map(|byte_count| {
            let picture_bytes = &bytes[..byte_count];
            BlizzardPicture::try_from(picture_bytes).unwrap_err()
        });

        let expectation = [
            BlizzardPictureError::Truncation {
                offset: 156,
                length: 1024,
                byte_count: 200,
            },
            BlizzardPictureError::Truncation {
                offset: 1180,
                length: 2,
                byte_count: 1181,
            },
            BlizzardPictureError::Truncation {
                offset: 1182,
                length: 2,
                byte_count: 1183,
            },
        ];
        assert_eq!(errors, expectation);
    }
}
