mod error;

use crate::coordinate::Coordinate;
use crate::custom_keys::CustomKeys;
use crate::key::letter::Letter;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::GridLayoutError;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct GridLayout {
    content: keybind_core_layout::GridLayout,
}

impl Layer for GridLayout {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_layout::GridLayout> for GridLayout {
    fn from(content: keybind_core_layout::GridLayout) -> Self {
        Self { content }
    }
}

impl From<GridLayout> for keybind_core_layout::GridLayout {
    fn from(grid_layout: GridLayout) -> Self {
        grid_layout.content
    }
}

impl From<&CustomKeys> for GridLayout {
    fn from(custom_keys: &CustomKeys) -> Self {
        let content = keybind_core_layout::GridLayout::from(custom_keys.content());
        Self { content }
    }
}

impl GridLayout {
    pub const COLUMN_COUNT: usize = keybind_core_layout::GridLayout::COLUMN_COUNT;
    pub const ROW_COUNT: usize = keybind_core_layout::GridLayout::ROW_COUNT;
    pub const CELL_COUNT: usize = keybind_core_layout::GridLayout::CELL_COUNT;

    pub fn coordinates() -> impl Iterator<Item = Coordinate> {
        keybind_core_layout::GridLayout::coordinates().map(Coordinate::from)
    }

    pub fn letter(&self, coordinate: Coordinate) -> Letter {
        let core_coordinate = keybind_core_grid::Coordinate::from(coordinate);
        Letter::from(self.content.letter(core_coordinate))
    }

    pub fn maybe_coordinate(&self, letter: Letter) -> Option<Coordinate> {
        let core_letter = keybind_core_key::letter::Letter::from(letter);
        let coordinate = self.content.maybe_coordinate(core_letter);
        coordinate.map(Coordinate::from)
    }

    pub fn swap_letters(self, source: Coordinate, target: Coordinate) -> Self {
        let core_source = keybind_core_grid::Coordinate::from(source);
        let core_target = keybind_core_grid::Coordinate::from(target);
        Self {
            content: self.content.swap_letters(core_source, core_target),
        }
    }

    pub fn assign_letter(self, coordinate: Coordinate, letter: Letter) -> Self {
        let core_coordinate = keybind_core_grid::Coordinate::from(coordinate);
        let core_letter = keybind_core_key::letter::Letter::from(letter);
        Self {
            content: self.content.assign_letter(core_coordinate, core_letter),
        }
    }
}

impl FromStr for GridLayout {
    type Err = GridLayoutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let grid_layout = text.parse::<keybind_core_layout::GridLayout>();
        grid_layout.map(Self::from).map_err(GridLayoutError::from)
    }
}

impl fmt::Display for GridLayout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layout_has_a_letter_for_every_cell() {
        let grid_layout = GridLayout::default();

        let letters = GridLayout::coordinates()
            .map(|coordinate| grid_layout.letter(coordinate).character());

        assert_eq!(letters.collect::<String>(), grid_layout.to_string());
        assert_eq!(GridLayout::coordinates().count(), GridLayout::CELL_COUNT);
    }

    #[test]
    fn a_letter_has_the_cell_it_was_assigned_to() {
        let coordinate = "1,0".parse().unwrap();
        let letter = Letter::try_from('P').unwrap();

        let grid_layout = GridLayout::default().assign_letter(coordinate, letter);

        let swap_layout = grid_layout.swap_letters(Coordinate::default(), coordinate);
        assert_eq!(grid_layout.to_string(), "QPERASDFZXCV");
        assert_eq!(grid_layout.maybe_coordinate(letter), Some(coordinate));
        assert_eq!(GridLayout::default().maybe_coordinate(letter), None);
        assert_eq!(swap_layout.to_string(), "PQERASDFZXCV");
    }

    #[test]
    fn a_text_is_a_layout_where_it_has_a_letter_for_every_cell() {
        let texts = ["QWERASDFYXCV", "QWER"];

        let [grid_layout, error_layout] = texts.map(str::parse::<GridLayout>);

        assert_eq!(grid_layout.unwrap().to_string(), "QWERASDFYXCV");
        assert_eq!(
            error_layout.unwrap_err().to_string(),
            keybind_core_layout::GridLayoutError::from(4).to_string()
        );
    }
}
