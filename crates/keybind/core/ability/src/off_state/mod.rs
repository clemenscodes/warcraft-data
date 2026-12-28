mod blueprint;

pub use blueprint::OffStateBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OffState {
    blueprint: OffStateBlueprint,
}

impl Layer for OffState {
    type Layer = DomainLayer;
}

impl ValueObject for OffState {}

impl From<OffStateBlueprint> for OffState {
    fn from(blueprint: OffStateBlueprint) -> Self {
        Self { blueprint }
    }
}

impl OffState {
    pub fn maybe_button_position(&self) -> Option<Coordinate> {
        self.blueprint.button_position
    }

    pub fn maybe_tip(&self) -> Option<&str> {
        self.blueprint.tip.as_deref()
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.blueprint.ubertip.as_deref()
    }

    pub fn maybe_icon(&self) -> Option<&str> {
        self.blueprint.icon.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    use keybind_core_grid::{Column, Row};

    #[test]
    fn an_off_state_contains_its_position_its_texts_and_its_icon() {
        let coordinate = Coordinate::from((Column::RightEdge, Row::Bottom));
        let blueprint = OffStateBlueprint {
            button_position: Some(coordinate),
            tip: Some(String::from("Stop Defending")),
            ubertip: Some(String::from("Deactivates defend")),
            icon: Some(String::from("passivebuttons/btndefend.blp")),
        };

        let off_state = OffState::from(blueprint);

        assert_eq!(off_state.maybe_button_position(), Some(coordinate));
        assert_eq!(off_state.maybe_tip(), Some("Stop Defending"));
        assert_eq!(off_state.maybe_ubertip(), Some("Deactivates defend"));
        assert_eq!(off_state.maybe_icon(), Some("passivebuttons/btndefend.blp"));
    }
}
