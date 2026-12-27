mod blueprint;
mod definition;
mod kind;
mod text;

pub use blueprint::ObjectBlueprint;
pub use definition::ObjectDefinition;
use domain_driven_design_core::aggregate_root::AggregateRoot;
use domain_driven_design_core::entity::Entity;
use domain_driven_design_core::layer::{DomainLayer, Layer};
pub use kind::ObjectKind;
pub use text::{ObjectText, ObjectTextBlueprint};
use warcraft_core_ability::AbilityDefinition;
use warcraft_core_command::CommandDefinition;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;

const CONCEALED_ICON: &str = "commandbuttons/btnselectheroon.blp";
const PASSIVE_ICON_DIRECTORY: &str = "passivebuttons/";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Object {
    blueprint: ObjectBlueprint,
}

impl Layer for Object {
    type Layer = DomainLayer;
}

impl Entity for Object {
    type Identity = ObjectIdentity;

    fn identity(&self) -> &Self::Identity {
        &self.blueprint.identity
    }
}

impl AggregateRoot for Object {}

impl From<ObjectBlueprint> for Object {
    fn from(blueprint: ObjectBlueprint) -> Self {
        Self { blueprint }
    }
}

impl Object {
    pub fn names(&self) -> &[String] {
        &self.blueprint.names
    }

    pub fn icons(&self) -> &[String] {
        &self.blueprint.icons
    }

    pub fn maybe_race(&self) -> Option<Race> {
        self.blueprint.race
    }

    pub fn definition(&self) -> &ObjectDefinition {
        &self.blueprint.definition
    }

    pub fn text(&self) -> &ObjectText {
        &self.blueprint.text
    }

    pub fn kind(&self) -> ObjectKind {
        ObjectKind::from(&self.blueprint.definition)
    }

    pub fn maybe_tip(&self) -> Option<&str> {
        let command = self.blueprint.definition.maybe_command();
        let command_tip = command.and_then(CommandDefinition::maybe_tip);
        let tip_levels = self.blueprint.text.tip_levels();
        tip_levels.first().map(String::as_str).or(command_tip)
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        let definition = &self.blueprint.definition;
        let ability_ubertip = definition
            .maybe_ability()
            .and_then(AbilityDefinition::maybe_ubertip);
        let command_ubertip = definition
            .maybe_command()
            .and_then(CommandDefinition::maybe_ubertip);
        let ubertip_levels = self.blueprint.text.ubertip_levels();
        let ubertip = ubertip_levels.first().map(String::as_str);
        ubertip.or(ability_ubertip).or(command_ubertip)
    }

    pub fn maybe_default_button_position(&self) -> Option<Coordinate> {
        let definition = &self.blueprint.definition;
        let ability_position = definition
            .maybe_ability()
            .and_then(AbilityDefinition::maybe_default_button_position);
        let command_position = definition
            .maybe_command()
            .and_then(CommandDefinition::maybe_default_button_position);
        let object_position = self.blueprint.default_button_position;
        object_position.or(ability_position).or(command_position)
    }

    pub fn maybe_default_research_button_position(&self) -> Option<Coordinate> {
        let ability = self.blueprint.definition.maybe_ability();
        let ability_position = ability
            .and_then(AbilityDefinition::maybe_default_research_button_position);
        let object_position = self.blueprint.default_research_button_position;
        object_position.or(ability_position)
    }

    pub fn has_visible_icon(&self) -> bool {
        self.blueprint.icons.iter().any(|icon| {
            let icon_path = icon.trim();
            !icon_path.is_empty() && !icon_path.eq_ignore_ascii_case(CONCEALED_ICON)
        })
    }

