pub(crate) mod cells;
pub(crate) mod tooltip;

use crate::text::placeholder::PlaceholderText;
use alloc::string::String;
use cells::SourceCells;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::object::position::ButtonPositions;
use tooltip::Tooltip;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct ObjectSource<'source> {
    pub(crate) game_data: &'source GameData,
    pub(crate) identity_text: &'source str,
}

impl Layer for ObjectSource<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for ObjectSource<'_> {}

impl<'source> ObjectSource<'source> {
    pub(crate) fn identity(&self) -> RecordIdentity {
        RecordIdentity::from(self.identity_text)
    }

    pub(crate) fn cells(&self) -> SourceCells<'source> {
        SourceCells::from((self.game_data, self.identity_text))
    }

    pub(crate) fn button_positions(&self) -> ButtonPositions {
        self.game_data
            .button_positions
            .maybe_similar_entry(self.identity_text)
            .copied()
            .unwrap_or_default()
    }

    pub(crate) fn resolve_tooltip(&self) -> Tooltip {
        self.game_data
            .object_texts
            .maybe_similar_entry(self.identity_text)
            .map(|object_text| Tooltip::from((self.game_data, object_text)))
            .unwrap_or_default()
    }

    pub(crate) fn resolve_text(&self, text: &str) -> String {
        let placeholder_text = PlaceholderText::from((self.game_data, text));
        String::from(placeholder_text)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;
        use alloc::format;
        use extraction_core_record::identity::IdentityList;
        use extraction_core_rule::Rule;
        use extraction_core_rule::archive_path::ArchivePath;
        use extraction_core_rule::source_file::SourceFile;

        pub(crate) fn game_data_factory(files: &[(&str, &str)]) -> GameData {
            let source_files = files.iter().map(|(file_name, text)| {
                let prefix = if file_name.ends_with("strings.txt") {
                    "war3.w3mod:_locales/enus.w3mod:units"
                } else {
                    "war3.w3mod:units"
                };
                let path_text = format!("{prefix}/{file_name}");
                let text = if file_name.ends_with(".slk") {
                    table_text_factory(text)
                } else {
                    String::from(*text)
                };
                let path = ArchivePath::from(path_text.as_str());
                SourceFile::try_from((path, text.as_bytes())).unwrap()
            });
            source_files.fold(GameData::default(), |game_data, source_file| {
                game_data.append_file(&source_file)
            })
        }

        pub(crate) fn identity_list_factory(texts: &[&str]) -> IdentityList {
            texts
                .iter()
                .map(|text| RecordIdentity::from(*text))
                .collect()
        }

        fn table_text_factory(text: &str) -> String {
            let cell_lines = text.lines().zip(1..).flat_map(|(row, row_index)| {
                row.split('|').zip(1..).map(move |(cell, column_index)| {
                    format!("C;X{column_index};Y{row_index};K\"{cell}\"\n")
                })
            });
            let cell_text: String = cell_lines.collect();
            format!("ID;P\n{cell_text}E\n")
        }
    }

    #[test]
    fn an_object_without_an_entry_has_neither_positions_nor_a_tooltip() {
        let game_data = GameData::default();
        let source = ObjectSource {
            game_data: &game_data,
            identity_text: "hfoo",
        };

        let positions = source.button_positions();

        assert_eq!(positions, ButtonPositions::default());
        assert_eq!(source.resolve_tooltip(), Tooltip::default());
    }

    #[test]
    fn the_case_of_an_identity_is_irrelevant() {
        let button_text = "[hfoo]\nButtonpos=1,2\n";
        let game_data = fixture::game_data_factory(&[("humanunitfunc.txt", button_text)]);
        let source = ObjectSource {
            game_data: &game_data,
            identity_text: "HFOO",
        };

        let positions = source.button_positions();

        assert!(positions.position.is_some());
        assert_eq!(source.identity(), RecordIdentity::from("hfoo"));
    }
}
