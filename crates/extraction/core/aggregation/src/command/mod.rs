mod label;

use crate::icon_path::IconPath;
use crate::object::ObjectDraft;
use crate::source::ObjectSource;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::objects::object::definition::DefinitionRecord;
use extraction_core_record::objects::object::definition::command::CommandRecord;
use extraction_core_rule::command_button::CommandButton;
use extraction_core_rule::game_data::GameData;
use label::ButtonLabel;

const ICON_PREFIX: &str = "Command";
const STRUCTURE_ICON: &str = "basicstruct";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CommandObjects {
    records: ObjectRecords,
}

impl Layer for CommandObjects {
    type Layer = DomainLayer;
}

impl ValueObject for CommandObjects {}

impl CommandObjects {
    pub(crate) fn records(self) -> ObjectRecords {
        self.records
    }

    fn maybe_construction_ability(identity_text: &str) -> Option<&'static str> {
        match identity_text.to_ascii_lowercase().as_str() {
            "cmdbuildhuman" => Some("AHbu"),
            "cmdbuildorc" => Some("AObu"),
            "cmdbuildundead" => Some("AUbu"),
            "cmdbuildnightelf" => Some("AEbu"),
            _ => None,
        }
    }

    fn resolve_icon(icon: &str) -> String {
        let lowercase_text = icon.trim_start_matches(ICON_PREFIX).to_ascii_lowercase();
        let icon_name = match lowercase_text.as_str() {
            "rally" => "rallypoint",
            "newskill" => "skillz",
            "purchase" => "hire",
            icon_name if icon_name.starts_with(STRUCTURE_ICON) => STRUCTURE_ICON,
            icon_name => icon_name,
        };
        format!("commandbuttons/btn{icon_name}.blp")
    }

    fn maybe_icon(source: &ObjectSource<'_>, button: &CommandButton) -> Option<String> {
        let ability_icons = source.game_data.ability_icons.icons();
        Self::maybe_construction_ability(source.identity_text)
            .and_then(|ability_text| ability_icons.maybe_path(ability_text))
            .map(|path_text| String::from(IconPath::from(path_text)))
            .or_else(|| button.icon.as_deref().map(Self::resolve_icon))
    }

    fn compose_command<'source>(
        source: ObjectSource<'source>,
        button: &CommandButton,
    ) -> ObjectDraft<'source> {
        let label = ButtonLabel::from(source.identity_text);
        let ubertip = button.ubertip.as_deref();
        let command = CommandRecord {
            default_button_position: button.position,
            tip: button.tip.clone(),
            ubertip: ubertip.map(|ubertip| source.resolve_text(ubertip)),
        };
        ObjectDraft {
            source,
            names: Vec::from([String::from(label)]),
            icons: Self::maybe_icon(&source, button).into_iter().collect(),
            race: None,
            definition: DefinitionRecord::from(command),
        }
    }
}

impl From<&GameData> for CommandObjects {
    fn from(game_data: &GameData) -> Self {
        let records = (&game_data.command_buttons)
            .into_iter()
            .map(|(identity_text, button)| {
                let source = ObjectSource {
                    game_data,
                    identity_text,
                };
                Self::compose_command(source, button)
            })
            .collect();
        Self { records }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use extraction_core_record::identity::RecordIdentity;

    #[test]
    fn the_name_of_a_picture_decides_the_icon_of_a_command() {
        let icons = [
            "CommandMove",
            "CommandRally",
            "CommandNewSkill",
            "CommandPurchase",
            "CommandBasicStructHuman",
        ];

        let icon_paths = icons.map(CommandObjects::resolve_icon);

        let expectation = [
            "commandbuttons/btnmove.blp",
            "commandbuttons/btnrallypoint.blp",
            "commandbuttons/btnskillz.blp",
            "commandbuttons/btnhire.blp",
            "commandbuttons/btnbasicstruct.blp",
        ];
        assert_eq!(icon_paths, expectation);
    }

    #[test]
    fn a_command_of_construction_has_the_icon_of_its_ability() {
        let icon_text = "[AHbu]\nArt=H.blp\n[AObu]\nArt=O.blp\n[AUbu]\nArt=U.blp\n";
        let button_text = "[CmdBuildHuman]\nArt=CommandBasicStruct\n\
                             [CmdBuildOrc]\nArt=CommandBasicStruct\n\
                             [CmdBuildUndead]\nArt=CommandBasicStruct\n\
                             [CmdBuildNightElf]\nArt=CommandBasicStruct\n\
                             [CmdMove]\nTip=Move\n";
        let game_data = game_data_factory(&[
            ("abilityskin.txt", icon_text),
            ("commandfunc.txt", button_text),
        ]);

        let records = CommandObjects::from(&game_data).records();

        let icons: Vec<&[String]> = (&records)
            .into_iter()
            .map(|(_, record)| record.icons.as_slice())
            .collect();
        let expectation = [
            &["h.blp"].map(String::from)[..],
            &["commandbuttons/btnbasicstruct.blp"].map(String::from),
            &["o.blp"].map(String::from),
            &["u.blp"].map(String::from),
            &[],
        ];
        assert_eq!(icons, expectation);
    }

    #[test]
    fn a_command_has_the_position_and_the_tooltip_of_its_button() {
        let button_text = "[CmdMove]\nButtonpos=0,0\nTip=Move\nUbertip=\"Moves <hfoo,spd>.\"\n";
        let game_data = game_data_factory(&[
            ("commandfunc.txt", button_text),
            ("unitdata.slk", "unitID|spd\nhfoo|270"),
        ]);

        let records = CommandObjects::from(&game_data).records();

        let identity = RecordIdentity::from("CmdMove");
        let record = records.maybe_object(&identity).unwrap();
        let buttons = &game_data.command_buttons;
        let command = CommandRecord {
            default_button_position: buttons.maybe_entry("CmdMove").unwrap().position,
            tip: Some(String::from("Move")),
            ubertip: Some(String::from("Moves 270.")),
        };
        assert_eq!(record.definition, DefinitionRecord::from(command));
        assert_eq!(record.names, ["Move"]);
    }
}
