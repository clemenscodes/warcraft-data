use crate::unit::filter::RaceSelection;
use crate::unit::filter::mode_selection::ModeSelection;
use crate::unit::filter::search::SearchField;
use crate::unit::filter::visibility::UnitVisibility;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use warcraft_core_race::Race;
use warcraft_core_unit::UnitKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitFilterBlueprint {
    pub race: Race,
    pub modes: ModeSelection,
    pub kind: Option<UnitKind>,
    pub visibility: UnitVisibility,
    pub search_text: String,
    pub search_field: SearchField,
    pub search_races: RaceSelection,
}

impl Layer for UnitFilterBlueprint {
    type Layer = ApplicationLayer;
}

impl From<(Race, ModeSelection)> for UnitFilterBlueprint {
    fn from((race, modes): (Race, ModeSelection)) -> Self {
        Self {
            race,
            modes,
            kind: None,
            visibility: UnitVisibility::default(),
            search_text: String::new(),
            search_field: SearchField::default(),
            search_races: RaceSelection::default(),
        }
    }
}
