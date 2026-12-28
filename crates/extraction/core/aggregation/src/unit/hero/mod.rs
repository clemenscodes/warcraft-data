use crate::source::ObjectSource;
use crate::source::cells::SourceCells;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::object::definition::unit::ManaPool;
use extraction_core_record::objects::object::definition::unit::hero::primary_attribute::PrimaryAttribute;
use extraction_core_record::objects::object::definition::unit::hero::{
    AttributeBase, AttributeGrowth, HeroAttributes,
};
use extraction_core_record::quantity::{GrowthRate, RegenerationRate};
use extraction_core_rule::thousandths::Thousandths;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct HeroRow<'source> {
    cells: SourceCells<'source>,
    mana_bonus: u32,
}

impl Layer for HeroRow<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for HeroRow<'_> {}

impl HeroRow<'_> {
    pub(crate) fn maybe_attributes(&self) -> Option<HeroAttributes> {
        let strength = self.maybe_count("STR")?;
        let agility = self.maybe_count("AGI")?;
        let intelligence = self.maybe_count("INT")?;
        let primary_attribute = self.maybe_primary_attribute()?;
        let mana = intelligence * self.mana_bonus;
        let regeneration = RegenerationRate::from(self.parse_thousandths("regenMana"));
        let mana_pool = ManaPool { mana, regeneration };
        let base = AttributeBase {
            strength,
            agility,
            intelligence,
        };
        let [strength_growth, agility_growth, intelligence_growth] = [
            "STRplus", "AGIplus", "INTplus",
        ]
        .map(|column_name| GrowthRate::from(self.parse_thousandths(column_name)));
        let growth = AttributeGrowth {
            strength: strength_growth,
            agility: agility_growth,
            intelligence: intelligence_growth,
        };
        let attributes = HeroAttributes {
            mana_pool,
            base,
            growth,
            primary_attribute,
        };
        Some(attributes)
    }

    pub(crate) fn compute_primary_bonus(&self) -> u32 {
        self.maybe_attributes().map_or(0, |attributes| {
            let base = attributes.base;
            match attributes.primary_attribute {
                PrimaryAttribute::Strength => base.strength,
                PrimaryAttribute::Agility => base.agility,
                PrimaryAttribute::Intelligence => base.intelligence,
            }
        })
    }

    fn maybe_count(&self, column_name: &str) -> Option<u32> {
        self.cells.maybe_quantity(&[column_name])
    }

    fn maybe_primary_attribute(&self) -> Option<PrimaryAttribute> {
        self.cells
            .maybe_text("Primary")
            .into_iter()
            .flat_map(PrimaryAttribute::try_from)
            .next()
    }

    fn parse_thousandths(&self, column_name: &str) -> u32 {
        let quantity: f32 = self.cells.parse_quantity(&[column_name]);
        u32::from(Thousandths::from(quantity))
    }
}

impl<'source> From<ObjectSource<'source>> for HeroRow<'source> {
    fn from(source: ObjectSource<'source>) -> Self {
        let constants = source.game_data.constants_file.constants();
        Self {
            cells: source.cells(),
            mana_bonus: constants.intelligence_bonuses.mana_bonus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;
    use alloc::format;

    mod fixture {
        use super::*;

        pub(super) const COLUMNS: &str = "unitID|STR|AGI|INT|Primary|regenMana|STRplus|AGIplus|INTplus";

        pub(super) fn hero_results_factory(row_text: &str) -> (Option<HeroAttributes>, u32) {
            let table_text = format!("{COLUMNS}\n{row_text}");
            let game_data = game_data_factory(&[
                ("unitdata.slk", table_text.as_str()),
                ("miscgame.txt", "[Misc]\nIntManaBonus=15\n"),
            ]);
            let row = HeroRow::from(ObjectSource {
                game_data: &game_data,
                identity_text: "Hpal",
            });
            (row.maybe_attributes(), row.compute_primary_bonus())
        }
    }

    #[test]
    fn the_intelligence_of_a_hero_decides_its_mana() {
        let row_text = "Hpal|22|13|17|STR|0.01|2.7|1.5|1.8";

        let (attributes, _) = fixture::hero_results_factory(row_text);

        let mana_pool = ManaPool {
            mana: 255,
            regeneration: RegenerationRate::from(10),
        };
        let base = AttributeBase {
            strength: 22,
            agility: 13,
            intelligence: 17,
        };
        let [strength_growth, agility_growth, intelligence_growth] = [2700, 1500, 1800]
            .map(GrowthRate::from);
        let growth = AttributeGrowth {
            strength: strength_growth,
            agility: agility_growth,
            intelligence: intelligence_growth,
        };
        let expectation = HeroAttributes {
            mana_pool,
            base,
            growth,
            primary_attribute: PrimaryAttribute::Strength,
        };
        assert_eq!(attributes, Some(expectation));
    }

    #[test]
    fn the_base_of_the_primary_attribute_is_the_bonus() {
        let row_texts = [
            "Hpal|22|13|17|STR",
            "Hpal|22|13|17|AGI",
            "Hpal|22|13|17|INT",
        ];

        let results = row_texts.map(fixture::hero_results_factory);

        assert_eq!(
            results.map(|(_, primary_bonus)| primary_bonus),
            [22, 13, 17]
        );
    }

    #[test]
    fn a_unit_without_every_attribute_is_no_hero() {
        let row_texts = [
            "Hpal|-|13|17|STR",
            "Hpal|22|-|17|STR",
            "Hpal|22|13|-|STR",
            "Hpal|22|13|17|_",
            "Hpal|22|13|17|x",
        ];

        let results = row_texts.map(fixture::hero_results_factory);

        assert_eq!(results, [(None, 0); 5]);
    }
}
