use core::str::FromStr;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::object::cells::ObjectCells;

const ABSENT_VALUES: [&str; 3] = ["", "-", "_"];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct SourceCells<'source> {
    cells: Option<&'source ObjectCells>,
}

impl Layer for SourceCells<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for SourceCells<'_> {}

impl<'source> SourceCells<'source> {
    pub(crate) fn maybe_text(&self, column_name: &str) -> Option<&'source str> {
        self.cells
            .and_then(|cells| cells.maybe_cell(column_name))
            .map(|cell| cell.trim().trim_matches('"'))
            .filter(|text| !ABSENT_VALUES.contains(text))
    }

    pub(crate) fn maybe_quantity<Quantity: FromStr>(
        &self,
        column_names: &[&str],
    ) -> Option<Quantity> {
        column_names
            .iter()
            .find_map(|column_name| self.maybe_text(column_name))
            .into_iter()
            .flat_map(str::parse)
            .next()
    }

    pub(crate) fn parse_quantity<Quantity: FromStr + Default>(
        &self,
        column_names: &[&str],
    ) -> Quantity {
        self.maybe_quantity(column_names).unwrap_or_default()
    }

    pub(crate) fn parse_kind<Kind: From<&'source str> + Default>(&self, column_name: &str) -> Kind {
        self.maybe_text(column_name)
            .map(Kind::from)
            .unwrap_or_default()
    }
}

impl<'source> From<(&'source GameData, &str)> for SourceCells<'source> {
    fn from((game_data, identity_text): (&'source GameData, &str)) -> Self {
        let cells = game_data.object_cells.maybe_similar_entry(identity_text);
        Self { cells }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::game_data_factory;

    #[test]
    fn a_cell_without_a_value_is_absent() {
        let table_text = "unitID|race|HP|def|Primary|name\nhfoo|human|-|_||\"Bo";
        let game_data = game_data_factory(&[("unitdata.slk", table_text)]);
        let cells = SourceCells::from((&game_data, "hfoo"));

        let texts = ["race", "HP", "def", "Primary", "STR"]
            .map(|column_name| cells.maybe_text(column_name));

        assert_eq!(texts, [Some("human"), None, None, None, None]);
    }

    #[test]
    fn the_first_cell_with_a_value_decides_a_quantity() {
        let table_text = "unitID|realHP|HP|def|level\nhfoo|-|420|x|3";
        let game_data = game_data_factory(&[("unitdata.slk", table_text)]);
        let cells = SourceCells::from((&game_data, "hfoo"));

        let quantities: [u32; 3] = [["realHP", "HP"], ["def", "level"], ["STR", "AGI"]]
            .map(|column_names| cells.parse_quantity(&column_names));

        assert_eq!(quantities, [420, 0, 0]);
    }

    #[test]
    fn an_unknown_object_has_no_cells() {
        let game_data = GameData::default();

        let cells = SourceCells::from((&game_data, "hfoo"));

        assert_eq!(cells, SourceCells::default());
    }
}
