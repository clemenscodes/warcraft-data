mod query;

use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::read_model::ReadModel;
pub use query::DropQuery;
use warcraft_core_catalog::Catalog;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DropDecision {
    Permission,
    Obstruction { ability_name: String },
}

impl Layer for DropDecision {
    type Layer = ApplicationLayer;
}

impl ReadModel for DropDecision {}

impl From<(&Catalog, DropQuery<'_>)> for DropDecision {
    fn from((catalog, drop_query): (&Catalog, DropQuery<'_>)) -> Self {
        let Some(slot_identity) = drop_query.maybe_obstacle() else {
            return Self::Permission;
        };
        let object = catalog.maybe_object(slot_identity.object_identity());
        let object_name = object.and_then(|object| object.names().first());
        let ability_name = object_name.map_or(slot_identity.text(), String::as_str);
        Self::Obstruction {
            ability_name: String::from(ability_name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::GridBehavior;
    use crate::grid::query::tests::fixture::{coordinate_factory, custom_keys_factory};
    use keybind_core_slot::SlotIdentity;
    use keybind_core_slot::tests::fixture::{ability_factory, command_factory};
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    const KEYS_TEXT: &str = r#"[AHds]
Buttonpos=0,0
Researchbuttonpos=0,0
[Adef]
Buttonpos=0,1
Unbuttonpos=1,1
[CmdStop]
Buttonpos=2,2
"#;

    mod helper {
        use super::*;

        pub(super) fn decision_factory(
            slot_identities: &[SlotIdentity],
            grid_behavior: GridBehavior,
            source: &str,
            target: &str,
        ) -> DropDecision {
            let catalog = catalog_factory();
            let custom_keys = custom_keys_factory(KEYS_TEXT);
            let source = coordinate_factory(source);
            let target = coordinate_factory(target);
            let drop_query = DropQuery::from((
                &custom_keys,
                slot_identities,
                grid_behavior,
                source,
                target,
            ));
            DropDecision::from((&catalog, drop_query))
        }
    }

    #[test]
    fn a_cell_of_an_off_state_obstructs_the_drop_of_another_slot() {
        let slot_identities = [
            command_factory("CmdStop"),
            ability_factory("AHds"),
            ability_factory("Adef"),
        ];

        let decisions = [GridBehavior::CommandCard, GridBehavior::AlternateForm]
            .map(|behavior| helper::decision_factory(&slot_identities, behavior, "0,0", "1,1"));

        let ability_name = String::from("Defend");
        let obstruction = DropDecision::Obstruction { ability_name };
        assert_eq!(decisions, [obstruction.clone(), obstruction]);
    }

    #[test]
    fn a_drop_is_permitted_where_no_off_state_reserves_the_cell() {
        let slot_identities = [ability_factory("AHds"), ability_factory("Adef")];
        let behavior = GridBehavior::CommandCard;

        let decisions = [
            helper::decision_factory(&slot_identities, behavior, "0,0", "3,0"),
            helper::decision_factory(&slot_identities, behavior, "0,0", "0,1"),
            helper::decision_factory(&slot_identities, behavior, "0,1", "1,1"),
            helper::decision_factory(&slot_identities, behavior, "3,2", "1,1"),
            helper::decision_factory(&slot_identities, GridBehavior::ResearchMenu, "0,0", "1,1"),
        ];

        assert_eq!(decisions, [const { DropDecision::Permission }; 5]);
    }

    #[test]
    fn an_ability_without_a_name_is_named_by_its_identity() {
        let catalog = Catalog::default();
        let custom_keys = custom_keys_factory(KEYS_TEXT);
        let slot_identities = [ability_factory("AHds"), ability_factory("Adef")];
        let drop_query = DropQuery::from((
            &custom_keys,
            &slot_identities[..],
            GridBehavior::CommandCard,
            coordinate_factory("0,0"),
            coordinate_factory("1,1"),
        ));

        let decision = DropDecision::from((&catalog, drop_query));

        let ability_name = String::from("Adef");
        assert_eq!(decision, DropDecision::Obstruction { ability_name });
    }
}
