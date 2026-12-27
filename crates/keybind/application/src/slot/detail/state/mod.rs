use crate::slot::detail::query::SlotDetailQuery;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_command_card::GridRole;
use keybind_core_hotkey::AbilityIdentity;
use warcraft_core_catalog::Catalog;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) enum StateDisplay {
    OnState,
    OffState,
    BothStates,
}

impl Layer for StateDisplay {
    type Layer = ApplicationLayer;
}

impl From<(&Catalog, &SlotDetailQuery<'_>, AbilityIdentity)> for StateDisplay {
    fn from(
        (catalog, detail_query, ability_identity): (
            &Catalog,
            &SlotDetailQuery<'_>,
            AbilityIdentity,
        ),
    ) -> Self {
        let ability = ability_identity.object_identity();
        let has_uprooted_form = detail_query.grid_role() == GridRole::UprootedForm;
        if has_uprooted_form || !catalog.has_alternate_state(ability) {
            return Self::OnState;
        }
        let morph_unit = catalog.maybe_morph_unit(ability);
        let has_alternate_host = detail_query.maybe_host_unit().is_some_and(|host_unit| {
            catalog.has_alternate_start(host_unit) || morph_unit == Some(host_unit)
        });
        if has_alternate_host {
            Self::OffState
        } else if morph_unit.is_some() || catalog.has_alternate_unit(ability) {
            Self::OnState
        } else {
            Self::BothStates
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keybind_core_custom_keys::CustomKeys;
    use keybind_core_slot::SlotIdentity;
    use warcraft_core_catalog::tests::fixture::catalog_factory;
    use warcraft_core_identity::ObjectIdentity;

    mod helper {
        use super::*;

        pub(super) fn state_display_factory(
            ability: &'static str,
            host_unit: Option<&'static str>,
            grid_role: GridRole,
        ) -> StateDisplay {
            let catalog = catalog_factory();
            let custom_keys = CustomKeys::default();
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(ability));
            let slot_identity = SlotIdentity::Ability { ability_identity };
            let detail_query = SlotDetailQuery::from((&custom_keys, slot_identity))
                .set_host_unit(host_unit.map(ObjectIdentity::new))
                .set_grid_role(grid_role);
            StateDisplay::from((&catalog, &detail_query, ability_identity))
        }
    }

    #[test]
    fn a_toggle_displays_both_states() {
        let grid_role = GridRole::MainCommand;

        let state_displays = [
            helper::state_display_factory("Adef", Some("hfoo"), grid_role),
            helper::state_display_factory("Adef", None, grid_role),
        ];

        assert_eq!(state_displays, [StateDisplay::BothStates; 2]);
    }

    #[test]
    fn a_host_that_starts_in_the_alternate_state_displays_the_off_state() {
        let grid_role = GridRole::MainCommand;

        let state_displays = [
            helper::state_display_factory("Amil", Some("hmil"), grid_role),
            helper::state_display_factory("Aro1", Some("etol"), grid_role),
        ];

        assert_eq!(state_displays, [StateDisplay::OffState; 2]);
    }

    #[test]
    fn every_other_ability_displays_the_on_state() {
        let grid_role = GridRole::MainCommand;

        let state_displays = [
            helper::state_display_factory("AHhb", Some("Hpal"), grid_role),
            helper::state_display_factory("Aro1", Some("etol"), GridRole::UprootedForm),
            helper::state_display_factory("Aro1", None, grid_role),
        ];

        assert_eq!(state_displays, [StateDisplay::OnState; 3]);
    }
}