    pub fn has_passive_icon(&self) -> bool {
        self.blueprint.icons.first().is_some_and(|icon| {
            icon.to_ascii_lowercase()
                .starts_with(PASSIVE_ICON_DIRECTORY)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use warcraft_core_ability::AbilityBlueprint;
    use warcraft_core_command::CommandBlueprint;
    use warcraft_core_grid::{Column, Row};

    mod fixture {
        use super::{
            AbilityBlueprint, AbilityDefinition, Column, CommandBlueprint, CommandDefinition,
            Coordinate, Object, ObjectBlueprint, ObjectDefinition, Row,
        };

        pub fn button_position_factory() -> Coordinate {
            Coordinate::from((Column::LeftEdge, Row::Bottom))
        }

        pub fn research_button_position_factory() -> Coordinate {
            Coordinate::from((Column::RightEdge, Row::Top))
        }

        pub fn ability_factory() -> ObjectDefinition {
            ObjectDefinition::from(AbilityDefinition::from(AbilityBlueprint {
                ubertip: Some(String::from("the ubertip of the ability")),
                default_button_position: Some(button_position_factory()),
                default_research_button_position: Some(research_button_position_factory()),
                ..AbilityBlueprint::default()
            }))
        }

        pub fn command_factory() -> ObjectDefinition {
            ObjectDefinition::from(CommandDefinition::from(CommandBlueprint {
                tip: Some(String::from("the tip of the command")),
                ubertip: Some(String::from("the ubertip of the command")),
                default_button_position: Some(button_position_factory()),
            }))
        }

        pub fn icon_object_factory(icon: &str) -> Object {
            Object::from(ObjectBlueprint {
                icons: vec![String::from(icon)],
                ..ObjectBlueprint::default()
            })
        }
    }

    #[test]
    fn an_object_contains_every_value_of_its_blueprint() {
        let text = ObjectText::from(ObjectTextBlueprint {
            off_tip: Some(String::from("Stop Defending")),
            ..ObjectTextBlueprint::default()
        });
        let blueprint = ObjectBlueprint {
            identity: ObjectIdentity::new("Adef"),
            names: vec![String::from("Defend")],
            icons: vec![String::from("commandbuttons/btndefend.blp")],
            race: Some(Race::Human),
            definition: fixture::ability_factory(),
            text: text.clone(),
            ..ObjectBlueprint::default()
        };

        let object = Object::from(blueprint);

        assert_eq!(object.identity(), &ObjectIdentity::new("Adef"));
        assert_eq!(object.names(), ["Defend"]);
        assert_eq!(object.icons(), ["commandbuttons/btndefend.blp"]);
        assert_eq!(object.maybe_race(), Some(Race::Human));
        assert_eq!(object.kind(), ObjectKind::Ability);
        assert_eq!(object.definition(), &fixture::ability_factory());
        assert_eq!(object.text(), &text);
    }

    #[test]
    fn the_first_level_of_the_text_is_the_tooltip_of_an_object() {
        let text = ObjectText::from(ObjectTextBlueprint {
            tip_levels: ["the tip", "the next tip"].map(String::from).to_vec(),
            ubertip_levels: ["the ubertip", "the next ubertip"]
                .map(String::from)
                .to_vec(),
            ..ObjectTextBlueprint::default()
        });
        let object = Object::from(ObjectBlueprint {
            definition: fixture::command_factory(),
            text,
            ..ObjectBlueprint::default()
        });

        let tip = object.maybe_tip();

        assert_eq!(tip, Some("the tip"));
        assert_eq!(object.maybe_ubertip(), Some("the ubertip"));
    }

    #[test]
    fn an_object_without_a_text_has_the_tooltip_of_its_definition() {
        let objects = [
            fixture::command_factory(),
            fixture::ability_factory(),
            ObjectDefinition::default(),
        ]
        .map(|definition| {
            Object::from(ObjectBlueprint {
                definition,
                ..ObjectBlueprint::default()
            })
        });

        let tips = objects.each_ref().map(Object::maybe_tip);

        let ubertips = objects.each_ref().map(Object::maybe_ubertip);
        assert_eq!(tips, [Some("the tip of the command"), None, None]);
        assert_eq!(
            ubertips,
            [
                Some("the ubertip of the command"),
                Some("the ubertip of the ability"),
                None
            ]
        );
    }

    #[test]
    fn an_object_without_a_position_has_the_positions_of_its_definition() {
        let objects = [
            fixture::command_factory(),
            fixture::ability_factory(),
            ObjectDefinition::default(),
        ]
        .map(|definition| {
            Object::from(ObjectBlueprint {
                definition,
                ..ObjectBlueprint::default()
            })
        });

        let button_positions = objects
            .each_ref()
            .map(Object::maybe_default_button_position);

        let research_button_positions = objects
            .each_ref()
            .map(Object::maybe_default_research_button_position);
        let button_position = Some(fixture::button_position_factory());
        let research_button_position = Some(fixture::research_button_position_factory());
        assert_eq!(button_positions, [button_position, button_position, None]);
        assert_eq!(
            research_button_positions,
            [None, research_button_position, None]
        );
    }

    #[test]
    fn the_positions_of_an_object_precede_the_positions_of_its_definition() {
        let coordinate = Coordinate::from((Column::LeftCenter, Row::Middle));
        let object = Object::from(ObjectBlueprint {
            definition: fixture::ability_factory(),
            default_button_position: Some(coordinate),
            default_research_button_position: Some(coordinate),
            ..ObjectBlueprint::default()
        });

        let button_position = object.maybe_default_button_position();

        assert_eq!(button_position, Some(coordinate));
        assert_eq!(
            object.maybe_default_research_button_position(),
            Some(coordinate)
        );
    }

    #[test]
    fn an_empty_icon_and_the_icon_of_a_selected_hero_are_not_visible() {
        let objects = [
            "commandbuttons/btndefend.blp",
            " ",
            " CommandButtons/BTNSelectHeroOn.blp ",
        ]
        .map(fixture::icon_object_factory);

        let visibilities = objects.map(|object| object.has_visible_icon());

        assert_eq!(visibilities, [true, false, false]);
    }

    #[test]
    fn only_an_icon_of_the_passive_directory_is_a_passive_icon() {
        let objects = [
            "PassiveButtons/pasbtndefend.blp",
            "commandbuttons/btndefend.blp",
        ]
        .map(fixture::icon_object_factory);

        let has_passive_icons = objects.map(|object| object.has_passive_icon());

        assert_eq!(has_passive_icons, [true, false]);
        assert!(!Object::default().has_passive_icon());
    }
}
