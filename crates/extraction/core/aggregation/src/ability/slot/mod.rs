use crate::ability::text_search::AbilityTextSearch;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::coordinate::Coordinate;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct AbilitySlot<'source> {
    position: Coordinate,
    name: &'source str,
}

impl Layer for AbilitySlot<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for AbilitySlot<'_> {}

impl<'source> AbilitySlot<'source> {
    pub(crate) fn maybe_slot(
        position: Option<Coordinate>,
        text_search: AbilityTextSearch<'source>,
    ) -> Option<Self> {
        position.and_then(|position| text_search.maybe_name().map(|name| Self { position, name }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn an_ability_without_a_position_or_a_name_has_no_slot() {
        let game_data = game_data_factory(&[
            ("humanabilityfunc.txt", "[Aslo]\nButtonpos=1,2\n"),
            ("humanabilitystrings.txt", "[Aslo]\nName=Slow\n"),
        ]);
        let position = game_data
            .ability_buttons
            .maybe_entry("Aslo")
            .unwrap()
            .position;
        let candidates = [(position, "Aslo"), (position, "Adef"), (None, "Aslo")];

        let flags = candidates.map(|(position, identity_text)| {
            let text_search = AbilityTextSearch {
                game_data: &game_data,
                race: None,
                identity_text,
            };
            AbilitySlot::maybe_slot(position, text_search).is_some()
        });

        assert_eq!(flags, [true, false, false]);
    }
}
