use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_image::size;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct ImageSize {
    size: size::ImageSize,
}

impl Layer for ImageSize {
    type Layer = ApplicationLayer;
}

impl ImageSize {
    pub fn width(&self) -> u32 {
        self.size.width()
    }

    pub fn height(&self) -> u32 {
        self.size.height()
    }

    pub fn count_pixels(&self) -> u64 {
        self.size.count_pixels()
    }
}

impl From<(u32, u32)> for ImageSize {
    fn from((width, height): (u32, u32)) -> Self {
        let size = size::ImageSize::from((width, height));
        Self { size }
    }
}

impl From<size::ImageSize> for ImageSize {
    fn from(size: size::ImageSize) -> Self {
        Self { size }
    }
}

impl From<ImageSize> for size::ImageSize {
    fn from(image_size: ImageSize) -> Self {
        image_size.size
    }
}

impl fmt::Display for ImageSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.size, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
