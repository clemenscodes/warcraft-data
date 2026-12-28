pub mod coordinate;
pub mod gameplay_constants;
pub mod hotkey;
pub mod identity;
pub mod object;
pub mod talent_variant;
pub mod unit_swap;

mod default_value;
mod formatter;

use crate::error::DocumentError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use formatter::LineFormatter;
use gameplay_constants::GameplayConstantsDocument;
use hotkey::section::SectionHotkeysDocument;
use hotkey::system::SystemHotkeyDocument;
use identity::IdentityDocuments;
use object::ObjectDocument;
use serde::{Deserialize, Serialize};
use serde_json::Serializer;
use std::io::Write;
use talent_variant::TalentVariantDocument;
use unit_swap::UnitSwapDocument;
use warcraft_application::catalog::record::CatalogRecord;
use warcraft_application::catalog::record::gameplay_constants::GameplayConstantsRecord;
use warcraft_application::catalog::record::hotkey::section::SectionHotkeysRecord;
use warcraft_application::catalog::record::hotkey::system::SystemHotkeyRecord;
use warcraft_application::catalog::record::object::ObjectRecord;
use warcraft_application::catalog::record::talent_variant::TalentVariantRecord;
use warcraft_application::catalog::record::unit_swap::UnitSwapRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogDocument<'text> {
    #[serde(borrow)]
    pub objects: Vec<ObjectDocument<'text>>,
    pub default_hotkeys: Vec<SectionHotkeysDocument>,
    pub localized_hotkeys: Vec<SectionHotkeysDocument>,
    #[serde(borrow)]
    pub system_hotkeys: Vec<SystemHotkeyDocument<'text>>,
    #[serde(borrow)]
    pub talent_variants: Vec<TalentVariantDocument<'text>>,
    #[serde(borrow)]
    pub unit_tiers: Vec<IdentityDocuments<'text>>,
    #[serde(borrow)]
    pub unit_swaps: Vec<UnitSwapDocument<'text>>,
    pub gameplay_constants: GameplayConstantsDocument,
}

impl Layer for CatalogDocument<'_> {
    type Layer = InfrastructureLayer;
}

impl CatalogDocument<'_> {
    pub fn try_serialize_document<Writer: Write>(
        &self,
        writer: Writer,
    ) -> Result<(), DocumentError> {
        let formatter = LineFormatter::default();
        let mut serializer = Serializer::with_formatter(writer, formatter);
        self.serialize(&mut serializer).map_err(DocumentError::from)
    }
}

impl<'text> TryFrom<&'text str> for CatalogDocument<'text> {
    type Error = DocumentError;

    fn try_from(text: &'text str) -> Result<Self, Self::Error> {
        serde_json::from_str(text).map_err(DocumentError::from)
    }
}

impl<'text> From<CatalogRecord<'text>> for CatalogDocument<'text> {
    fn from(record: CatalogRecord<'text>) -> Self {
        let CatalogRecord {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talent_variants,
            unit_tiers,
            unit_swaps,
            gameplay_constants,
        } = record;
        Self {
            objects: objects.into_iter().map(ObjectDocument::from).collect(),
            default_hotkeys: default_hotkeys
                .into_iter()
                .map(SectionHotkeysDocument::from)
                .collect(),
            localized_hotkeys: localized_hotkeys
                .into_iter()
                .map(SectionHotkeysDocument::from)
                .collect(),
            system_hotkeys: system_hotkeys
                .into_iter()
                .map(SystemHotkeyDocument::from)
                .collect(),
            talent_variants: talent_variants
                .into_iter()
                .map(TalentVariantDocument::from)
                .collect(),
            unit_tiers: unit_tiers
                .into_iter()
                .map(IdentityDocuments::from)
                .collect(),
            unit_swaps: unit_swaps.into_iter().map(UnitSwapDocument::from).collect(),
            gameplay_constants: GameplayConstantsDocument::from(gameplay_constants),
        }
    }
}

