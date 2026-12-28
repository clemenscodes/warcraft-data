mod button;
mod entry;
pub mod modifier;

use crate::section::Section;
use crate::section::field::key::FieldKey;
use alloc::string::String;
pub use button::ButtonBinding;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use entry::AbilityEntry;
use keybind_core_hotkey::ButtonRole;
use modifier::AbilityModifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityBinding {
    on_button: ButtonBinding,
    off_button: ButtonBinding,
    research_button: ButtonBinding,
    icon: Option<String>,
    off_icon: Option<String>,
    modifier: Option<AbilityModifier>,
}

impl Layer for AbilityBinding {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityBinding {}

impl AbilityBinding {
    pub fn select_button(&self, button_role: ButtonRole) -> &ButtonBinding {
        match button_role {
            ButtonRole::OnButton => &self.on_button,
            ButtonRole::OffButton => &self.off_button,
            ButtonRole::ResearchButton => &self.research_button,
        }
    }

    pub fn maybe_icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    pub fn maybe_off_icon(&self) -> Option<&str> {
        self.off_icon.as_deref()
    }

    pub fn maybe_modifier(&self) -> Option<AbilityModifier> {
        self.modifier
    }

    pub fn set_button(self, button_role: ButtonRole, button: ButtonBinding) -> Self {
        match button_role {
            ButtonRole::OnButton => Self {
                on_button: button,
                ..self
            },
            ButtonRole::OffButton => Self {
                off_button: button,
                ..self
            },
            ButtonRole::ResearchButton => Self {
                research_button: button,
                ..self
            },
        }
    }

    pub fn change_button(
        self,
        button_role: ButtonRole,
        change: impl FnOnce(ButtonBinding) -> ButtonBinding,
    ) -> Self {
        match button_role {
            ButtonRole::OnButton => Self {
                on_button: change(self.on_button),
                ..self
            },
            ButtonRole::OffButton => Self {
                off_button: change(self.off_button),
                ..self
            },
            ButtonRole::ResearchButton => Self {
                research_button: change(self.research_button),
                ..self
            },
        }
    }

    pub fn set_icon(self, icon: Option<String>) -> Self {
        Self { icon, ..self }
    }

    pub fn set_off_icon(self, off_icon: Option<String>) -> Self {
        Self { off_icon, ..self }
    }

    pub fn set_modifier(self, modifier: Option<AbilityModifier>) -> Self {
        Self { modifier, ..self }
    }

    pub fn overlay_base(self, base: Self) -> Self {
        let Self {
            on_button,
            off_button,
            research_button,
            icon,
            ..
        } = self;
        Self {
            on_button: on_button.overlay_base(base.on_button),
            off_button: off_button.overlay_base(base.off_button),
            research_button: research_button.overlay_base(base.research_button),
            icon: icon.or(base.icon),
            off_icon: base.off_icon,
            modifier: base.modifier,
        }
    }
}

impl From<&Section<'_>> for AbilityBinding {
    fn from(section: &Section<'_>) -> Self {
        let on_button = ButtonBinding::default()
            .set_hotkey(section.maybe_value(FieldKey::Hotkey))
            .set_position(section.maybe_value(FieldKey::ButtonPosition))
            .set_tip(section.maybe_value(FieldKey::Tip))
            .set_ubertip(section.maybe_value(FieldKey::Ubertip));
        let off_button = ButtonBinding::default()
            .set_hotkey(section.maybe_value(FieldKey::OffHotkey))
            .set_position(section.maybe_value(FieldKey::OffButtonPosition))
            .set_tip(section.maybe_value(FieldKey::OffTip))
            .set_ubertip(section.maybe_value(FieldKey::OffUbertip));
        let research_button = ButtonBinding::default()
            .set_hotkey(section.maybe_value(FieldKey::ResearchHotkey))
            .set_position(section.maybe_value(FieldKey::ResearchButtonPosition))
            .set_tip(section.maybe_value(FieldKey::ResearchTip))
            .set_ubertip(section.maybe_value(FieldKey::ResearchUbertip));
        let [icon, off_icon] = [FieldKey::Icon, FieldKey::OffIcon].map(|field_key| {
            let maybe_text = section.texts(field_key).find(|text| !text.is_empty());
            maybe_text.map(String::from)
        });
        let modifier = section.maybe_value(FieldKey::Modifier);
        Self {
            on_button,
            off_button,
            research_button,
            icon,
            off_icon,
            modifier,
        }
    }
}

