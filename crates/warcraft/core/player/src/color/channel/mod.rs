use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

const GREATEST_CHANNEL: f32 = 255.0;
const OPACITY: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ColorChannels {
    channels: [u8; 3],
}

impl Layer for ColorChannels {
    type Layer = DomainLayer;
}

impl ValueObject for ColorChannels {}

impl From<[u8; 3]> for ColorChannels {
    fn from(channels: [u8; 3]) -> Self {
        Self { channels }
    }
}

impl From<ColorChannels> for [f32; 4] {
    fn from(color_channels: ColorChannels) -> Self {
        let [red, green, blue] = color_channels
            .channels
            .map(|channel| f32::from(channel) / GREATEST_CHANNEL);
        [red, green, blue, OPACITY]
    }
}

impl fmt::Display for ColorChannels {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.channels;
        write!(formatter, "cff{red:02x}{green:02x}{blue:02x}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_are_fractions_with_full_opacity() {
        let color_channels = ColorChannels::from([0xFF, 0x33, 0x00]);

        let channels = <[f32; 4]>::from(color_channels);

        assert_eq!(channels, [1.0, 0.2, 0.0, 1.0]);
    }

    #[test]
    fn channels_read_as_the_color_code_of_the_game() {
        let color_channels = ColorChannels::from([0xFF, 0x03, 0x00]);

        let code = color_channels.to_string();

        assert_eq!(code, "cffff0300");
    }
}
