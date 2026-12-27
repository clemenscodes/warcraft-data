pub mod channel;

use channel::ColorChannels;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use warcraft_core_memory_value::byte::Byte;

#[repr(u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
pub enum PlayerColor {
    #[default]
    Red = 0,
    Blue = 1,
    Teal = 2,
    Purple = 3,
    Yellow = 4,
    Orange = 5,
    Green = 6,
    Pink = 7,
    Gray = 8,
    LightBlue = 9,
    DarkGreen = 10,
    Brown = 11,
    Maroon = 12,
    Navy = 13,
    Turquoise = 14,
    Violet = 15,
    Wheat = 16,
    Peach = 17,
    Mint = 18,
    Lavender = 19,
    Coal = 20,
    Snow = 21,
    Emerald = 22,
    Peanut = 23,
}

impl Layer for PlayerColor {
    type Layer = DomainLayer;
}

impl ValueObject for PlayerColor {}

impl PlayerColor {
    pub fn channels(&self) -> ColorChannels {
        ColorChannels::from(*self)
    }
}

impl From<PlayerColor> for ColorChannels {
    fn from(player_color: PlayerColor) -> Self {
        let channels = match player_color {
            PlayerColor::Red => [0xFF, 0x03, 0x03],
            PlayerColor::Blue => [0x00, 0x42, 0xFF],
            PlayerColor::Teal => [0x1B, 0xE7, 0xBA],
            PlayerColor::Purple => [0x55, 0x00, 0x81],
            PlayerColor::Yellow => [0xFE, 0xFC, 0x00],
            PlayerColor::Orange => [0xFE, 0x89, 0x0D],
            PlayerColor::Green => [0x21, 0xBF, 0x00],
            PlayerColor::Pink => [0xE4, 0x5C, 0xAF],
            PlayerColor::Gray => [0x93, 0x95, 0x96],
            PlayerColor::LightBlue => [0x7E, 0xBF, 0xF1],
            PlayerColor::DarkGreen => [0x10, 0x62, 0x47],
            PlayerColor::Brown => [0x4F, 0x2B, 0x05],
            PlayerColor::Maroon => [0x9C, 0x00, 0x00],
            PlayerColor::Navy => [0x00, 0x00, 0xC3],
            PlayerColor::Turquoise => [0x00, 0xEB, 0xFF],
            PlayerColor::Violet => [0xBD, 0x00, 0xFF],
            PlayerColor::Wheat => [0xEC, 0xCE, 0x87],
            PlayerColor::Peach => [0xF7, 0xA5, 0x8B],
            PlayerColor::Mint => [0xBF, 0xFF, 0x81],
            PlayerColor::Lavender => [0xDB, 0xB8, 0xEB],
            PlayerColor::Coal => [0x4F, 0x50, 0x55],
            PlayerColor::Snow => [0xEC, 0xF0, 0xFF],
            PlayerColor::Emerald => [0x00, 0x78, 0x1E],
            PlayerColor::Peanut => [0xA5, 0x6F, 0x34],
        };
        Self::from(channels)
    }
}

impl From<Byte> for PlayerColor {
    fn from(byte: Byte) -> Self {
        match byte.byte() {
            0 => Self::Red,
            1 => Self::Blue,
            2 => Self::Teal,
            3 => Self::Purple,
            4 => Self::Yellow,
            5 => Self::Orange,
            6 => Self::Green,
            7 => Self::Pink,
            8 => Self::Gray,
            9 => Self::LightBlue,
            10 => Self::DarkGreen,
            11 => Self::Brown,
            12 => Self::Maroon,
            13 => Self::Navy,
            14 => Self::Turquoise,
            15 => Self::Violet,
            16 => Self::Wheat,
            17 => Self::Peach,
            18 => Self::Mint,
            19 => Self::Lavender,
            20 => Self::Coal,
            21 => Self::Snow,
            22 => Self::Emerald,
            23 => Self::Peanut,
            _ => Self::default(),
        }
    }
}

impl From<PlayerColor> for Byte {
    fn from(player_color: PlayerColor) -> Self {
        Self::from(player_color as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_color_of_the_game_has_its_code() {
        let bytes = Vec::from_iter((0..24).map(Byte::from));

        let codes = bytes.into_iter().map(|byte| {
            let player_color = PlayerColor::from(byte);
            player_color.channels().to_string()
        });

        let expectation = [
            "cffff0303",
            "cff0042ff",
            "cff1be7ba",
            "cff550081",
            "cfffefc00",
            "cfffe890d",
            "cff21bf00",
            "cffe45caf",
            "cff939596",
            "cff7ebff1",
            "cff106247",
            "cff4f2b05",
            "cff9c0000",
            "cff0000c3",
            "cff00ebff",
            "cffbd00ff",
            "cffecce87",
            "cfff7a58b",
            "cffbfff81",
            "cffdbb8eb",
            "cff4f5055",
            "cffecf0ff",
            "cff00781e",
            "cffa56f34",
        ];
        assert_eq!(Vec::from_iter(codes), expectation);
    }

    #[test]
    fn a_byte_of_no_color_is_red() {
        let byte = Byte::from(24);

        let player_color = PlayerColor::from(byte);

        assert_eq!(player_color, PlayerColor::Red);
    }

    #[test]
    fn a_color_serializes_as_its_name() {
        let player_color = PlayerColor::LightBlue;

        let json = serde_json::to_string(&player_color).unwrap();

        let color_copy: PlayerColor = serde_json::from_str(&json).unwrap();
        assert_eq!(json, r#""LightBlue""#);
        assert_eq!(color_copy, player_color);
    }

    #[test]
    fn a_color_is_the_byte_of_the_memory() {
        let player_colors = [
            PlayerColor::Red,
            PlayerColor::Blue,
            PlayerColor::Teal,
            PlayerColor::Purple,
            PlayerColor::Yellow,
            PlayerColor::Orange,
            PlayerColor::Green,
            PlayerColor::Pink,
            PlayerColor::Gray,
            PlayerColor::LightBlue,
            PlayerColor::DarkGreen,
            PlayerColor::Brown,
            PlayerColor::Maroon,
            PlayerColor::Navy,
            PlayerColor::Turquoise,
            PlayerColor::Violet,
            PlayerColor::Wheat,
            PlayerColor::Peach,
            PlayerColor::Mint,
            PlayerColor::Lavender,
            PlayerColor::Coal,
            PlayerColor::Snow,
            PlayerColor::Emerald,
            PlayerColor::Peanut,
        ];

        let bytes = player_colors.map(Byte::from);

        let layout = [size_of::<PlayerColor>(), align_of::<PlayerColor>()];
        assert_eq!(
            bytes.map(u8::from),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23
            ]
        );
        assert_eq!(layout, [1, 1]);
    }
}
