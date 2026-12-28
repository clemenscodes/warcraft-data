use crate::unit::filter::mode_selection::ModeSelectionError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitMode {
    #[default]
    Melee,
    Campaign,
}

impl Layer for UnitMode {
    type Layer = ApplicationLayer;
}

impl From<UnitMode> for warcraft_core_unit::UnitMode {
    fn from(unit_mode: UnitMode) -> Self {
        match unit_mode {
            UnitMode::Melee => Self::Melee,
            UnitMode::Campaign => Self::Campaign,
        }
    }
}

impl From<warcraft_core_unit::UnitMode> for UnitMode {
    fn from(unit_mode: warcraft_core_unit::UnitMode) -> Self {
        match unit_mode {
            warcraft_core_unit::UnitMode::Melee => Self::Melee,
            warcraft_core_unit::UnitMode::Campaign => Self::Campaign,
        }
    }
}

impl TryFrom<&str> for UnitMode {
    type Error = ModeSelectionError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        warcraft_core_unit::UnitMode::try_from(text)
            .map(Self::from)
            .map_err(|_| ModeSelectionError::from(text))
    }
}

impl fmt::Display for UnitMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit_mode = warcraft_core_unit::UnitMode::from(*self);
        fmt::Display::fmt(&unit_mode, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_mode_is_translated_into_its_counterpart_of_the_core() {
        let unit_modes = [UnitMode::Melee, UnitMode::Campaign];

        let counterparts = unit_modes.map(warcraft_core_unit::UnitMode::from);

        let expectation = [
            warcraft_core_unit::UnitMode::Melee,
            warcraft_core_unit::UnitMode::Campaign,
        ];
        assert_eq!(counterparts, expectation);
        assert_eq!(counterparts.map(UnitMode::from), unit_modes);
    }

    #[test]
    fn a_mode_is_parsed_from_the_text_it_reads_as() {
        let modes = [UnitMode::Melee, UnitMode::Campaign];

        let texts = modes.map(|mode| mode.to_string());

        let text_modes = texts
            .each_ref()
            .map(|text| UnitMode::try_from(text.as_str()));
        assert_eq!(texts, ["melee", "campaign"]);
        assert_eq!(text_modes, modes.map(Ok));
    }

    #[test]
    fn a_text_that_names_no_mode_is_an_error() {
        let text = "ladder";

        let error = UnitMode::try_from(text).unwrap_err();

        assert_eq!(error.to_string(), "`ladder` names no mode of the game");
    }
}
