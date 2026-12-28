use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::Hotkey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ButtonBinding {
    hotkey: Option<Hotkey>,
    position: Option<Coordinate>,
    tip: Option<String>,
    ubertip: Option<String>,
}

impl Layer for ButtonBinding {
    type Layer = DomainLayer;
}

impl ValueObject for ButtonBinding {}

impl ButtonBinding {
    pub fn maybe_hotkey(&self) -> Option<Hotkey> {
        self.hotkey
    }

    pub fn maybe_position(&self) -> Option<Coordinate> {
        self.position
    }

    pub fn maybe_tip(&self) -> Option<&str> {
        self.tip.as_deref()
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.ubertip.as_deref()
    }

    pub fn set_hotkey(self, hotkey: Option<Hotkey>) -> Self {
        Self { hotkey, ..self }
    }

    pub fn set_position(self, position: Option<Coordinate>) -> Self {
        Self { position, ..self }
    }

    pub fn set_tip(self, tip: Option<String>) -> Self {
        Self { tip, ..self }
    }

    pub fn set_ubertip(self, ubertip: Option<String>) -> Self {
        Self { ubertip, ..self }
    }

    pub fn overlay_base(self, base: Self) -> Self {
        Self {
            hotkey: self.hotkey.or(base.hotkey),
            position: self.position.or(base.position),
            tip: self.tip.or(base.tip),
            ubertip: base.ubertip,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::{ButtonBinding, Coordinate};
        use alloc::string::String;

        pub fn button_factory() -> ButtonBinding {
            ButtonBinding::default()
                .set_hotkey(Some("Q".parse().unwrap()))
                .set_position(Some(Coordinate::default()))
                .set_tip(Some(String::from("Holy Light")))
                .set_ubertip(Some(String::from("Heals a friendly unit.")))
        }
    }

    #[test]
    fn the_default_button_has_no_value() {
        let button = ButtonBinding::default();

        assert_eq!(button.maybe_hotkey(), None);
        assert_eq!(button.maybe_position(), None);
        assert_eq!(button.maybe_tip(), None);
        assert_eq!(button.maybe_ubertip(), None);
    }

    #[test]
    fn a_button_contains_every_value_it_is_set_to() {
        let button = fixture::button_factory();

        let hotkey = button.maybe_hotkey();

        assert_eq!(hotkey, Some("Q".parse().unwrap()));
        assert_eq!(button.maybe_position(), Some(Coordinate::default()));
        assert_eq!(button.maybe_tip(), Some("Holy Light"));
        assert_eq!(button.maybe_ubertip(), Some("Heals a friendly unit."));
    }

    #[test]
    fn an_overlay_without_a_value_leaves_the_base() {
        let base = fixture::button_factory();

        let button = ButtonBinding::default().overlay_base(base.clone());

        assert_eq!(button, base);
    }

    #[test]
    fn an_overlay_replaces_every_value_it_has_but_the_ubertip() {
        let overlay = fixture::button_factory();

        let button = overlay.clone().overlay_base(ButtonBinding::default());

        assert_eq!(button, overlay.set_ubertip(None));
    }
}
