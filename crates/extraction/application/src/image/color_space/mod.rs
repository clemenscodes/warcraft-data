use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use extraction_core_image::color_space;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub enum ColorSpace {
    LinearLight,
    StandardRedGreenBlue,
}

impl Layer for ColorSpace {
    type Layer = ApplicationLayer;
}

impl From<color_space::ColorSpace> for ColorSpace {
    fn from(color_space: color_space::ColorSpace) -> Self {
        match color_space {
            color_space::ColorSpace::LinearLight => Self::LinearLight,
            color_space::ColorSpace::StandardRedGreenBlue => Self::StandardRedGreenBlue,
        }
    }
}

impl From<ColorSpace> for color_space::ColorSpace {
    fn from(color_space: ColorSpace) -> Self {
        match color_space {
            ColorSpace::LinearLight => Self::LinearLight,
            ColorSpace::StandardRedGreenBlue => Self::StandardRedGreenBlue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_space_of_the_core_has_its_counterpart() {
        let color_spaces = [ColorSpace::LinearLight, ColorSpace::StandardRedGreenBlue];

        let counterparts = color_spaces
            .map(color_space::ColorSpace::from)
            .map(ColorSpace::from);

        assert_eq!(counterparts, color_spaces);
    }
}
