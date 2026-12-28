use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct ImageSize {
    width: u32,
    height: u32,
}

impl Layer for ImageSize {
    type Layer = DomainLayer;
}

impl ValueObject for ImageSize {}

impl ImageSize {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn count_pixels(&self) -> u64 {
        let width = u64::from(self.width);
        let height = u64::from(self.height);
        width * height
    }
}

impl From<(u32, u32)> for ImageSize {
    fn from((width, height): (u32, u32)) -> Self {
        Self { width, height }
    }
}

impl fmt::Display for ImageSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { width, height } = self;
        write!(formatter, "{width}x{height}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_size_yields_its_width_its_height_and_its_pixels() {
        let width = 64;
        let height = 32;

        let size = ImageSize::from((width, height));

        assert_eq!(size.width(), 64);
        assert_eq!(size.height(), 32);
        assert_eq!(size.count_pixels(), 2048);
        assert_eq!(size.to_string(), "64x32");
    }
}
