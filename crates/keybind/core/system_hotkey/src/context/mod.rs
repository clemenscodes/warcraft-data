use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum HotkeyContext {
    #[default]
    EveryRole,
    Player,
    Observer,
    Replay,
}

impl Layer for HotkeyContext {
    type Layer = DomainLayer;
}

impl ValueObject for HotkeyContext {}

impl HotkeyContext {
    pub fn overlaps(&self, counterpart: Self) -> bool {
        *self == counterpart || *self == Self::EveryRole || counterpart == Self::EveryRole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_context_overlaps_itself_and_the_context_of_every_role() {
        let contexts = [
            HotkeyContext::EveryRole,
            HotkeyContext::Player,
            HotkeyContext::Observer,
            HotkeyContext::Replay,
        ];

        let overlaps = contexts
            .map(|context| contexts.map(|counterpart| context.overlaps(counterpart)));

        let expectation = [
            [true, true, true, true],
            [true, true, false, false],
            [true, false, true, false],
            [true, false, false, true],
        ];
        assert_eq!(overlaps, expectation);
    }
}
