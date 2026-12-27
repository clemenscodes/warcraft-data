use crate::grid::{Grid, GridBehavior, GridQuery};
use crate::template::Template;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
use keybind_core_command_card::{GridRole, UnitGrids};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_slot::SlotIdentity;
use warcraft_core_catalog::Catalog;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TemplatePreview {
    template: Template,
    grid_layout: GridLayout,
    command_grid: Grid,
    research_grid: Grid,
}

impl Layer for TemplatePreview {
    type Layer = ApplicationLayer;
}

impl ReadModel for TemplatePreview {}

impl From<(&Catalog, &UnitGrids, &CustomKeys, &Template)> for TemplatePreview {
    fn from(
        (catalog, unit_grids, default_keys, template): (
            &Catalog,
            &UnitGrids,
            &CustomKeys,
            &Template,
        ),
    ) -> Self {
        let template_keys = CustomKeys::from((catalog, template.text()));
        let grid_layout = GridLayout::from(&template_keys);
        let custom_keys = template_keys.overlay_base(default_keys.clone());
        let command_slots = list_slots(unit_grids, GridRole::MainCommand);
        let research_slots = list_slots(unit_grids, GridRole::HeroSkillTree);
        let command_query = GridQuery::from((&custom_keys, &command_slots[..], grid_layout));
        let research_query = GridQuery::from((&custom_keys, &research_slots[..], grid_layout))
            .set_grid_behavior(GridBehavior::ResearchMenu);
        Self {
            template: template.clone(),
            grid_layout,
            command_grid: Grid::from((catalog, command_query)),
            research_grid: Grid::from((catalog, research_query)),
        }
    }
}

impl TemplatePreview {
    pub fn template(&self) -> &Template {
        &self.template
    }

    pub fn grid_layout(&self) -> &GridLayout {
        &self.grid_layout
    }

    pub fn command_grid(&self) -> &Grid {
        &self.command_grid
    }

    pub fn research_grid(&self) -> &Grid {
        &self.research_grid
    }
}

fn list_slots(unit_grids: &UnitGrids, grid_role: GridRole) -> Vec<SlotIdentity> {
    let command_card = unit_grids.maybe_command_card(grid_role).into_iter();
    command_card
        .flat_map(|command_card| command_card.slot_identities())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::query::tests::fixture::custom_keys_factory;
    use crate::grid::query::tests::fixture::token_factory;
    use crate::template::tests::fixture::template_factory;
    use warcraft_core_catalog::tests::fixture::catalog_factory;
    use warcraft_core_identity::ObjectIdentity;

    #[test]
    fn a_preview_displays_a_unit_under_the_template_and_the_default_keys() {
        let catalog = catalog_factory();
        let unit_grids = UnitGrids::from((&catalog, ObjectIdentity::new("Hpal")));
        let default_keys = custom_keys_factory(
            "[AHhb]\nHotkey=T\nButtonpos=0,2\nResearchhotkey=T\nResearchbuttonpos=0,0\n",
        );
        let template = template_factory("[AHhb]\nHotkey=J\n[AHds]\nHotkey=K\nButtonpos=1,2\n");

        let preview = TemplatePreview::from((&catalog, &unit_grids, &default_keys, &template));

        let command_tokens = preview.command_grid().tiles().iter().filter_map(|tile| {
            let slot_identity = tile.maybe_slot();
            slot_identity.map(|slot_identity| (slot_identity.text(), tile.hotkey_token()))
        });
        let command_tokens: Vec<_> = command_tokens.collect();
        let research_tile = &preview.research_grid().tiles()[0];
        assert_eq!(
            command_tokens,
            [("AHhb", token_factory('J')), ("AHds", token_factory('K'))]
        );
        assert_eq!(research_tile.name(), "Holy Light");
        assert_eq!(research_tile.hotkey_token(), token_factory('T'));
        assert_eq!(preview.grid_layout().to_string(), "QWERASDFZKCV");
        assert_eq!(preview.template(), &template);
    }
}
