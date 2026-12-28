use extraction_core_record::identity::RecordIdentity;
use extraction_core_table::row::view::RowView;

const UNIT_IDENTITY_LENGTH: usize = 4;

pub(crate) trait RowCells {
    fn trim_cell(&self, column_name: &str) -> &str;

    fn parse_count(&self, column_name: &str) -> u32 {
        let count_outcome = self.trim_cell(column_name).parse();
        count_outcome.into_iter().next().unwrap_or_default()
    }

    fn parse_level_count(&self) -> usize {
        let count_outcome = self.trim_cell("levels").parse();
        count_outcome.into_iter().next().unwrap_or_default()
    }

    fn parse_quantity(&self, column_name: &str) -> f32 {
        let quantity_outcome = self.trim_cell(column_name).parse();
        quantity_outcome.into_iter().next().unwrap_or_default()
    }

    fn maybe_unit(&self, column_name: &str) -> Option<RecordIdentity> {
        let cell = self.trim_cell(column_name);
        let has_unit_shape = cell.len() == UNIT_IDENTITY_LENGTH
            && cell.bytes().all(|byte| byte.is_ascii_alphanumeric());
        has_unit_shape.then(|| RecordIdentity::from(cell))
    }
}

impl RowCells for RowView<'_> {
    fn trim_cell(&self, column_name: &str) -> &str {
        self.maybe_cell(column_name).unwrap_or_default().trim()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::vec::Vec;
    use extraction_core_table::Table;

    pub(crate) mod fixture {
        use alloc::format;
        use alloc::string::String;
        pub(crate) fn table_text_factory(columns: &[&str], rows: &[&[&str]]) -> String {
            let cell_lines = core::iter::once(&columns).chain(rows).zip(1..).flat_map(
                |(cells, row_index)| {
                    cells.iter().zip(1..).map(move |(cell, column_index)| {
                        format!("C;X{column_index};Y{row_index};K\"{cell}\"\n")
                    })
                },
            );
            let cell_text: String = cell_lines.collect();
            format!("ID;P\n{cell_text}E\n")
        }
    }

    #[test]
    fn a_cell_that_is_no_number_is_zero() {
        let text = fixture::table_text_factory(&["Level", "levels"], &[&["-", "x"], &[" 3 ", "2"]]);
        let table = Table::from(text);

        let results: Vec<(u32, usize, f32)> = table
            .view_rows()
            .map(|row_view| {
                let count = row_view.parse_count("Level");
                let level_count = row_view.parse_level_count();
                (count, level_count, row_view.parse_quantity("Level"))
            })
            .collect();

        assert_eq!(results, [(0, 0, 0.0), (3, 2, 3.0)]);
    }
}
