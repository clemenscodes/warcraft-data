use crate::row_cells::RowCells;
use crate::thousandths::Thousandths;
use alloc::format;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::RecordIdentity;
use extraction_core_record::objects::object::definition::ability::{
    AbilityClass, MAXIMUM_ABILITY_LEVEL,
};
use extraction_core_record::quantity::Cooldown;
use extraction_core_record::race::Race;
use extraction_core_table::row::view::RowView;

const STANDARD_LEVEL_TEXT: &str = "3";
const HERO_MARK: &str = "1";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HeroAbility {
    pub race: Race,
    pub maximum_level: usize,
    pub class: AbilityClass,
    pub name: String,
    pub identity: RecordIdentity,
    pub cooldowns: [Cooldown; MAXIMUM_ABILITY_LEVEL],
}

impl Layer for HeroAbility {
    type Layer = DomainLayer;
}

impl ValueObject for HeroAbility {}

impl HeroAbility {
    pub(crate) fn maybe_row_ability(row_view: &RowView<'_>) -> Option<(String, Self)> {
        let is_hero_row = row_view.maybe_cell("hero") == Some(HERO_MARK);
        let identity_text = Some(row_view.trim_cell("alias"))
            .filter(|identity_text| is_hero_row && !identity_text.is_empty())?;
        let race = Self::maybe_race(row_view)?;
        let comments = row_view.maybe_cell("comments")?;
        let (hero_name, suffix) = comments.split_once(" - ")?;
        let name = suffix.split_once('(').map_or(suffix, |(name, _)| name);
        let is_ultimate = row_view.maybe_cell("levels") != Some(STANDARD_LEVEL_TEXT);
        let ability = Self {
            race,
            maximum_level: if is_ultimate { 1 } else { 3 },
            class: AbilityClass::from(is_ultimate),
            name: String::from(name.trim()),
            identity: RecordIdentity::from(identity_text),
            cooldowns: Self::parse_cooldowns(row_view),
        };
        Some((String::from(hero_name.trim()), ability))
    }

    fn maybe_race(row_view: &RowView<'_>) -> Option<Race> {
        match row_view.maybe_cell("race") {
            Some("human") => Some(Race::Human),
            Some("nightelf") => Some(Race::NightElf),
            Some("orc") => Some(Race::Orc),
            Some("undead") => Some(Race::Undead),
            Some("creeps") => Some(Race::Neutral),
            _ => None,
        }
    }

    fn parse_cooldowns(row_view: &RowView<'_>) -> [Cooldown; MAXIMUM_ABILITY_LEVEL] {
        core::array::from_fn(|index| {
            let level = index + 1;
            let seconds = row_view.parse_quantity(&format!("Cool{level}"));
            let milliseconds = u32::from(Thousandths::from(seconds));
            Cooldown::from(milliseconds)
        })
    }
}
