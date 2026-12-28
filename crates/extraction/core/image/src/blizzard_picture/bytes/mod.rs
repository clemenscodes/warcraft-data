use super::BlizzardPictureError;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const INTEGER_BYTE_COUNT: u64 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub(super) struct PictureBytes<'picture> {
    bytes: &'picture [u8],
}

impl Layer for PictureBytes<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for PictureBytes<'_> {}

impl<'picture> PictureBytes<'picture> {
    pub(super) fn bytes(&self) -> &'picture [u8] {
        self.bytes
    }

    pub(super) fn try_slice_bytes(
        &self,
        offset: u64,
        length: u64,
    ) -> Result<&'picture [u8], BlizzardPictureError> {
        let bytes = self.bytes();
        let byte_count = bytes.len();
        let end_offset = offset.saturating_add(length);
        usize::try_from(offset)
            .and_then(|start_index| {
                usize::try_from(end_offset).map(|end_index| start_index..end_index)
            })
            .map_err(BlizzardPictureError::from)
            .and_then(|slice_range| {
                bytes
                    .get(slice_range)
                    .ok_or(BlizzardPictureError::Truncation {
                        offset,
                        length,
                        byte_count,
                    })
            })
    }

    pub(super) fn try_parse_integer(&self, offset: u64) -> Result<u32, BlizzardPictureError> {
        self.try_slice_bytes(offset, INTEGER_BYTE_COUNT)
            .map(|integer_bytes| {
                integer_bytes
                    .iter()
                    .rev()
                    .fold(0, |integer, byte| (integer << u8::BITS) | u32::from(*byte))
            })
    }
}

impl<'picture> From<&'picture [u8]> for PictureBytes<'picture> {
    fn from(bytes: &'picture [u8]) -> Self {
        Self { bytes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_integer_starts_with_its_lowest_byte() {
        let bytes: &[u8] = &[0, 1, 2, 3, 4];
        let picture_bytes = PictureBytes::from(bytes);

        let integer = picture_bytes.try_parse_integer(1);

        assert_eq!(integer, Ok(0x04030201));
    }
}
