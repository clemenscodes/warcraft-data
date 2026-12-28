#![no_std]

extern crate alloc;

mod error;
mod identity;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;
use domain_driven_design_application::aggregate_root::AggregateRoot;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
pub use error::GridLayoutError;
pub use identity::GridLayoutIdentity;
use keybind_core_grid::{Column, Coordinate, Row};
use keybind_core_key::letter::Letter;

const DEFAULT_TEXT: &str = "QWERASDFZXCV";

const COLUMNS: [Column; GridLayout::COLUMN_COUNT] = [
    Column::LeftEdge,
    Column::LeftCenter,
    Column::RightCenter,
    Column::RightEdge,
];

const ROWS: [Row; GridLayout::ROW_COUNT] = [Row::Top, Row::Middle, Row::Bottom];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct GridLayout {
    identity: GridLayoutIdentity,
    letters: [Letter; Self::CELL_COUNT],
}

impl Layer for GridLayout {
    type Layer = DomainLayer;
}

impl Entity for GridLayout {
    type Identity = GridLayoutIdentity;

    fn identity(&self) -> &Self::Identity {
        &self.identity
    }
}

impl AggregateRoot for GridLayout {}

impl GridLayout {
    pub const COLUMN_COUNT: usize = 4;
    pub const ROW_COUNT: usize = 3;
    pub const CELL_COUNT: usize = Self::COLUMN_COUNT * Self::ROW_COUNT;

    pub fn coordinates() -> impl Iterator<Item = Coordinate> {
        ROWS.into_iter()
            .flat_map(|row| COLUMNS.map(|column| Coordinate::from((column, row))))
    }

    pub fn letter(&self, coordinate: Coordinate) -> Letter {
        let index = Self::compute_index(coordinate);
        self.letters[index]
    }

    pub fn maybe_coordinate(&self, letter: Letter) -> Option<Coordinate> {
        Self::coordinates().find(|coordinate| self.letter(*coordinate) == letter)
    }

    pub fn swap_letters(self, source: Coordinate, target: Coordinate) -> Self {
        let Self {
            identity,
            mut letters,
        } = self;
        let source_index = Self::compute_index(source);
        let target_index = Self::compute_index(target);
        letters.swap(source_index, target_index);
        Self { identity, letters }
    }

    pub fn assign_letter(self, coordinate: Coordinate, letter: Letter) -> Self {
        let displaced_letter = self.letter(coordinate);
        let Self { identity, letters } = self;
        let mut letters = letters.map(|cell_letter| {
            if cell_letter == letter {
                displaced_letter
            } else {
                cell_letter
            }
        });
        let index = Self::compute_index(coordinate);
        letters[index] = letter;
        Self { identity, letters }
    }

    pub fn map_letters(self, change: impl Fn(Coordinate, Letter) -> Letter) -> Self {
        let Self { identity, letters } = self;
        let mut letters = letters;
        for (coordinate, letter) in Self::coordinates().zip(&mut letters) {
            *letter = change(coordinate, *letter);
        }
        Self { identity, letters }
    }

    fn compute_index(coordinate: Coordinate) -> usize {
        let row_index = usize::from(coordinate.row());
        let column_index = usize::from(coordinate.column());
        row_index * Self::COLUMN_COUNT + column_index
    }
}

impl From<[Letter; GridLayout::CELL_COUNT]> for GridLayout {
    fn from(letters: [Letter; Self::CELL_COUNT]) -> Self {
        let identity = GridLayoutIdentity;
        Self { identity, letters }
    }
}

impl Default for GridLayout {
    fn default() -> Self {
        DEFAULT_TEXT
            .parse()
            .expect("the default layout has a letter for every cell")
    }
}

impl FromStr for GridLayout {
    type Err = GridLayoutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let letters: Vec<Letter> = text
            .trim()
            .chars()
            .map(Letter::try_from)
            .collect::<Result<_, _>>()?;
        <[Letter; Self::CELL_COUNT]>::try_from(letters)
            .map(Self::from)
            .map_err(|letters| GridLayoutError::from(letters.len()))
    }
}

