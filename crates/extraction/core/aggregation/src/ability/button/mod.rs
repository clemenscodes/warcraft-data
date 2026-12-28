use crate::ability::slot::AbilitySlot;
use crate::ability::text_search::AbilityTextSearch;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_rule::ability::button::AbilityButton;
use extraction_core_rule::entries::Entries;
use extraction_core_rule::game_data::GameData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct SeparateButtons {
    buttons: Entries<AbilityButton>,
}

impl Layer for SeparateButtons {
    type Layer = DomainLayer;
}

impl ValueObject for SeparateButtons {}

impl SeparateButtons {
    pub(crate) fn buttons(self) -> Entries<AbilityButton> {
        self.buttons
    }

    fn group_slots(game_data: &GameData) -> BTreeMap<AbilitySlot<'_>, Vec<&str>> {
        let mut slots: BTreeMap<AbilitySlot<'_>, Vec<&str>> = BTreeMap::new();
        for (identity_text, button) in &game_data.ability_buttons {
            let text_search = AbilityTextSearch {
                game_data,
                race: None,
                identity_text,
            };
            if let Some(slot) = AbilitySlot::maybe_slot(button.position, text_search) {
                slots.entry(slot).or_default().push(identity_text);
            }
        }
        slots
    }

    fn select_shared_identities(game_data: &GameData) -> BTreeSet<RecordIdentity> {
        let has_off_state = |identity_text: &str| {
            game_data
                .ability_buttons
                .maybe_entry(identity_text)
                .is_some_and(|button| button.off_position.is_some())
        };
        Self::group_slots(game_data)
            .into_values()
            .filter(|identity_texts| match identity_texts.as_slice() {
                [identity_text, counterpart_text] => {
                    has_off_state(identity_text) != has_off_state(counterpart_text)
                }
                _ => false,
            })
            .flatten()
            .map(RecordIdentity::from)
            .collect()
    }

    fn separate_button(button: &AbilityButton) -> AbilityButton {
        match button.off_position {
            Some(_) => AbilityButton {
                research_position: None,
                ..button.clone()
            },
            None => AbilityButton {
                position: None,
                ..button.clone()
            },
        }
    }
}

impl From<&GameData> for SeparateButtons {
    fn from(game_data: &GameData) -> Self {
        let shared_identities = Self::select_shared_identities(game_data);
        let buttons = (&game_data.ability_buttons)
            .into_iter()
            .map(|(identity_text, button)| {
                let identity = RecordIdentity::from(identity_text.as_str());
                let button = if shared_identities.contains(&identity) {
                    Self::separate_button(button)
                } else {
                    button.clone()
                };
                (identity_text.clone(), button)
            })
            .collect();
        Self { buttons }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    mod fixture {
        use super::*;

        pub(super) fn presences_factory(button_text: &str) -> [(bool, bool); 2] {
            let game_data = game_data_factory(&[
                ("humanabilityfunc.txt", button_text),
                (
                    "humanabilitystrings.txt",
                    "[ANia]\nName=Incinerate\n[ANic]\nName=Incinerate\n",
                ),
            ]);
            let buttons = SeparateButtons::from(&game_data).buttons();
            ["ANia", "ANic"].map(|identity_text| {
                let button = buttons.maybe_entry(identity_text).unwrap();
                (
                    button.position.is_some(),
                    button.research_position.is_some(),
                )
            })
        }
    }

    #[test]
    fn a_toggle_and_a_passive_in_one_slot_have_separate_positions() {
        let button_text = "[ANia]\nButtonpos=2,2\nUnbuttonpos=2,2\nResearchbuttonpos=2,0\n\
                             [ANic]\nButtonpos=2,2\nResearchbuttonpos=2,0\n";

        let presences = fixture::presences_factory(button_text);

        assert_eq!(presences, [(true, false), (false, true)]);
    }

    #[test]
    fn abilities_with_the_same_states_retain_their_positions() {
        let button_text = "[ANia]\nButtonpos=2,2\nResearchbuttonpos=2,0\n\
                             [ANic]\nButtonpos=2,2\nResearchbuttonpos=2,0\n";

        let presences = fixture::presences_factory(button_text);

        assert_eq!(presences, [(true, true); 2]);
    }

    #[test]
    fn abilities_in_different_slots_retain_their_positions() {
        let button_text = "[ANia]\nButtonpos=1,2\nUnbuttonpos=1,2\nResearchbuttonpos=1,0\n\
                             [ANic]\nButtonpos=2,2\nResearchbuttonpos=2,0\n\
                             [Adef]\nResearchbuttonpos=2,0\n";

        let presences = fixture::presences_factory(button_text);

        assert_eq!(presences, [(true, true); 2]);
    }
}
