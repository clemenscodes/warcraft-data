use crate::template::default_text::group::SectionGroup;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use keybind_core_ability::AbilityDefinition;
use keybind_core_catalog::Catalog;
use keybind_core_grid::Coordinate;
use keybind_core_layout::GridLayout;
use keybind_core_object::Object;
use keybind_core_system_hotkey::SectionHotkeys;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(super) struct ObjectSection<'catalog> {
    catalog: &'catalog Catalog,
    object: &'catalog Object,
    section_group: SectionGroup,
    default_hotkeys: Option<&'catalog SectionHotkeys>,
}

impl Layer for ObjectSection<'_> {
    type Layer = ApplicationLayer;
}

impl<'catalog> From<(&'catalog Catalog, &'catalog Object)> for ObjectSection<'catalog> {
    fn from((catalog, object): (&'catalog Catalog, &'catalog Object)) -> Self {
        Self {
            catalog,
            object,
            section_group: SectionGroup::from(object.definition()),
            default_hotkeys: catalog.maybe_default_hotkeys(object.identity().text()),
        }
    }
}

impl<'catalog> ObjectSection<'catalog> {
    pub(super) fn maybe_text(&self) -> Option<String> {
        let button_lines = [
            self.compose_command_card_lines(),
            self.compose_research_menu_lines(),
            self.compose_off_state_lines(),
        ];
        let has_button = match self.section_group {
            SectionGroup::Abilities => button_lines.iter().any(|lines| !lines.is_empty()),
            SectionGroup::Commands | SectionGroup::Units | SectionGroup::Products => {
                !button_lines[0].is_empty()
            }
        };
        let section = self.object.identity().text();
        let text_lines = self.compose_text_lines();
        has_button.then(|| format!("[{section}]\n{}{text_lines}\n", button_lines.concat()))
    }

    fn compose_command_card_lines(&self) -> String {
        let position = self.object.maybe_default_button_position();
        let default_hotkey = self.default_hotkeys.and_then(SectionHotkeys::maybe_hotkey);
        let hotkey = match self.section_group {
            SectionGroup::Commands => Self::maybe_hotkey(default_hotkey, None),
            SectionGroup::Units => {
                Self::maybe_hotkey(default_hotkey, self.maybe_localized_hotkey())
            }
            SectionGroup::Products => Self::maybe_grid_hotkey(default_hotkey, position),
            SectionGroup::Abilities => {
                let has_passive_icon = self.catalog.has_passive_icon(*self.object.identity());
                let hotkey = Self::maybe_grid_hotkey(default_hotkey, position);
                hotkey.filter(|_| !has_passive_icon)
            }
        };
        Self::compose_button_lines(["Hotkey", "Buttonpos"], hotkey, position)
    }

    fn compose_research_menu_lines(&self) -> String {
        let position = match self.section_group {
            SectionGroup::Abilities | SectionGroup::Products => {
                self.object.maybe_default_research_button_position()
            }
            SectionGroup::Commands | SectionGroup::Units => None,
        };
        let default_hotkey = self
            .default_hotkeys
            .and_then(SectionHotkeys::maybe_research_hotkey);
        let hotkey = Self::maybe_grid_hotkey(default_hotkey, position);
        Self::compose_button_lines(["ResearchHotkey", "ResearchButtonpos"], hotkey, position)
    }

    fn compose_off_state_lines(&self) -> String {
        let position = self
            .maybe_ability()
            .and_then(|ability| ability.off_state().maybe_button_position());
        let default_hotkey = self
            .default_hotkeys
            .and_then(SectionHotkeys::maybe_off_hotkey);
        let hotkey = Self::maybe_grid_hotkey(default_hotkey, position);
        Self::compose_button_lines(["Unhotkey", "Unbuttonpos"], hotkey, position)
    }

    fn compose_text_lines(&self) -> String {
        let object_text = self.object.text();
        let ability = self.maybe_ability();
        let off_tip = ability.and_then(|_| object_text.maybe_off_tip());
        let off_ubertip = ability.and_then(|_| object_text.maybe_off_ubertip());
        let research_ubertip = ability.and_then(AbilityDefinition::maybe_research_ubertip);
        [
            Self::compose_level_line("Tip", object_text.tip_levels()),
            Self::compose_text_line("Untip", off_tip),
            Self::compose_level_line("Ubertip", object_text.ubertip_levels()),
            Self::compose_text_line("Unubertip", off_ubertip),
            Self::compose_text_line("Researchubertip", research_ubertip),
        ]
        .concat()
    }

    fn maybe_ability(&self) -> Option<&'catalog AbilityDefinition> {
        self.object.definition().maybe_ability()
    }

    fn maybe_localized_hotkey(&self) -> Option<String> {
        let section = self.object.identity().text();
        let localized_hotkeys = self.catalog.maybe_localized_hotkeys(section);
        let hotkey = localized_hotkeys.and_then(SectionHotkeys::maybe_hotkey);
        hotkey.map(String::from)
    }

    fn maybe_grid_hotkey(
        default_hotkey: Option<&str>,
        position: Option<Coordinate>,
    ) -> Option<String> {
        let grid_layout = GridLayout::default();
        let letter = position.map(|coordinate| grid_layout.letter(coordinate).to_string());
        Self::maybe_hotkey(default_hotkey, letter)
    }

    fn maybe_hotkey(default_hotkey: Option<&str>, alternative: Option<String>) -> Option<String> {
        let hotkey = default_hotkey.map(String::from).or(alternative);
        hotkey.filter(|hotkey| !hotkey.is_empty())
    }

    fn compose_button_lines(
        [hotkey_key, position_key]: [&str; 2],
        hotkey: Option<String>,
        position: Option<Coordinate>,
    ) -> String {
        let hotkey_line = hotkey.map(|hotkey| format!("{hotkey_key}={hotkey}\n"));
        let hotkey_line = hotkey_line.unwrap_or_default();
        let lines = position.map(|position| format!("{hotkey_line}{position_key}={position}\n"));
        lines.unwrap_or_default()
    }

    fn compose_level_line(line_key: &str, levels: &[String]) -> String {
        let text = levels.join(",");
        let maybe_text = (!levels.is_empty()).then_some(text.as_str());
        Self::compose_text_line(line_key, maybe_text)
    }

    fn compose_text_line(line_key: &str, text: Option<&str>) -> String {
        let line = text.map(|text| format!("{line_key}={}\n", text.trim_end()));
        line.unwrap_or_default()
    }
}
