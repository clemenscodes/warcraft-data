use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use extraction_application::image::size::ImageSize;

const EDGE_PIXEL_COUNT: usize = 4;
const PIXEL_BYTE_COUNT: usize = 4;
const EDGE_BYTE_COUNT: usize = EDGE_PIXEL_COUNT * PIXEL_BYTE_COUNT;
const BLOCK_PIXEL_BYTE_COUNT: usize = EDGE_PIXEL_COUNT * EDGE_BYTE_COUNT;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) enum BlockCompression {
    Color,
    AlphaColor,
}

impl Layer for BlockCompression {
    type Layer = InfrastructureLayer;
}

impl BlockCompression {
    pub(crate) fn decode_blocks(self, size: ImageSize, block_bytes: &[u8]) -> Vec<u8> {
        let width = usize::try_from(size.width()).unwrap_or(usize::MAX);
        let height = usize::try_from(size.height()).unwrap_or(usize::MAX);
        let row_byte_count = width.saturating_mul(PIXEL_BYTE_COUNT);
        let row_block_count = width.div_ceil(EDGE_PIXEL_COUNT).max(1);
        let block_row_byte_count = row_block_count.saturating_mul(self.block_byte_count());
        block_bytes
            .chunks(block_row_byte_count)
            .flat_map(|block_row| self.decode_row(block_row, row_byte_count))
            .take(row_byte_count.saturating_mul(height))
            .collect()
    }

    fn decode_row(self, block_row: &[u8], row_byte_count: usize) -> Vec<u8> {
        let blocks: Vec<[u8; BLOCK_PIXEL_BYTE_COUNT]> = block_row
            .chunks_exact(self.block_byte_count())
            .map(|block| self.decode_block(block))
            .collect();
        (0..EDGE_PIXEL_COUNT)
            .flat_map(|row| {
                blocks
                    .iter()
                    .flat_map(move |pixel_bytes| {
                        pixel_bytes
                            .iter()
                            .skip(row * EDGE_BYTE_COUNT)
                            .take(EDGE_BYTE_COUNT)
                    })
                    .take(row_byte_count)
            })
            .copied()
            .collect()
    }

    fn decode_block(self, block: &[u8]) -> [u8; BLOCK_PIXEL_BYTE_COUNT] {
        let mut pixel_bytes = [0; BLOCK_PIXEL_BYTE_COUNT];
        match self {
            Self::Color => bcdec_rs::bc1(block, &mut pixel_bytes, EDGE_BYTE_COUNT),
            Self::AlphaColor => bcdec_rs::bc3(block, &mut pixel_bytes, EDGE_BYTE_COUNT),
        }
        pixel_bytes
    }

    fn block_byte_count(self) -> usize {
        match self {
            Self::Color => 8,
            Self::AlphaColor => 16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        const RED_BLOCK: [u8; 8] = [0x00, 0xF8, 0, 0, 0, 0, 0, 0];
        const BLUE_BLOCK: [u8; 8] = [0x1F, 0x00, 0, 0, 0, 0, 0, 0];

        pub(super) fn color_blocks_factory() -> Vec<u8> {
            [RED_BLOCK, BLUE_BLOCK, BLUE_BLOCK, RED_BLOCK].concat()
        }

        pub(super) fn alpha_color_block_factory() -> Vec<u8> {
            [[128, 0, 0, 0, 0, 0, 0, 0], RED_BLOCK].concat()
        }
    }

    #[test]
    fn blocks_beyond_the_edge_of_an_image_are_cut() {
        let size = ImageSize::from((5, 5));
        let block_bytes = fixture::color_blocks_factory();

        let pixel_bytes = BlockCompression::Color.decode_blocks(size, &block_bytes);

        let red = [255, 0, 0, 255];
        let blue = [0, 0, 255, 255];
        let row = [red, red, red, red, blue].concat();
        let expectation = [row.repeat(4), [blue, blue, blue, blue, red].concat()].concat();
        assert_eq!(pixel_bytes, expectation);
    }

    #[test]
    fn an_alpha_color_block_has_an_alpha_of_its_own() {
        let size = ImageSize::from((4, 4));
        let block_bytes = fixture::alpha_color_block_factory();

        let pixel_bytes = BlockCompression::AlphaColor.decode_blocks(size, &block_bytes);

        assert_eq!(pixel_bytes, [255, 0, 0, 128].repeat(16));
    }

    #[test]
    fn an_image_without_a_width_has_no_pixels() {
        let size = ImageSize::from((0, 4));
        let block_bytes = fixture::color_blocks_factory();

        let pixel_bytes = BlockCompression::Color.decode_blocks(size, &block_bytes);

        assert_eq!(pixel_bytes, []);
    }
}
