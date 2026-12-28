use crate::icon_path::IconPath;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::coordinate::Coordinate;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_rule::game_data::GameData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct TalentButton {
    icon: String,
    position: Coordinate,
    research_position: Option<Coordinate>,
}

impl Layer for TalentButton {
    type Layer = DomainLayer;
}

impl ValueObject for TalentButton {}

impl TalentButton {
    pub(crate) fn maybe_button(game_data: &GameData, ability: &RecordIdentity) -> Option<Self> {
        let identity_text = ability.text();
        let button = game_data
            .ability_buttons
            .maybe_similar_entry(identity_text)?;
        let icon_text = game_data.ability_icons.icons().maybe_path(identity_text);
        let icon = icon_text.map(IconPath::from).and_then(IconPath::maybe_text);
        icon.zip(button.position).map(|(icon, position)| Self {
            icon,
            position,
            research_position: button.research_position,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn a_button_without_an_icon_or_a_position_is_absent() {
        let button_text = "[AHhb]\nButtonpos=0,2\n[AHds]\nButtonpos=0,2\n[AHre]\nUntip=a\n";
        let game_data = game_data_factory(&[
            ("humanabilityfunc.txt", button_text),
            ("abilityskin.txt", "[AHhb]\nArt=A.blp\n[AHre]\nArt=B.blp\n"),
        ]);

        let flags = ["AHhb", "AHds", "AHre", "AHad"].map(|identity_text| {
            let ability = RecordIdentity::from(identity_text);
            TalentButton::maybe_button(&game_data, &ability).is_some()
        });

        assert_eq!(flags, [true, false, false, false]);
    }
}