impl fmt::Display for AbilityBinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            on_button,
            off_button,
            research_button,
            icon,
            modifier,
            ..
        } = self;
        let lines = [
            FieldKey::Hotkey.compose_line(on_button.maybe_hotkey()),
            FieldKey::OffHotkey.compose_line(off_button.maybe_hotkey()),
            FieldKey::ButtonPosition.compose_line(on_button.maybe_position()),
            FieldKey::OffButtonPosition.compose_line(off_button.maybe_position()),
            FieldKey::ResearchHotkey.compose_line(research_button.maybe_hotkey()),
            FieldKey::ResearchButtonPosition.compose_line(research_button.maybe_position()),
            FieldKey::Tip.compose_line(on_button.maybe_tip()),
            FieldKey::ResearchTip.compose_line(research_button.maybe_tip()),
            FieldKey::OffTip.compose_line(off_button.maybe_tip()),
            FieldKey::Ubertip.compose_line(on_button.maybe_ubertip()),
            FieldKey::ResearchUbertip.compose_line(research_button.maybe_ubertip()),
            FieldKey::OffUbertip.compose_line(off_button.maybe_ubertip()),
            FieldKey::Icon.compose_line(icon.as_deref()),
            FieldKey::Modifier.compose_line(*modifier),
        ];
        formatter.write_str(&lines.concat())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::section::SectionKind;
    use alloc::string::ToString;
    use keybind_core_hotkey::Hotkey;

    mod fixture {

        use crate::section::field::SectionField;
        use crate::section::{Section, SectionKind};

        pub const TEXT: &str = r"Hotkey=Q
Unhotkey=W
Buttonpos=0,2
Unbuttonpos=1,2
Researchhotkey=E
Researchbuttonpos=3,0
Tip=Cast Holy Light
Researchtip=Research something
UnTip=Cancel
Ubertip=Heals a friendly unit for 200 hit points.
Researchubertip=Researches something powerful.
Unubertip=Off form description.
Icon=ReplaceableTextures\CommandButtons\BTNHolyLight.blp
Modifier=Shift
";

        pub fn section_factory(text: &str) -> Section<'_> {
            let section_fields = text
                .lines()
                .map(|line| SectionField::try_from(line).unwrap());
            section_fields.fold(Section::from(SectionKind::Ability), Section::add_field)
        }
    }

    #[test]
    fn a_section_makes_the_binding_that_reads_as_its_lines() {
        let section = fixture::section_factory(fixture::TEXT);

        let ability_binding = AbilityBinding::from(&section);

        assert_eq!(ability_binding.to_string(), fixture::TEXT);
    }

    #[test]
    fn a_section_contains_the_values_of_every_button() {
        let section = fixture::section_factory(fixture::TEXT);

        let ability_binding = AbilityBinding::from(&section);

        let button_roles = [
            ButtonRole::OnButton,
            ButtonRole::OffButton,
            ButtonRole::ResearchButton,
        ];
        let buttons = button_roles.map(|button_role| ability_binding.select_button(button_role));
        let hotkeys = ["Q", "W", "E"].map(|text| text.parse::<Hotkey>().unwrap());
        assert_eq!(
            buttons.map(|button| button.maybe_hotkey()),
            hotkeys.map(Some)
        );
        assert_eq!(
            buttons.map(|button| button.maybe_tip()),
            ["Cast Holy Light", "Cancel", "Research something"].map(Some)
        );
        assert_eq!(
            ability_binding.maybe_icon(),
            Some(r"ReplaceableTextures\CommandButtons\BTNHolyLight.blp")
        );
        assert_eq!(
            ability_binding.maybe_modifier(),
            Some(AbilityModifier::Shift)
        );
    }

    #[test]
    fn a_section_without_a_field_makes_the_default_binding() {
        let section = Section::from(SectionKind::Ability);

        let ability_binding = AbilityBinding::from(&section);

        assert_eq!(ability_binding, AbilityBinding::default());
        assert_eq!(ability_binding.to_string(), "");
    }

    #[test]
    fn the_first_icon_with_a_path_is_the_icon_of_a_section() {
        let section = fixture::section_factory(
            "Icon=\nArt=button.blp\nIcon=icon.blp\nUnArt=off.blp",
        );

        let ability_binding = AbilityBinding::from(&section);

        assert_eq!(ability_binding.maybe_icon(), Some("button.blp"));
        assert_eq!(ability_binding.maybe_off_icon(), Some("off.blp"));
        assert_eq!(ability_binding.to_string(), "Icon=button.blp\n");
    }

    #[test]
    fn a_change_replaces_a_button_and_leaves_the_others() {
        let button_roles = [
            ButtonRole::OnButton,
            ButtonRole::OffButton,
            ButtonRole::ResearchButton,
        ];
        let tip = Some(String::from("Cancel"));
        let button = ButtonBinding::default().set_tip(tip.clone());

        let ability_bindings = button_roles.map(|button_role| {
            AbilityBinding::default().change_button(button_role, |button| {
                let tip = tip.clone();
                button.set_tip(tip)
            })
        });

        let expectation = button_roles.map(|button_role| {
            let button = button.clone();
            AbilityBinding::default().set_button(button_role, button)
        });
        assert_eq!(ability_bindings, expectation);
        assert_eq!(
            ability_bindings.map(|ability_binding| ability_binding.to_string()),
            ["Tip=Cancel\n", "UnTip=Cancel\n", "Researchtip=Cancel\n"]
        );
    }

    #[test]
    fn the_icons_and_the_modifier_are_set_on_their_own() {
        let [icon, off_icon] = ["icon.blp", "off.blp"].map(String::from);

        let ability_binding = AbilityBinding::default()
            .set_icon(Some(icon))
            .set_off_icon(Some(off_icon))
            .set_modifier(Some(AbilityModifier::Alt));

        assert_eq!(ability_binding.maybe_icon(), Some("icon.blp"));
        assert_eq!(ability_binding.maybe_off_icon(), Some("off.blp"));
        assert_eq!(ability_binding.maybe_modifier(), Some(AbilityModifier::Alt));
    }

    #[test]
    fn an_overlay_replaces_every_value_it_has_but_the_ubertips_the_modifier_and_the_off_icon() {
        let base = AbilityBinding::from(&fixture::section_factory(fixture::TEXT));
        let overlay = AbilityBinding::from(&fixture::section_factory(
            "Hotkey=T\nUbertip=Heals.\nIcon=icon.blp\nUnArt=off.blp\nModifier=Alt",
        ));

        let ability_binding = overlay.overlay_base(base);

        let expectation = fixture::TEXT.replace("Hotkey=Q", "Hotkey=T").replace(
            r"ReplaceableTextures\CommandButtons\BTNHolyLight.blp",
            "icon.blp",
        );
        assert_eq!(ability_binding.to_string(), expectation);
        assert_eq!(ability_binding.maybe_off_icon(), None);
    }
}
