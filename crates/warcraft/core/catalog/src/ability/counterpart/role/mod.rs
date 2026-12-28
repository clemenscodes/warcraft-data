use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct AbilityRole {
    code: ObjectIdentity,
    button_position: Coordinate,
}

impl Layer for AbilityRole {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityRole {}

impl From<(ObjectIdentity, Coordinate)> for AbilityRole {
    fn from((code, button_position): (ObjectIdentity, Coordinate)) -> Self {
        Self {
            code,
            button_position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warcraft_core_grid::{Column, Row};

    #[test]
    fn a_role_is_a_code_in_a_position() {
        let code = ObjectIdentity::new("Abur");
        let [button_position, counterpart] = [Row::Bottom, Row::Middle]
            .map(|row| Coordinate::from((Column::RightEdge, row)));

        let ability_role = AbilityRole::from((code, button_position));

        assert_eq!(ability_role, AbilityRole::from((code, button_position)));
        assert_ne!(ability_role, AbilityRole::from((code, counterpart)));
        assert_ne!(
            ability_role,
            AbilityRole::from((ObjectIdentity::new("Asds"), button_position))
        );
    }
}
