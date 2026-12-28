pub mod destination;

mod group;
mod object_section;
mod system_section;

use crate::template::default_text::group::SectionGroup;
use crate::template::default_text::object_section::ObjectSection;
use crate::template::default_text::system_section::SystemSection;

use crate::catalog::Catalog;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_object::Object;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DefaultText {
    text: String,
}

impl Layer for DefaultText {
    type Layer = ApplicationLayer;
}

impl ReadModel for DefaultText {}

impl From<&Catalog> for DefaultText {
    fn from(catalog: &Catalog) -> Self {
        let catalog = catalog.content();
        let mut objects: Vec<&Object> = catalog.objects().iter().collect();
        objects.sort_by_key(|object| {
            let section_group = SectionGroup::from(object.definition());
            (section_group, object.identity().text())
        });
        let object_texts = objects.into_iter().filter_map(|object| {
            let object_section = ObjectSection::from((catalog, object));
            object_section.maybe_text()
        });
        let system_hotkeys = catalog.system_hotkeys().iter();
        let system_texts = system_hotkeys
            .map(|system_hotkey| SystemSection::from(system_hotkey).to_string());
        let text = object_texts.chain(system_texts).collect();
        Self { text }
    }
}

impl DefaultText {
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use keybind_core_identity::ObjectIdentity;
    use keybind_core_system_hotkey::{
        HotkeyModifier, SystemHotkey, SystemHotkeyBlueprint, SystemHotkeyClass,
    };

    mod fixture {
        use super::*;

        pub(super) fn section_factory(identity: &str) -> Option<String> {
            let default_text = DefaultText::from(&catalog_factory());
            let mut sections = default_text.text().split_inclusive("\n\n");
            let header = format!("[{identity}]\n");
            let section = sections.find(|section| section.starts_with(&header));
            section.map(String::from)
        }
    }

    #[test]
    fn the_sections_are_in_the_order_of_their_groups() {
        let catalog = catalog_factory();

        let default_text = DefaultText::from(&catalog);

        let text = default_text.text();
        let headers = [
            "[CmdStop]",
            "[AHhb]",
            "[hfoo]",
            "[Rhde]",
            "[phea]",
            "[itm1]",
        ];
        let positions = headers.map(|header| text.find(header).unwrap());
        let mut expectation = positions;
        expectation.sort_unstable();
        assert_eq!(positions, expectation);
        assert!(text.starts_with("[CmdAttack]\nHotkey=A\nButtonpos=3,0\nTip=Attack\n"));
        assert!(text.ends_with("\n\n"));
    }

    #[test]
    fn the_sections_of_a_group_are_in_the_order_of_their_bytes() {
        let catalog = catalog_factory();

        let default_text = DefaultText::from(&catalog);

        let text = default_text.text();
        let headers = [
            "[ACct]", "[AUbu]", "[Aall]", "[Edem]", "[hfoo]", "[Rupm]", "[cnob]",
        ];
        let positions = headers.map(|header| text.find(header).unwrap());
        let mut expectation = positions;
        expectation.sort_unstable();
        assert_eq!(positions, expectation);
    }

    #[test]
    fn a_text_has_the_same_sections_for_the_same_catalog() {
        let catalog = catalog_factory();

        let texts = [&catalog, &catalog].map(DefaultText::from);

        assert_eq!(texts[0], texts[1]);
    }

    #[test]
    fn an_ability_has_the_buttons_and_the_texts_of_both_states() {
        let identity = "Abur";

        let section = fixture::section_factory(identity).unwrap();

        let expectation = "[Abur]\nHotkey=B\nButtonpos=3,2\nUnhotkey=B\nUnbuttonpos=3,2\nTip=Burrow\nUntip=Unburrow\nUbertip=The Crypt Fiend digs";
        assert!(section.starts_with(expectation));
        assert!(section.contains("\nUnubertip=The Crypt Fiend pops out"));
        assert!(section.ends_with("\n\n"));
    }

    #[test]
    fn an_ability_of_a_hero_has_the_button_and_the_text_of_the_research_menu() {
        let identity = "AHhb";

        let section = fixture::section_factory(identity).unwrap();

        let expectation = "[AHhb]\nHotkey=T\nButtonpos=0,2\nResearchHotkey=T\nResearchButtonpos=0,0\nTip=Holy Light - [Level 1],Holy Light - [Level 2],Holy Light - [Level 3]\nUbertip=";
        assert!(section.starts_with(expectation));
        assert!(section.contains("\nResearchubertip=A holy light"));
    }

    #[test]
    fn a_passive_ability_has_a_position_and_no_hotkey() {
        let identity = "Asth";

        let section = fixture::section_factory(identity).unwrap();

        let expectation = "[Asth]\nButtonpos=0,2\nTip=Storm Hammers\n";
        assert!(section.starts_with(expectation));
    }

    #[test]
    fn a_hotkey_the_game_does_not_state_is_the_letter_of_the_cell() {
        let identity = "Aall";

        let section = fixture::section_factory(identity);

        let expectation = "[Aall]\nHotkey=Q\nButtonpos=0,0\nUnhotkey=V\nUnbuttonpos=3,2\n\n";
        assert_eq!(section.as_deref(), Some(expectation));
    }

    #[test]
    fn a_unit_and_an_upgrade_have_a_button_and_their_texts() {
        let identities = ["hfoo", "Rhde", "Rupm"];

        let sections = identities.map(|identity| fixture::section_factory(identity).unwrap());

        assert!(sections[0].starts_with("[hfoo]\nHotkey=F\nButtonpos=0,0\nTip=Train Footman\n"));
        assert!(sections[1].starts_with("[Rhde]\nHotkey=D\nButtonpos=0,2\nTip=Research Defend\n"));
        assert_eq!(
            sections[2],
            "[Rupm]\nHotkey=B\nButtonpos=3,0\nTip=Research Backpack\n\n"
        );
    }

    #[test]
    fn an_object_without_a_button_has_no_section() {
        let catalog = catalog_factory();
        let default_text = DefaultText::from(&catalog);

        let core_catalog = catalog.content();
        let mut objects = core_catalog.objects().iter().filter(|object| {
            let header = format!("[{}]\n", object.identity());
            !default_text.text().contains(&header)
        });

        assert!(objects.clone().next().is_some());
        assert!(objects.all(|object| object.maybe_default_button_position().is_none()));
    }

    #[test]
    fn a_system_hotkey_states_its_code_its_class_and_its_modifier() {
        let blueprint = SystemHotkeyBlueprint {
            section: ObjectIdentity::new("Ctr1"),
            comment: String::new(),
            default_key_code: 49,
            default_modifier: HotkeyModifier::Absence,
            class: SystemHotkeyClass::ControlGroup,
        };
        let modifier_blueprint = SystemHotkeyBlueprint {
            default_modifier: HotkeyModifier::Control,
            ..blueprint.clone()
        };
        let system_hotkeys = [blueprint, modifier_blueprint].map(SystemHotkey::from);

        let texts = system_hotkeys
            .each_ref()
            .map(|system_hotkey| SystemSection::from(system_hotkey).to_string());

        let expectation = [
            "[Ctr1]\nHotkey=49\nCtrlGroupCommand=1\n\n",
            "[Ctr1]\nHotkey=49\nCtrlGroupCommand=1\nModifier=Ctrl\n\n",
        ];
        assert_eq!(texts, expectation);
    }
}
