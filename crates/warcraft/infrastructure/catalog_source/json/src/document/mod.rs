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
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use formatter::LineFormatter;
use gameplay_constants::GameplayConstantsRecord;
use hotkey::section::SectionHotkeysRecord;
use hotkey::system::SystemHotkeyRecord;
use identity::IdentityRecords;
use object::ObjectRecord;
use serde::{Deserialize, Serialize};
use serde_json::Serializer;
use std::io::Write;
use talent_variant::TalentVariantRecord;
use unit_swap::UnitSwapRecord;
use warcraft_core_ability::TalentVariant;
use warcraft_core_balance::GameplayConstants;
use warcraft_core_catalog::{Catalog, CatalogBlueprint, UnitTiers};
use warcraft_core_hotkey::{SectionHotkeys, SystemHotkey};
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_object::Object;
use warcraft_core_upgrade::UnitSwap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogDocument<'text> {
    #[serde(borrow)]
    pub objects: Vec<ObjectRecord<'text>>,
    pub default_hotkeys: Vec<SectionHotkeysRecord>,
    pub localized_hotkeys: Vec<SectionHotkeysRecord>,
    #[serde(borrow)]
    pub system_hotkeys: Vec<SystemHotkeyRecord<'text>>,
    #[serde(borrow)]
    pub talent_variants: Vec<TalentVariantRecord<'text>>,
    #[serde(borrow)]
    pub unit_tiers: Vec<IdentityRecords<'text>>,
    #[serde(borrow)]
    pub unit_swaps: Vec<UnitSwapRecord<'text>>,
    pub gameplay_constants: GameplayConstantsRecord,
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

impl From<CatalogDocument<'static>> for Catalog {
    fn from(document: CatalogDocument<'static>) -> Self {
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
        let default_sections = default_hotkeys.into_iter().map(SectionHotkeys::from);
        let localized_sections = localized_hotkeys.into_iter().map(SectionHotkeys::from);
        let tiers = unit_tiers.into_iter().map(|units| {
            let identities: Vec<ObjectIdentity> = Vec::from(units);
            UnitTiers::from(identities)
        });
        Self::from(CatalogBlueprint {
            objects: objects.into_iter().map(Object::from).collect(),
            default_hotkeys: default_sections.collect(),
            localized_hotkeys: localized_sections.collect(),
            system_hotkeys: system_hotkeys.into_iter().map(SystemHotkey::from).collect(),
            talent_variants: talent_variants
                .into_iter()
                .map(TalentVariant::from)
                .collect(),
            unit_tiers: tiers.collect(),
            unit_swaps: unit_swaps.into_iter().map(UnitSwap::from).collect(),
            gameplay_constants: GameplayConstants::from(gameplay_constants),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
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
    }

    #[test]
    fn a_document_converts_into_the_catalog_it_states() {
        let document = CatalogDocument::try_from(fixture::DOCUMENT_TEXT).unwrap();

        let catalog = Catalog::from(document);

        let units = ["hwat", "hwt2"].map(ObjectIdentity::from);
        let identity_counts = [
            catalog.objects().len(),
            catalog.default_hotkeys().len(),
            catalog.localized_hotkeys().len(),
            catalog.system_hotkeys().len(),
            catalog.talent_variants().len(),
            catalog.unit_swaps().len(),
        ];
        assert_eq!(identity_counts, [2, 1, 1, 1, 1, 1]);
        assert_eq!(catalog.default_hotkeys()[0].maybe_hotkey(), Some("F"));
        assert_eq!(catalog.localized_hotkeys()[0].maybe_hotkey(), Some("T"));
        assert_eq!(catalog.unit_tiers(), [UnitTiers::from(Vec::from(units))]);
        assert_eq!(catalog.gameplay_constants(), &GameplayConstants::default());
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
}
