use crate::object_index::ObjectIndex;
use alloc::vec::Vec;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};
use domain_driven_design_application::value_object::ValueObject;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_race::Race;
use warcraft_core_unit::{StructureAttack, UnitAttack, UnitDefinition, UnitKind};

const ATTACK_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdAttack");
const STOP_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdStop");
const GROUND_ATTACK_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdAttackGround");
const RALLY_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdRally");
const CONSTRUCTION_COMMAND: ObjectIdentity = ObjectIdentity::new("CmdBuild");

pub(crate) const MOBILE_COMMANDS: [ObjectIdentity; 5] = [
    ATTACK_COMMAND,
    ObjectIdentity::new("CmdMove"),
    STOP_COMMAND,
    ObjectIdentity::new("CmdHoldPos"),
    ObjectIdentity::new("CmdPatrol"),
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct CommandCard {
    commands: Vec<ObjectIdentity>,
}

impl Layer for CommandCard {
    type Layer = DomainLayer;
}

impl ValueObject for CommandCard {}

impl From<(&ObjectIndex, &Object, &UnitDefinition)> for CommandCard {
    fn from((object_index, object, unit): (&ObjectIndex, &Object, &UnitDefinition)) -> Self {
        let commands = match unit.resolve_effective_kind() {
            UnitKind::Structure => Self::compose_structure_commands(*object.identity(), unit),
            UnitKind::Worker if !unit.structures().is_empty() => {
                let construction_commands = Self::compose_construction_commands(
                    object_index,
                    object,
                );
                [construction_commands, Self::compose_mobile_commands(unit)].concat()
            }
            UnitKind::Worker | UnitKind::Soldier | UnitKind::Hero => {
                Self::compose_mobile_commands(unit)
            }
        };
        let known_commands = commands
            .into_iter()
            .filter_map(|command| object_index.maybe_command(command));
        Self {
            commands: known_commands.collect(),
        }
    }
}

impl CommandCard {
    pub(crate) fn commands(&self) -> &[ObjectIdentity] {
        &self.commands
    }

    fn compose_structure_commands(
        structure: ObjectIdentity,
        unit: &UnitDefinition,
    ) -> Vec<ObjectIdentity> {
        let attack_commands = match StructureAttack.decide_acceptance(&structure) {
            CandidateDecision::Acceptance => &[ATTACK_COMMAND, STOP_COMMAND][..],
            CandidateDecision::Rejection => &[],
        };
        let has_product = !unit.structures().is_empty() || !unit.trained_units().is_empty();
        let rally_commands = match has_product {
            true => &[RALLY_COMMAND][..],
            false => &[],
        };
        [attack_commands, rally_commands].concat()
    }

    fn compose_mobile_commands(unit: &UnitDefinition) -> Vec<ObjectIdentity> {
        let attack = unit.combat().maybe_attack();
        let targets_ground = attack.as_ref().is_some_and(UnitAttack::targets_ground);
        let ground_attack_commands = match targets_ground {
            true => &[GROUND_ATTACK_COMMAND][..],
            false => &[],
        };
        [&MOBILE_COMMANDS, ground_attack_commands].concat()
    }

    fn compose_construction_commands(
        object_index: &ObjectIndex,
        object: &Object,
    ) -> Vec<ObjectIdentity> {
        let race_command = object.maybe_race().map(|race| match race {
            Race::Human => ObjectIdentity::new("CmdBuildHuman"),
            Race::Orc => ObjectIdentity::new("CmdBuildOrc"),
            Race::NightElf => ObjectIdentity::new("CmdBuildNightElf"),
            Race::Undead => ObjectIdentity::new("CmdBuildUndead"),
            Race::Neutral => CONSTRUCTION_COMMAND,
        });
        let construction_command = race_command.map(|command| {
            let known_command = object_index.maybe_command(command);
            known_command.unwrap_or(CONSTRUCTION_COMMAND)
        });
        construction_command.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_index::tests::fixture::object_index_factory;
    use alloc::vec;
    use warcraft_core_combat::WeaponType;
    use warcraft_core_object::ObjectBlueprint;
    use warcraft_core_unit::{UnitAttackBlueprint, UnitBlueprint, UnitCombat, UnitCombatBlueprint};

    mod fixture {
        use super::*;

        pub(super) fn object_factory((text, race): (&'static str, Option<Race>)) -> Object {
            Object::from(ObjectBlueprint {
                identity: ObjectIdentity::new(text),
                race,
                ..ObjectBlueprint::default()
            })
        }

        pub(super) fn structure_factory(trained_units: &[ObjectIdentity]) -> UnitDefinition {
            UnitDefinition::from(UnitBlueprint {
                kind: UnitKind::Structure,
                trained_units: trained_units.to_vec(),
                ..UnitBlueprint::default()
            })
        }

        pub(super) fn worker_factory() -> UnitDefinition {
            UnitDefinition::from(UnitBlueprint {
                kind: UnitKind::Worker,
                structures: vec![ObjectIdentity::new("ogre")],
                ..UnitBlueprint::default()
            })
        }

        pub(super) fn artillery_factory() -> UnitDefinition {
            let attack = UnitAttack::from(UnitAttackBlueprint {
                weapon_type: WeaponType::Artillery,
                ..UnitAttackBlueprint::default()
            });
            let combat = UnitCombat::from(UnitCombatBlueprint {
                attack: Some(attack),
                ..UnitCombatBlueprint::default()
            });
            UnitDefinition::from(UnitBlueprint {
                combat,
                ..UnitBlueprint::default()
            })
        }
    }

    #[test]
    fn a_structure_that_trains_has_the_rally_command_alone() {
        let object_index = object_index_factory();
        let structure = fixture::object_factory(("hbar", Some(Race::Human)));
        let unit = fixture::structure_factory(&[ObjectIdentity::new("hfoo")]);

        let command_card = CommandCard::from((&object_index, &structure, &unit));

        assert_eq!(command_card.commands(), [RALLY_COMMAND]);
    }

    #[test]
    fn a_structure_that_attacks_and_trains_has_the_commands_of_its_attack_first() {
        let object_index = object_index_factory();
        let structure = fixture::object_factory(("hgtw", Some(Race::Human)));
        let unit = fixture::structure_factory(&[ObjectIdentity::new("hfoo")]);

        let command_card = CommandCard::from((&object_index, &structure, &unit));

        let expectation = [ATTACK_COMMAND, STOP_COMMAND, RALLY_COMMAND];
        assert_eq!(command_card.commands(), expectation);
    }

    #[test]
    fn a_plain_structure_has_no_command() {
        let object_index = object_index_factory();
        let structure = fixture::object_factory(("hhou", Some(Race::Human)));
        let unit = fixture::structure_factory(&[]);

        let command_card = CommandCard::from((&object_index, &structure, &unit));

        assert_eq!(command_card, CommandCard::default());
    }

    #[test]
    fn a_soldier_has_the_mobile_commands() {
        let object_index = object_index_factory();
        let soldier = fixture::object_factory(("hfoo", Some(Race::Human)));
        let unit = UnitDefinition::default();

        let command_card = CommandCard::from((&object_index, &soldier, &unit));

        assert_eq!(command_card.commands(), MOBILE_COMMANDS);
    }

    #[test]
    fn artillery_attacks_the_ground_where_the_command_is_known() {
        let object_index = object_index_factory();
        let soldier = fixture::object_factory(("hmtm", Some(Race::Human)));
        let unit = fixture::artillery_factory();

        let command_cards = [object_index, ObjectIndex::default()]
            .map(|object_index| CommandCard::from((&object_index, &soldier, &unit)));

        let [command_card, command_card_counterpart] = command_cards;
        assert!(command_card.commands().contains(&GROUND_ATTACK_COMMAND));
        assert_eq!(command_card_counterpart, CommandCard::default());
    }

    #[test]
    fn a_worker_has_the_construction_command_of_its_race_first() {
        let object_index = object_index_factory();
        let unit = fixture::worker_factory();
        let races = [
            Race::Human,
            Race::Orc,
            Race::NightElf,
            Race::Undead,
            Race::Neutral,
        ];

        let commands = races.map(|race| {
            let worker = fixture::object_factory(("opeo", Some(race)));
            let command_card = CommandCard::from((&object_index, &worker, &unit));
            command_card.commands()[0].text()
        });

        let expectation = [
            "CmdBuildHuman",
            "CmdBuildOrc",
            "CmdBuildNightElf",
            "CmdBuildUndead",
            "CmdBuild",
        ];
        assert_eq!(commands, expectation);
    }

    #[test]
    fn a_worker_without_a_race_has_no_construction_command() {
        let object_index = object_index_factory();
        let worker = fixture::object_factory(("opeo", None));
        let unit = fixture::worker_factory();

        let command_card = CommandCard::from((&object_index, &worker, &unit));

        assert_eq!(command_card.commands(), MOBILE_COMMANDS);
    }

    #[test]
    fn a_worker_of_a_race_without_a_command_has_the_general_construction_command() {
        let objects = object_index_factory().objects().to_vec();
        let race_command = ObjectIdentity::new("CmdBuildOrc");
        let objects: Vec<Object> = objects
            .into_iter()
            .filter(|object| *object.identity() != race_command)
            .collect();
        let object_index = ObjectIndex::from(objects);
        let worker = fixture::object_factory(("opeo", Some(Race::Orc)));

        let command_card = CommandCard::from((&object_index, &worker, &fixture::worker_factory()));

        assert_eq!(command_card.commands()[0], CONSTRUCTION_COMMAND);
    }
}
