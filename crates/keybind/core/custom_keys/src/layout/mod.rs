use crate::CustomKeys;
use alloc::collections::BTreeMap;
use alloc::string::ToString;
use keybind_core_hotkey::ButtonRole;
use keybind_core_key::letter::Letter;
use keybind_core_layout::GridLayout;

impl From<&CustomKeys> for GridLayout {
    fn from(custom_keys: &CustomKeys) -> Self {
        let mut letter_counts = BTreeMap::new();
        for ability_entry in custom_keys.ability_entries() {
            let ability_binding = ability_entry.ability_binding();
            let button = ability_binding.select_button(ButtonRole::OnButton);
            let maybe_letter = button.maybe_hotkey().and_then(|hotkey| {
                let hotkey_text = hotkey.to_string();
                let mut letters = hotkey_text.chars().take(1).flat_map(Letter::try_from);
                letters.next()
            });
            let maybe_cell = button.maybe_position().zip(maybe_letter);
            if let Some(cell) = maybe_cell {
                let letter_count: &mut usize = letter_counts.entry(cell).or_default();
                *letter_count += 1;
            }
        }
        Self::default().map_letters(|coordinate, default_letter| {
            letter_counts
                .iter()
                .filter(|((position, _), _)| *position == coordinate)
                .max_by_key(|(_, letter_count)| **letter_count)
                .map_or(default_letter, |((_, letter), _)| *letter)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::{CustomKeys, GridLayout};
        use keybind_core_catalog::tests::fixture::catalog_factory;

        pub fn grid_layout_factory(text: &str) -> GridLayout {
            let catalog = catalog_factory();
            GridLayout::from(&CustomKeys::from((&catalog, text)))
        }
    }

    #[test]
    fn a_file_without_a_hotkey_at_a_position_makes_the_default_layout() {
        let texts = ["", "[AHhb]\nHotkey=T", "[AHhb]\nButtonpos=0,0"];

        let grid_layouts = texts.map(fixture::grid_layout_factory);

        assert_eq!(grid_layouts, [GridLayout::default(); 3]);
    }

    #[test]
    fn the_most_frequent_letter_at_a_position_is_the_letter_of_the_cell() {
        let text = "[AHhb]\nHotkey=T\nButtonpos=0,0\n[AHbz]\nHotkey=T\nButtonpos=0,0\n[AHad]\nHotkey=Y\nButtonpos=0,0\n[AHds]\nHotkey=Y\nButtonpos=3,2";

        let grid_layout = fixture::grid_layout_factory(text);

        assert_eq!(grid_layout.to_string(), "TWERASDFZXCY");
    }

    #[test]
    fn a_hotkey_counts_with_the_first_character_of_its_text_where_it_is_a_letter() {
        let text = "[AHhb]\nHotkey=G,G,G\nButtonpos=0,0\n[AHbz]\nHotkey=F5\nButtonpos=1,0\n[AHad]\nHotkey=512\nButtonpos=2,0";

        let grid_layout = fixture::grid_layout_factory(text);

        assert_eq!(grid_layout.to_string(), "GFERASDFZXCV");
    }
}
