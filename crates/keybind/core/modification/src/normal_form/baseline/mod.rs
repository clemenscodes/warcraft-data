use domain_driven_design_application::domain::DomainService;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use keybind_core_ability::AbilityDefinition;
use keybind_core_catalog::Catalog;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::{Column, Coordinate, Row};
use keybind_core_hotkey::{AbilityIdentity, ButtonRole};
use keybind_core_object::Object;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct AbilityPositions;

impl Layer for AbilityPositions {
    type Layer = DomainLayer;
}

impl DomainService for AbilityPositions {}

impl AbilityPositions {
    pub(crate) fn complete_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        catalog
            .objects()
            .iter()
            .fold(custom_keys, complete_positions)
    }
}

fn complete_positions(custom_keys: CustomKeys, object: &Object) -> CustomKeys {
    let Some(definition) = object
        .definition()
        .maybe_ability()
        .filter(|definition| has_button(object, definition))
    else {
        return custom_keys;
    };
    let on_position = object.maybe_default_button_position();
    let research_position = object.maybe_default_research_button_position();
    let has_off_button = has_off_button(object, definition);
    let has_default_position = on_position.is_some() || research_position.is_some();
    let origin = Coordinate::from((Column::LeftEdge, Row::Top));
    let on_position = on_position.or((!has_default_position).then_some(origin));
    let ability_identity = AbilityIdentity::from(*object.identity());
    custom_keys.change_ability(ability_identity, |ability_binding| {
        let ability_binding = ability_binding
            .change_button(ButtonRole::OnButton, |button| {
                let position = button.maybe_position().or(on_position);
                button.set_position(position)
            })
            .change_button(ButtonRole::ResearchButton, |button| {
                let position = button.maybe_position().or(research_position);
                button.set_position(position)
            });
        if !has_off_button {
            return ability_binding;
        }
        let on_button = ability_binding.select_button(ButtonRole::OnButton);
        let on_position = on_button.maybe_position();
        let off_position = definition.off_state().maybe_button_position();
        ability_binding.change_button(ButtonRole::OffButton, |button| {
            let position = button.maybe_position().or(off_position).or(on_position);
            button.set_position(position)
        })
    })
}

fn has_button(object: &Object, definition: &AbilityDefinition) -> bool {
    object.has_visible_icon()
        && (object.maybe_default_button_position().is_some()
            || object.maybe_default_research_button_position().is_some()
            || has_off_button(object, definition))
}

fn has_off_button(object: &Object, definition: &AbilityDefinition) -> bool {
    definition.has_off_state() && !object.has_passive_icon()
}
