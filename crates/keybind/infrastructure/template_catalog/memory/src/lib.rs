mod game_template;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use keybind_application::template::{Template, Templates};
use std::convert::Infallible;

const DEFAULT_TEMPLATE: (&str, &str, &str) = (
    "Default",
    "Stock Warcraft III hotkeys, exactly what the game ships with",
    include_str!("../assets/game/default.txt"),
);

const ALTERNATIVES: [(&str, &str, &str); 6] = [
    (
        "Clemens (QWERTY)",
        "Clemens' DotA-like layout for QWERTY keyboards",
        include_str!("../assets/clemens/qwerty.txt"),
    ),
    (
        "Clemens (QWERTZ)",
        "Clemens' DotA-like layout for QWERTZ keyboards",
        include_str!("../assets/clemens/qwertz.txt"),
    ),
    (
        "Clemens (AZERTY)",
        "Clemens' DotA-like layout for AZERTY keyboards",
        include_str!("../assets/clemens/azerty.txt"),
    ),
    (
        "NEO (QWERTY)",
        "Neo's (Back2Warcraft) optimized layout adapted for QWERTY keyboards",
        include_str!("../assets/neo/qwerty.txt"),
    ),
    (
        "NEO (QWERTZ)",
        "Neo's (Back2Warcraft) optimized layout adapted for QWERTZ keyboards",
        include_str!("../assets/neo/qwertz.txt"),
    ),
    (
        "NEO (AZERTY)",
        "Neo's (Back2Warcraft) optimized layout converted for AZERTY keyboards",
        include_str!("../assets/neo/azerty.txt"),
    ),
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct TemplateCatalog;

impl Layer for TemplateCatalog {
    type Layer = InfrastructureLayer;
}

impl Adapter for TemplateCatalog {}

impl Port for TemplateCatalog {}

impl DrivenPort for TemplateCatalog {}

impl From<()> for TemplateCatalog {
    fn from((): ()) -> Self {
        Self
    }
}

impl keybind_application::template::catalog::TemplateCatalog for TemplateCatalog {
    type TemplateCatalogError = Infallible;

    fn try_read_templates(&self) -> Result<Templates, Self::TemplateCatalogError> {
        let default_template = Template::from(DEFAULT_TEMPLATE);
        let alternatives = ALTERNATIVES.map(Template::from).to_vec();
        Ok(Templates::from((default_template, alternatives)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_template::tests::fixture::game_factory;
    use keybind_application::template::catalog::TemplateCatalog as _;
    use keybind_application::template::default_text::DefaultText;
    use keybind_application::template::gallery::TemplateGallery;

    #[test]
    fn every_template_fills_the_command_card_of_the_preview() {
        let game = game_factory();
        let gallery = TemplateGallery::from((game.catalog, TemplateCatalog::from(())));

        let previews = gallery.try_resolve_previews().unwrap();

        let names = previews.iter().map(|preview| preview.template().name());
        let names: Vec<_> = names.collect();
        let template_names = [
            "Default",
            "Clemens (QWERTY)",
            "Clemens (QWERTZ)",
            "Clemens (AZERTY)",
            "NEO (QWERTY)",
            "NEO (QWERTZ)",
            "NEO (AZERTY)",
        ];
        assert_eq!(names, template_names);
        assert!(previews.iter().all(|preview| {
            let mut tiles = preview.command_grid().tiles().iter();
            tiles.any(|tile| tile.maybe_slot().is_some())
        }));
    }

    #[test]
    fn the_default_template_is_the_text_of_the_game() {
        let template_catalog = TemplateCatalog::from(());

        let templates = template_catalog.try_read_templates().unwrap();

        let default_template = templates.default_template();
        assert_eq!(default_template.name(), "Default");
        assert_eq!(default_template.text(), DEFAULT_TEMPLATE.2);
    }

    #[test]
    fn the_default_template_is_the_text_the_catalog_yields() {
        let game = game_factory();

        let default_text = DefaultText::from(&game.catalog);

        assert!(default_text.text() == DEFAULT_TEMPLATE.2);
    }
}