impl fmt::Display for GridLayout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = String::from_iter(self.letters.iter().map(Letter::character));
        formatter.write_str(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use keybind_core_key::letter::error::LetterError;

    #[test]
    fn the_default_layout_is_the_left_block_of_a_keyboard_in_qwerty() {
        let grid_layout = GridLayout::default();

        let text = grid_layout.to_string();

        assert_eq!(text, "QWERASDFZXCV");
        assert_eq!(grid_layout.identity(), &GridLayoutIdentity);
    }

    #[test]
    fn a_layout_has_twelve_cells_in_three_rows_of_four_columns() {
        let coordinates = Vec::from_iter(GridLayout::coordinates());

        assert_eq!(GridLayout::COLUMN_COUNT, 4);
        assert_eq!(GridLayout::ROW_COUNT, 3);
        assert_eq!(GridLayout::CELL_COUNT, 12);
        assert_eq!(coordinates.len(), GridLayout::CELL_COUNT);
        assert_eq!(coordinates[5].to_string(), "1,1");
    }

    #[test]
    fn every_cell_has_a_letter_and_every_letter_its_cell() {
        let grid_layout = GridLayout::default();
        let coordinate = Coordinate::from((Column::RightCenter, Row::Middle));

        let letter = grid_layout.letter(coordinate);

        assert_eq!(letter.character(), 'D');
        assert_eq!(grid_layout.maybe_coordinate(letter), Some(coordinate));
    }

    #[test]
    fn a_letter_outside_the_layout_has_no_cell() {
        let grid_layout = GridLayout::default();
        let letter = Letter::try_from('p').unwrap();

        let coordinate = grid_layout.maybe_coordinate(letter);

        assert_eq!(coordinate, None);
    }

    #[test]
    fn two_cells_swap_their_letters() {
        let grid_layout = GridLayout::default();
        let source = Coordinate::from((Column::LeftEdge, Row::Top));
        let target = Coordinate::from((Column::RightEdge, Row::Bottom));

        let grid_layout = grid_layout.swap_letters(source, target);

        assert_eq!(grid_layout.to_string(), "VWERASDFZXCQ");
    }

    #[test]
    fn a_letter_from_outside_the_layout_replaces_the_letter_of_the_cell() {
        let grid_layout = GridLayout::default();
        let coordinate = Coordinate::from((Column::LeftEdge, Row::Middle));
        let letter = Letter::try_from('p').unwrap();

        let grid_layout = grid_layout.assign_letter(coordinate, letter);

        assert_eq!(grid_layout.to_string(), "QWERPSDFZXCV");
    }

    #[test]
    fn a_letter_of_the_layout_leaves_the_letter_it_replaces_in_its_former_cell() {
        let grid_layout = GridLayout::default();
        let coordinate = Coordinate::from((Column::LeftEdge, Row::Top));
        let letters = ['V', 'Q'].map(|character| Letter::try_from(character).unwrap());

        let grid_layouts = letters.map(|letter| grid_layout.assign_letter(coordinate, letter));

        assert_eq!(
            grid_layouts.map(|grid_layout| grid_layout.to_string()),
            ["VWERASDFZXCQ", "QWERASDFZXCV"]
        );
    }

    #[test]
    fn a_change_of_the_letters_receives_the_coordinate_of_each() {
        let grid_layout = GridLayout::default();
        let cell_letter = Letter::try_from('p').unwrap();

        let grid_layout = grid_layout.map_letters(|coordinate, letter| match coordinate.row() {
            Row::Top | Row::Bottom => letter,
            Row::Middle => cell_letter,
        });

        assert_eq!(grid_layout.to_string(), "QWERPPPPZXCV");
    }

    #[test]
    fn a_layout_is_made_of_its_text_in_any_case() {
        let text = " qwertzuiopas ";

        let grid_layout: GridLayout = text.parse().unwrap();

        assert_eq!(grid_layout.to_string(), "QWERTZUIOPAS");
    }

    #[test]
    fn a_text_without_a_letter_for_every_cell_is_an_error() {
        let texts = ["", "QWERASDFZXC", "QWERASDFZXCVB"];

        let grid_layouts = texts.map(GridLayout::from_str);

        assert_eq!(
            grid_layouts,
            [0, 11, 13].map(|letter_count| Err(GridLayoutError::from(letter_count)))
        );
    }

    #[test]
    fn a_character_that_is_no_letter_is_an_error() {
        let text = "QWERASDFZXC1";

        let grid_layout = GridLayout::from_str(text);

        let letter_error = LetterError::from('1');
        assert_eq!(grid_layout, Err(GridLayoutError::from(letter_error)));
    }
}
