mod collision;
mod command_card;
mod queue;
mod resolution;

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::TemplateCatalog;
        use keybind_application::catalog::Catalog;
        use keybind_application::command_card::CatalogGrids;
        use keybind_application::custom_keys::CustomKeys;
        use keybind_application::game::record::GameRecord;
        use keybind_application::game::source::GameSource as _;
        use keybind_application::modification::normal_form::NormalForm;
        use keybind_application::template::catalog::TemplateCatalog as _;
        use keybind_infrastructure_game_source_warcraft::GameSource;
        use warcraft_application::catalog::source::CatalogSource as _;
        use warcraft_infrastructure_catalog_source_json::CatalogSource;

        #[derive(Clone, Debug)]
        pub(crate) struct Game {
            pub(crate) game_record: GameRecord,
            pub(crate) catalog: Catalog,
            pub(crate) catalog_grids: CatalogGrids,
            pub(crate) normal_form: NormalForm,
        }

        pub(crate) fn game_factory() -> Game {
            let catalog_record = CatalogSource::from(()).try_read_catalog().unwrap();
            let game_catalog = warcraft_application::catalog::Catalog::from(catalog_record.clone());
            let game_source = GameSource::from((game_catalog, catalog_record));
            let game_record = game_source.try_read_game().unwrap();
            let catalog = Catalog::from(game_record.clone());
            let catalog_grids = CatalogGrids::from(&catalog);
            let templates = TemplateCatalog::from(()).try_read_templates().unwrap();
            let default_text = templates.default_template().text();
            let default_keys = CustomKeys::from((&catalog, default_text));
            let normal_form = NormalForm::from((&catalog, &catalog_grids, default_keys));
            Game {
                game_record,
                catalog,
                catalog_grids,
                normal_form,
            }
        }

        pub(crate) fn custom_keys_factory(game: &Game, text: &str) -> CustomKeys {
            let keys_import = game.normal_form.import_text(&game.catalog, text);
            keys_import.custom_keys().clone()
        }
    }
}
