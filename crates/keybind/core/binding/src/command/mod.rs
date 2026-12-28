mod entry;

use crate::section::Section;
use crate::section::field::key::FieldKey;
use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use entry::CommandEntry;
use keybind_core_grid::Coordinate;
use keybind_core_hotkey::Hotkey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CommandBinding {
    hotkey: Option<Hotkey>,
    position: Option<Coordinate>,
    off_position: Option<Coordinate>,
    tip: Option<String>,
    off_tip: Option<String>,
}

impl Layer for CommandBinding {
    type Layer = DomainLayer;
}

impl ValueObject for CommandBinding {}

impl CommandBinding {
    pub fn maybe_hotkey(&self) -> Option<Hotkey> {
        self.hotkey
    }

    pub fn maybe_position(&self) -> Option<Coordinate> {
        self.position
    }

    pub fn maybe_off_position(&self) -> Option<Coordinate> {
        self.off_position
    }

    pub fn maybe_tip(&self) -> Option<&str> {
        self.tip.as_deref()
    }

    pub fn maybe_off_tip(&self) -> Option<&str> {
        self.off_tip.as_deref()
    }

    pub fn set_hotkey(self, hotkey: Option<Hotkey>) -> Self {
        Self { hotkey, ..self }
    }

    pub fn set_position(self, position: Option<Coordinate>) -> Self {
        Self { position, ..self }
    }

    pub fn set_off_position(self, off_position: Option<Coordinate>) -> Self {
        Self {
            off_position,
            ..self
        }
    }

    pub fn set_tip(self, tip: Option<String>) -> Self {
        Self { tip, ..self }
    }

    pub fn set_off_tip(self, off_tip: Option<String>) -> Self {
        Self { off_tip, ..self }
    }

    pub fn overlay_base(self, base: Self) -> Self {
        Self {
            hotkey: self.hotkey.or(base.hotkey),
            position: self.position.or(base.position),
            off_position: self.off_position.or(base.off_position),
            tip: self.tip.or(base.tip),
            off_tip: self.off_tip.or(base.off_tip),
        }
    }
}

impl From<&Section<'_>> for CommandBinding {
    fn from(section: &Section<'_>) -> Self {
        Self {
            hotkey: section.maybe_value(FieldKey::Hotkey),
            position: section.maybe_value(FieldKey::ButtonPosition),
            off_position: section.maybe_value(FieldKey::OffButtonPosition),
            tip: section.maybe_value(FieldKey::Tip),
            off_tip: section.maybe_value(FieldKey::OffTip),
        }
    }
}

impl fmt::Display for CommandBinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines = [
            FieldKey::Hotkey.compose_line(self.maybe_hotkey()),
            FieldKey::ButtonPosition.compose_line(self.maybe_position()),
            FieldKey::OffButtonPosition.compose_line(self.maybe_off_position()),
            FieldKey::Tip.compose_line(self.maybe_tip()),
            FieldKey::OffTip.compose_line(self.maybe_off_tip()),
        ];
        formatter.write_str(&lines.concat())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use keybind_core_grid::{Column, Row};

    mod fixture {
        use super::{Column, CommandBinding, Coordinate, Row};
        use alloc::string::String;

        pub fn command_factory() -> CommandBinding {
            let position = Coordinate::from((Column::LeftCenter, Row::Bottom));
            let off_position = Coordinate::from((Column::RightCenter, Row::Bottom));
            CommandBinding::default()
                .set_hotkey(Some("M".parse().unwrap()))
                .set_position(Some(position))
                .set_off_position(Some(off_position))
                .set_tip(Some(String::from("Move Unit")))
                .set_off_tip(Some(String::from("Cancel Move")))
        }
    }

    #[test]
    fn the_default_command_has_no_value() {
        let command_binding = CommandBinding::default();

        assert_eq!(command_binding.maybe_hotkey(), None);
        assert_eq!(command_binding.maybe_position(), None);
        assert_eq!(command_binding.maybe_off_position(), None);
        assert_eq!(command_binding.maybe_tip(), None);
        assert_eq!(command_binding.maybe_off_tip(), None);
    }

    #[test]
    fn a_command_reads_as_the_lines_of_its_fields() {
        let command_binding = fixture::command_factory();

        let text = command_binding.to_string();

        let expectation = "Hotkey=M\nButtonpos=1,2\nUnbuttonpos=2,2\nTip=Move Unit\nUnTip=Cancel Move\n";
        assert_eq!(text, expectation);
    }

    #[test]
    fn an_overlay_replaces_every_value_it_has_and_leaves_the_others() {
        let command_binding = fixture::command_factory();
        let hotkey = "T".parse().unwrap();
        let overlay = CommandBinding::default().set_hotkey(Some(hotkey));

        let command_bindings = [
            overlay.overlay_base(command_binding.clone()),
            command_binding
                .clone()
                .overlay_base(CommandBinding::default()),
        ];

        let expectation = command_binding.clone().set_hotkey(Some(hotkey));
        assert_eq!(command_bindings, [expectation, command_binding]);
    }
}
