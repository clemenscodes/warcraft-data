use domain_driven_design_application::domain::DomainService;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use keybind_core_binding::ability::ButtonBinding;
use keybind_core_catalog::{Catalog, CommandMirror, MorphMirror};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole, Hotkey};
use keybind_core_identity::ObjectIdentity;

const BUTTON_ROLES: [ButtonRole; 3] = [
    ButtonRole::OnButton,
    ButtonRole::OffButton,
    ButtonRole::ResearchButton,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct BindingMirrors;

impl Layer for BindingMirrors {
    type Layer = DomainLayer;
}

impl DomainService for BindingMirrors {}

impl BindingMirrors {
    pub(crate) fn mirror_commands(&self, custom_keys: CustomKeys) -> CustomKeys {
        CommandMirror::MIRRORS
            .into_iter()
            .fold(custom_keys, |custom_keys, mirror| {
                let Some(command_binding) = custom_keys.maybe_command_binding(mirror.command())
                else {
                    return custom_keys;
                };
                let position = command_binding.maybe_position();
                let hotkey = command_binding.maybe_hotkey();
                replace_on_button(custom_keys, mirror.ability(), position, hotkey)
            })
    }

    pub(crate) fn mirror_morphs(&self, custom_keys: CustomKeys) -> CustomKeys {
        MorphMirror::MIRRORS
            .into_iter()
            .fold(custom_keys, |custom_keys, mirror| {
                let ability_identity = AbilityIdentity::from(mirror.ability());
                let Some(ability_binding) = custom_keys.maybe_ability_binding(ability_identity)
                else {
                    return custom_keys;
                };
                let on_button = ability_binding.select_button(ButtonRole::OnButton);
                let position = on_button.maybe_position();
                let hotkey = on_button.maybe_hotkey();
                replace_on_button(custom_keys, mirror.morph_unit(), position, hotkey)
            })
    }

    pub(crate) fn mirror_talents(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        let talent_variants = catalog.talent_variants().iter();
        talent_variants.fold(custom_keys, |custom_keys, talent_variant| {
            let base_identity = AbilityIdentity::from(talent_variant.base_ability());
            let Some(base_binding) = custom_keys.maybe_ability_binding(base_identity).cloned()
            else {
                return custom_keys;
            };
            let talent_identity = AbilityIdentity::from(talent_variant.talent());
            custom_keys.change_ability(talent_identity, |talent_binding| {
                BUTTON_ROLES
                    .into_iter()
                    .fold(talent_binding, |talent_binding, button_role| {
                        let base_button = base_binding.select_button(button_role);
                        talent_binding.change_button(button_role, |button| {
                            mirror_button(
                                button,
                                base_button.maybe_position(),
                                base_button.maybe_hotkey(),
                            )
                        })
                    })
            })
        })
    }
}

fn replace_on_button(
    custom_keys: CustomKeys,
    object_identity: ObjectIdentity,
    position: Option<Coordinate>,
    hotkey: Option<Hotkey>,
) -> CustomKeys {
    if position.is_none() && hotkey.is_none() {
        return custom_keys;
    }
    let ability_identity = AbilityIdentity::from(object_identity);
    custom_keys.change_ability(ability_identity, |ability_binding| {
        ability_binding.change_button(ButtonRole::OnButton, |button| {
            mirror_button(button, position, hotkey)
        })
    })
}

fn mirror_button(
    button: ButtonBinding,
    position: Option<Coordinate>,
    hotkey: Option<Hotkey>,
) -> ButtonBinding {
    button.set_position(position).set_hotkey(hotkey)
}
