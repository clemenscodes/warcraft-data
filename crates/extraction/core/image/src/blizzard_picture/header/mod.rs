use super::BlizzardPictureError;
use super::alpha_depth::AlphaDepth;
use super::bytes::PictureBytes;
use crate::size::ImageSize;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const SIGNATURE: &[u8] = b"BLP1";
const COMPRESSION_OFFSET: u64 = 4;
const ALPHA_DEPTH_OFFSET: u64 = 8;
const WIDTH_OFFSET: u64 = 12;
const HEIGHT_OFFSET: u64 = 16;
const MIPMAP_OFFSET: u64 = 28;
const PALETTE_COMPRESSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub(super) struct PictureHeader {
    alpha_depth: AlphaDepth,
    size: ImageSize,
    mipmap_offset: u64,
}

impl Layer for PictureHeader {
    type Layer = DomainLayer;
}

impl ValueObject for PictureHeader {}

impl PictureHeader {
    pub(super) fn alpha_depth(&self) -> AlphaDepth {
        self.alpha_depth
    }

    pub(super) fn size(&self) -> ImageSize {
        self.size
    }

    pub(super) fn mipmap_offset(&self) -> u64 {
        self.mipmap_offset
    }
}

impl TryFrom<PictureBytes<'_>> for PictureHeader {
    type Error = BlizzardPictureError;

    fn try_from(picture_bytes: PictureBytes<'_>) -> Result<Self, Self::Error> {
        if !picture_bytes.bytes().starts_with(SIGNATURE) {
            return Err(BlizzardPictureError::Signature);
        }
        let compression = picture_bytes.try_parse_integer(COMPRESSION_OFFSET)?;
        if compression != PALETTE_COMPRESSION {
            return Err(BlizzardPictureError::Compression { compression });
        }
        let bit_count = picture_bytes.try_parse_integer(ALPHA_DEPTH_OFFSET)?;
        let alpha_depth = AlphaDepth::try_from(bit_count)?;
        let width = picture_bytes.try_parse_integer(WIDTH_OFFSET)?;
        let height = picture_bytes.try_parse_integer(HEIGHT_OFFSET)?;
        let mipmap_offset = picture_bytes.try_parse_integer(MIPMAP_OFFSET)?;
        let header = Self {
            alpha_depth,
            size: ImageSize::from((width, height)),
            mipmap_offset: u64::from(mipmap_offset),
        };
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blizzard_picture::tests::fixture::picture_header_factory;

    #[test]
    fn a_picture_compressed_without_a_palette_is_an_error() {
        let mut bytes = picture_header_factory(8, 1, 1);
        bytes[4] = 0;
        let picture_bytes = PictureBytes::from(bytes.as_slice());

        let error = PictureHeader::try_from(picture_bytes);

        let compression = 0;
        assert_eq!(
            error,
            Err(BlizzardPictureError::Compression { compression })
        );
    }

    #[test]
    fn a_header_with_an_unknown_depth_of_its_alpha_is_an_error() {
        let bytes = picture_header_factory(3, 1, 1);
        let picture_bytes = PictureBytes::from(bytes.as_slice());

        let error = PictureHeader::try_from(picture_bytes);

        let bit_count = 3;
        assert_eq!(error, Err(BlizzardPictureError::AlphaDepth { bit_count }));
    }

    #[test]
    fn a_header_that_ends_in_one_of_its_integers_is_an_error() {
        let bytes = picture_header_factory(8, 1, 1);
        let offsets: [u64; 5] = [4, 8, 12, 16, 28];

        let errors = offsets.map(|offset| {
            let byte_count = usize::try_from(offset).unwrap();
            let picture_bytes = PictureBytes::from(&bytes[..byte_count]);
            PictureHeader::try_from(picture_bytes).unwrap_err()
        });

        let expectation = offsets.map(|offset| BlizzardPictureError::Truncation {
            offset,
            length: 4,
            byte_count: usize::try_from(offset).unwrap(),
        });
        assert_eq!(errors, expectation);
    }
}
