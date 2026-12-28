use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use keybind_core_identity::ObjectIdentity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CommandMirror {
    command: ObjectIdentity,
    ability: ObjectIdentity,
}

impl Layer for CommandMirror {
    type Layer = DomainLayer;
}

impl ValueObject for CommandMirror {}

impl CommandMirror {
    pub const MIRRORS: [Self; 4] = [
        Self {
            command: ObjectIdentity::new("CmdBuildHuman"),
            ability: ObjectIdentity::new("AHbu"),
        },
        Self {
            command: ObjectIdentity::new("CmdBuildOrc"),
            ability: ObjectIdentity::new("AObu"),
        },
        Self {
            command: ObjectIdentity::new("CmdBuildUndead"),
            ability: ObjectIdentity::new("AUbu"),
        },
        Self {
            command: ObjectIdentity::new("CmdBuildNightElf"),
            ability: ObjectIdentity::new("AEbu"),
        },
    ];

    pub fn command(&self) -> ObjectIdentity {
        self.command
    }

    pub fn ability(&self) -> ObjectIdentity {
        self.ability
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_construction_command_has_the_ability_the_game_reads() {
        let mirrors = CommandMirror::MIRRORS;

        let commands = mirrors.map(|mirror| mirror.command().text());
        let abilities = mirrors.map(|mirror| mirror.ability().text());

        let expectation = [
            "CmdBuildHuman",
            "CmdBuildOrc",
            "CmdBuildUndead",
            "CmdBuildNightElf",
        ];
        assert_eq!(commands, expectation);
        assert_eq!(abilities, ["AHbu", "AObu", "AUbu", "AEbu"]);
    }
}