impl<'text> From<CatalogDocument<'text>> for CatalogRecord<'text> {
    fn from(document: CatalogDocument<'text>) -> Self {
        let CatalogDocument {
            objects,
            default_hotkeys,
            localized_hotkeys,
            system_hotkeys,
            talent_variants,
            unit_tiers,
            unit_swaps,
            gameplay_constants,
        } = document;
        Self {
            objects: objects.into_iter().map(ObjectRecord::from).collect(),
            default_hotkeys: default_hotkeys
                .into_iter()
                .map(SectionHotkeysRecord::from)
                .collect(),
            localized_hotkeys: localized_hotkeys
                .into_iter()
                .map(SectionHotkeysRecord::from)
                .collect(),
            system_hotkeys: system_hotkeys
                .into_iter()
                .map(SystemHotkeyRecord::from)
                .collect(),
            talent_variants: talent_variants
                .into_iter()
                .map(TalentVariantRecord::from)
                .collect(),
            unit_tiers: unit_tiers.into_iter().map(Vec::from).collect(),
            unit_swaps: unit_swaps.into_iter().map(UnitSwapRecord::from).collect(),
            gameplay_constants: GameplayConstantsRecord::from(gameplay_constants),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use warcraft_application::ability::AbilityClass;
        use warcraft_application::catalog::record::CatalogRecord;
        use warcraft_application::catalog::record::hotkey::section::SectionHotkeysRecord;
        use warcraft_application::catalog::record::hotkey::system::SystemHotkeyRecord;
        use warcraft_application::catalog::record::object::ObjectRecord;
        use warcraft_application::catalog::record::object::definition::DefinitionRecord;
        use warcraft_application::catalog::record::object::definition::ability::AbilityRecord;
        use warcraft_application::catalog::record::object::definition::ability::off_state::OffStateRecord;
        use warcraft_application::catalog::record::object::definition::command::CommandRecord;
        use warcraft_application::catalog::record::object::definition::item::ItemRecord;
        use warcraft_application::catalog::record::object::definition::unit::UnitRecord;
        use warcraft_application::catalog::record::object::definition::unit::combat::CombatRecord;
        use warcraft_application::catalog::record::object::definition::unit::hero::HeroRecord;
        use warcraft_application::catalog::record::object::definition::upgrade::UpgradeRecord;
        use warcraft_application::catalog::record::talent_variant::TalentVariantRecord;
        use warcraft_application::catalog::record::unit_swap::UnitSwapRecord;
        use warcraft_application::hotkey::{HotkeyModifier, SystemHotkeyClass};
        use warcraft_application::item::ItemClass;
        use warcraft_application::race::Race;
        use warcraft_application::unit::editor::{EditorPresence, EditorVisibility};
        use warcraft_application::unit::{UnitKind, UnitMode, UnitSpecialty};

        pub(super) const DOCUMENT_TEXT: &str = concat!(
            "{\n\"objects\":[\n",
            r#"{"identity":"hfoo","names":["Footman"],"definition":{"unit":{"gold_cost":135}}},"#,
            "\n",
            r#"{"identity":"Rhme","definition":{"upgrade":{"maximum_level":3}}}"#,
            "\n],\n\"default_hotkeys\":[\n",
            r#"{"section":"hfoo","hotkey":"F"}"#,
            "\n],\n\"localized_hotkeys\":[\n",
            r#"{"section":"hfoo","hotkey":"T"}"#,
            "\n],\n\"system_hotkeys\":[\n",
            r#"{"section":"itm1","comment":"Item slot 1","default_key_code":103,"class":"game"}"#,
            "\n],\n\"talent_variants\":[\n",
            r#"{"talent":"AHa1","base_ability":"AHas"}"#,
            "\n],\n\"unit_tiers\":[\n",
            r#"["hwat","hwt2"]"#,
            "\n],\n\"unit_swaps\":[\n",
            r#"{"former_unit":"hmtt","replacement_unit":"hrtt"}"#,
            "\n],\n\"gameplay_constants\":{\n",
            r#""strength_bonuses":{"attack_bonus":1000,"hit_point_bonus":25,"regeneration_bonus":50},"#,
            "\n",
            r#""intelligence_bonuses":{"mana_bonus":15,"regeneration_bonus":50},"#,
            "\n",
            r#""agility_bonuses":{"defense_bonus":300,"attack_speed_bonus":20},"#,
            "\n\"maximum_hero_level\":10,\n",
            r#""damage_matrix":{"normal_attack":[1000,1500,1000,700,1000,1000,50,1000],"#,
            r#""pierce_attack":[2000,750,1000,350,1000,500,50,1500],"#,
            r#""siege_attack":[1000,500,1000,1500,1000,500,50,1500],"#,
            r#""magic_attack":[1250,750,2000,350,1000,500,50,1000],"#,
            r#""chaos_attack":[1000,1000,1000,1000,1000,1000,1000,1000],"#,
            r#""spell_attack":[1000,1000,1000,1000,1000,700,50,1000],"#,
            r#""hero_attack":[1000,1000,1000,500,1000,1000,50,1000]}"#,
            "\n}\n}\n",
        );

        fn object_factory(
            (identity, definition): (&'static str, DefinitionRecord<'static>),
        ) -> ObjectRecord<'static> {
            ObjectRecord {
                identity,
                names: vec![String::from("Footman")],
                icons: vec![String::from("commandbuttons/btnfootman.blp")],
                race: Some(Race::Human),
                default_button_position: "0,0".parse().ok(),
                default_research_button_position: "1,0".parse().ok(),
                tip_levels: vec![String::from("Train")],
                ubertip_levels: vec![String::from("Trains.")],
                off_tip: Some(String::from("Stop")),
                off_ubertip: Some(String::from("Stops.")),
                definition,
            }
        }

        pub(super) fn record_factory() -> CatalogRecord<'static> {
            let ability = AbilityRecord {
                maximum_level: 1,
                class: AbilityClass::Ultimate,
                cooldowns: [9000, 0, 0, 0, 0],
                evasion_chances: [100, 0, 0, 0, 0],
                default_button_position: "0,2".parse().ok(),
                default_research_button_position: "1,2".parse().ok(),
                ubertip: Some(String::from("Defends.")),
                research_ubertip: Some(String::from("Teaches defense.")),
                code: Some("Adef"),
                morph_unit: Some("hfoo"),
                off_state: OffStateRecord {
                    tip: Some(String::from("Stop")),
                    ..OffStateRecord::default()
                },
            };
            let item = ItemRecord {
                class: ItemClass::Artifact,
                abilities: vec!["AIar"],
                cooldown_group: Some("AEar"),
            };
            let command = CommandRecord {
                tip: Some(String::from("Attack")),
                ..CommandRecord::default()
            };
            let unit = UnitRecord {
                kind: UnitKind::Structure,
                construction_time: 60,
                level: 2,
                gold_cost: 135,
                abilities: vec!["Adef"],
                hero_abilities: vec!["AHhb"],
                researches: vec!["Rhme"],
                structures: vec!["hbar"],
                trained_units: vec!["hkni"],
                sold_items: vec!["afac"],
                sold_units: vec!["nmer"],
                mode: UnitMode::Campaign,
                editor_presence: EditorPresence::Absence,
                editor_visibility: EditorVisibility::Concealment,
                specialty: UnitSpecialty::Specialty,
                combat: CombatRecord {
                    hit_points: 420,
                    ..CombatRecord::default()
                },
                hero_attributes: Some(HeroRecord::default()),
            };
            let objects = [
                ("Adef", DefinitionRecord::from(ability)),
                ("afac", DefinitionRecord::from(item)),
                ("CmdAttack", DefinitionRecord::from(command)),
                ("hfoo", DefinitionRecord::from(unit)),
                (
                    "Rhme",
                    DefinitionRecord::from(UpgradeRecord { maximum_level: 3 }),
                ),
            ];
            let hotkeys = SectionHotkeysRecord {
                section: String::from("hfoo"),
                hotkey: Some(String::from("F")),
                ..SectionHotkeysRecord::default()
            };
            let system_hotkey = SystemHotkeyRecord {
                section: "itm1",
                comment: String::from("Item slot 1"),
                default_key_code: 103,
                default_modifier: HotkeyModifier::Alt,
                class: SystemHotkeyClass::Game,
            };
            let talent_variant = TalentVariantRecord {
                talent: "AHa1",
                base_ability: "AHas",
            };
            let unit_swap = UnitSwapRecord {
                former_unit: "hmtt",
                replacement_unit: "hrtt",
            };
            CatalogRecord {
                objects: Vec::from(objects.map(object_factory)),
                default_hotkeys: vec![hotkeys.clone()],
                localized_hotkeys: vec![hotkeys],
                system_hotkeys: vec![system_hotkey],
                talent_variants: vec![talent_variant],
                unit_tiers: vec![vec!["hwat"]],
                unit_swaps: vec![unit_swap],
                ..CatalogRecord::default()
            }
        }
    }

    #[test]
    fn a_document_converts_into_the_record_it_states() {
        let document = CatalogDocument::try_from(fixture::DOCUMENT_TEXT).unwrap();

        let record = CatalogRecord::from(document);

        let object_texts = record.objects.iter().map(|object| object.identity);
        assert!(object_texts.eq(["hfoo", "Rhme"]));
        assert_eq!(record.default_hotkeys[0].hotkey.as_deref(), Some("F"));
        assert_eq!(record.localized_hotkeys[0].hotkey.as_deref(), Some("T"));
        assert_eq!(record.system_hotkeys[0].section, "itm1");
        assert_eq!(record.talent_variants[0].talent, "AHa1");
        assert_eq!(record.unit_tiers, [["hwat", "hwt2"]]);
        assert_eq!(record.unit_swaps[0].former_unit, "hmtt");
        assert_eq!(
            record.gameplay_constants,
            GameplayConstantsRecord::default()
        );
    }

    #[test]
    fn a_record_converts_into_the_document_it_was_read_from() {
        let document = CatalogDocument::try_from(fixture::DOCUMENT_TEXT).unwrap();
        let record = CatalogRecord::from(document.clone());

        let record_document = CatalogDocument::from(record);

        assert_eq!(record_document, document);
    }

    #[test]
    fn a_document_serializes_as_the_text_it_was_read_from() {
        let document = CatalogDocument::try_from(fixture::DOCUMENT_TEXT).unwrap();
        let mut bytes: Vec<u8> = Vec::new();

        document.try_serialize_document(&mut bytes).unwrap();

        let text = String::from_utf8(bytes).unwrap();
        assert_eq!(text, fixture::DOCUMENT_TEXT);
    }

    #[test]
    fn a_writer_without_space_is_an_error() {
        let document = CatalogDocument::try_from(fixture::DOCUMENT_TEXT).unwrap();
        let mut bytes = [0; 8];

        let error = document
            .try_serialize_document(bytes.as_mut_slice())
            .unwrap_err();

        let text = error.to_string();
        assert!(text.starts_with("the document of the game data is broken"));
    }
    #[test]
    fn every_part_of_the_record_is_in_the_document() {
        let record = fixture::record_factory();
        let mut bytes: Vec<u8> = Vec::new();

        let document = CatalogDocument::from(record);

        document.try_serialize_document(&mut bytes).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let fields = r#""names":["Footman"],"icons":["commandbuttons/btnfootman.blp"],"race":"human","default_button_position":"0,0","default_research_button_position":"1,0","tip_levels":["Train"],"ubertip_levels":["Trains."],"off_tip":"Stop","off_ubertip":"Stops.""#;
        let ability = r#"{"ability":{"maximum_level":1,"class":"ultimate","cooldowns":[9000,0,0,0,0],"evasion_chances":[100,0,0,0,0],"default_button_position":"0,2","default_research_button_position":"1,2","ubertip":"Defends.","research_ubertip":"Teaches defense.","code":"Adef","morph_unit":"hfoo","off_state":{"tip":"Stop"}}}"#;
        let item = r#"{"item":{"class":"artifact","abilities":["AIar"],"cooldown_group":"AEar"}}"#;
        let command = r#"{"command":{"tip":"Attack"}}"#;
        let unit = r#"{"unit":{"kind":"structure","construction_time":60,"level":2,"gold_cost":135,"abilities":["Adef"],"hero_abilities":["AHhb"],"researches":["Rhme"],"structures":["hbar"],"trained_units":["hkni"],"sold_items":["afac"],"sold_units":["nmer"],"mode":"campaign","editor_presence":"absence","editor_visibility":"concealment","specialty":"specialty","combat":{"hit_points":420},"hero_attributes":{"primary_attribute":"strength"}}}"#;
        let upgrade = r#"{"upgrade":{"maximum_level":3}}"#;
        let expectation = [
            String::from("{"),
            String::from(r#""objects":["#),
            format!(r#"{{"identity":"Adef",{fields},"definition":{ability}}},"#),
            format!(r#"{{"identity":"afac",{fields},"definition":{item}}},"#),
            format!(r#"{{"identity":"CmdAttack",{fields},"definition":{command}}},"#),
            format!(r#"{{"identity":"hfoo",{fields},"definition":{unit}}},"#),
            format!(r#"{{"identity":"Rhme",{fields},"definition":{upgrade}}}"#),
            String::from("],"),
            String::from(r#""default_hotkeys":["#),
            String::from(r#"{"section":"hfoo","hotkey":"F"}"#),
            String::from("],"),
            String::from(r#""localized_hotkeys":["#),
            String::from(r#"{"section":"hfoo","hotkey":"F"}"#),
            String::from("],"),
            String::from(r#""system_hotkeys":["#),
            String::from(
                r#"{"section":"itm1","comment":"Item slot 1","default_key_code":103,"default_modifier":"alt","class":"game"}"#,
            ),
            String::from("],"),
            String::from(r#""talent_variants":["#),
            String::from(r#"{"talent":"AHa1","base_ability":"AHas"}"#),
            String::from("],"),
            String::from(r#""unit_tiers":["#),
            String::from(r#"["hwat"]"#),
            String::from("],"),
            String::from(r#""unit_swaps":["#),
            String::from(r#"{"former_unit":"hmtt","replacement_unit":"hrtt"}"#),
            String::from("],"),
        ];
        let lines: Vec<&str> = text.lines().take(expectation.len()).collect();
        assert_eq!(lines, expectation);
    }
}
