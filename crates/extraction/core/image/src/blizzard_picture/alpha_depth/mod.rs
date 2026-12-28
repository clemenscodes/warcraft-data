use super::BlizzardPictureError;
use alloc::vec;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const FOUR_BIT_MASK: u8 = 0x0F;
const FOUR_BIT_SCALE: u8 = 17;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub(super) enum AlphaDepth {
    Opacity,
    SingleBit,
    FourBits,
    EightBits,
}

impl Layer for AlphaDepth {
    type Layer = DomainLayer;
}

impl ValueObject for AlphaDepth {}

impl AlphaDepth {
    pub(super) fn count_bytes(self, pixel_count: u64) -> u64 {
        match self {
            Self::Opacity => 0,
            Self::SingleBit => pixel_count.div_ceil(8),
            Self::FourBits => pixel_count.div_ceil(2),
            Self::EightBits => pixel_count,
        }
    }

    pub(super) fn unpack_alphas(self, alpha_byte: u8) -> Vec<u8> {
        match self {
            Self::Opacity => Vec::new(),
            Self::SingleBit => (0..u8::BITS)
                .map(|bit_index| ((alpha_byte >> bit_index) & 1) * u8::MAX)
                .collect(),
            Self::FourBits => [alpha_byte & FOUR_BIT_MASK, alpha_byte >> 4]
                .map(|alpha| alpha * FOUR_BIT_SCALE)
                .to_vec(),
            Self::EightBits => vec![alpha_byte],
        }
    }
}

impl TryFrom<u32> for AlphaDepth {
    type Error = BlizzardPictureError;

    fn try_from(bit_count: u32) -> Result<Self, Self::Error> {
        match bit_count {
            0 => Ok(Self::Opacity),
            1 => Ok(Self::SingleBit),
            4 => Ok(Self::FourBits),
            8 => Ok(Self::EightBits),
            _ => Err(BlizzardPictureError::AlphaDepth { bit_count }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_depth_counts_the_bytes_of_its_pixels() {
        let bit_counts = [0, 1, 4, 8];

        let byte_counts = bit_counts.map(|bit_count| {
            let alpha_depth = AlphaDepth::try_from(bit_count).unwrap();
            alpha_depth.count_bytes(9)
        });

        assert_eq!(byte_counts, [0, 2, 5, 9]);
    }

    #[test]
    fn a_byte_contains_the_alphas_of_its_depth_from_its_lowest_bit() {
        let bit_counts = [0, 1, 4, 8];

        let alphas = bit_counts.map(|bit_count| {
            let alpha_depth = AlphaDepth::try_from(bit_count).unwrap();
            alpha_depth.unpack_alphas(0x81)
        });

        let expectation = [
            vec![],
            vec![255, 0, 0, 0, 0, 0, 0, 255],
            vec![17, 136],
            vec![129],
        ];
        assert_eq!(alphas, expectation);
    }

    #[test]
    fn a_depth_the_format_does_not_have_is_an_error() {
        let bit_count = 2;

        let error = AlphaDepth::try_from(bit_count);

        assert_eq!(error, Err(BlizzardPictureError::AlphaDepth { bit_count }));
    }
}
