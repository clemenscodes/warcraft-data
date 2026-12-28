mod blueprint;

use crate::class::SystemHotkeyClass;
use crate::context::HotkeyContext;
use crate::modifier::HotkeyModifier;
pub use blueprint::SystemHotkeyBlueprint;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemHotkey {
    blueprint: SystemHotkeyBlueprint,
}

impl Layer for SystemHotkey {
    type Layer = DomainLayer;
}

impl ValueObject for SystemHotkey {}

impl From<SystemHotkeyBlueprint> for SystemHotkey {
    fn from(blueprint: SystemHotkeyBlueprint) -> Self {
        Self { blueprint }
    }
}

impl SystemHotkey {
    pub fn section(&self) -> ObjectIdentity {
        self.blueprint.section
    }

    pub fn comment(&self) -> &str {
        &self.blueprint.comment
    }

    pub fn default_key_code(&self) -> u32 {
        self.blueprint.default_key_code
    }

    pub fn default_modifier(&self) -> HotkeyModifier {
        self.blueprint.default_modifier
    }

    pub fn class(&self) -> SystemHotkeyClass {
        self.blueprint.class
    }

    pub fn resolve_context(&self) -> HotkeyContext {
        match self.blueprint.section.text() {
            "itm1" | "itm2" | "itm3" | "itm4" | "itm5" | "itm6" | "her1" | "her2" | "her3"
            | "Ctr1" | "Ctr2" | "Ctr3" | "Ctr4" | "Ctr5" | "Ctr6" | "Ctr7" | "Ctr8" | "Ctr9"
            | "Ctr0" | "sbgp" | "sidw" | "mpng" | "TFmv" | "Ally" | "QSav" | "MSav" | "MLod" => {
                HotkeyContext::Player
            }
            "THer" | "TSta" | "TPUQ" | "TSel" | "TMap" | "TToD" | "TAll" | "SPQM" | "SULM" => {
                HotkeyContext::Observer
            }
            "TRpl" | "TPPl" | "InGS" | "DeGS" | "TFoW" | "TAuC" => HotkeyContext::Replay,
            _ => HotkeyContext::EveryRole,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use crate::class::SystemHotkeyClass;
        use crate::modifier::HotkeyModifier;
        use crate::system::{SystemHotkey, SystemHotkeyBlueprint};
        use alloc::string::String;
        use keybind_core_identity::ObjectIdentity;

        pub(crate) fn system_hotkey_factory(
            section: &'static str,
            class: SystemHotkeyClass,
        ) -> SystemHotkey {
            SystemHotkey::from(SystemHotkeyBlueprint {
                section: ObjectIdentity::new(section),
                comment: String::from("Quick Save"),
                default_key_code: 0x53,
                default_modifier: HotkeyModifier::Control,
                class,
            })
        }
    }

    #[test]
    fn a_system_hotkey_contains_every_value_of_its_blueprint() {
        let system_hotkey = fixture::system_hotkey_factory("QuickSave", SystemHotkeyClass::Game);

        let section = system_hotkey.section();

        assert_eq!(section, ObjectIdentity::new("QuickSave"));
        assert_eq!(system_hotkey.comment(), "Quick Save");
        assert_eq!(system_hotkey.default_key_code(), 0x53);
        assert_eq!(system_hotkey.default_modifier(), HotkeyModifier::Control);
        assert_eq!(system_hotkey.class(), SystemHotkeyClass::Game);
    }

    #[test]
    fn the_section_decides_the_context_of_a_system_hotkey() {
        let sections = ["itm1", "Ctr0", "MLod", "THer", "TRpl", "QuickSave"];
        let system_hotkeys = sections
            .map(|section| fixture::system_hotkey_factory(section, SystemHotkeyClass::Game));

        let contexts = system_hotkeys.map(|system_hotkey| system_hotkey.resolve_context());

        let expectation = [
            HotkeyContext::Player,
            HotkeyContext::Player,
            HotkeyContext::Player,
            HotkeyContext::Observer,
            HotkeyContext::Replay,
            HotkeyContext::EveryRole,
        ];
        assert_eq!(contexts, expectation);
    }
}
