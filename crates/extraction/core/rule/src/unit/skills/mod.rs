use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::list_text::ListText;
use crate::row_cells::RowCells;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::IdentityList;
use extraction_core_table::Table;
use extraction_core_table::row::view::RowView;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitSkills {
    pub abilities: IdentityList,
    pub hero_abilities: IdentityList,
}

impl Layer for UnitSkills {
    type Layer = DomainLayer;
}

impl ValueObject for UnitSkills {}

impl From<&RowView<'_>> for UnitSkills {
    fn from(row_view: &RowView<'_>) -> Self {
        let [abilities, hero_abilities] = ["abilList", "heroAbilList"]
            .map(|column_name| row_view.trim_cell(column_name))
            .map(ListText::from)
            .map(IdentityList::from);
        Self {
            abilities,
            hero_abilities,
        }
    }
}

impl Entry for UnitSkills {
    fn merge_entry(self, supplement: Self) -> Self {
        Self {
            abilities: self.abilities.merge_list(&supplement.abilities),
            hero_abilities: self.hero_abilities.merge_list(&supplement.hero_abilities),
        }
    }
}

impl Rule for Entries<UnitSkills> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_balance_file() && path.file_name().ends_with("unitabilities.slk")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let table = Table::from(source_file.text().text());
        table
            .view_rows()
            .map(|row_view| {
                let identity_text = String::from(row_view.trim_cell("unitAbilID"));
                (identity_text, UnitSkills::from(&row_view))
            })
            .filter(|(identity_text, skills)| {
                !identity_text.is_empty() && *skills != UnitSkills::default()
            })
            .collect()
    }

    fn merge_file(self, supplement: Self) -> Self {
        self.merge_entries(supplement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_cells::tests::fixture::table_text_factory;
    use crate::source_file::tests::fixture::source_file_factory;
    use extraction_core_record::identity::RecordIdentity;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/unitabilities.slk";

        pub(super) fn skills_factory(rows: &[&[&str]]) -> Entries<UnitSkills> {
            let text = table_text_factory(&["unitAbilID", "abilList", "heroAbilList"], rows);
            let source_file = source_file_factory(PATH, &text);
            Entries::parse_file(&source_file)
        }
    }

    #[test]
    fn the_overlays_of_the_balance_state_skills() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:_balance/custom_v1.w3mod:units/unitabilities.slk",
            "war3.w3mod:_balance/melee_v0.w3mod:units/unitabilities.slk",
            "other.w3mod:_balance/custom_v1.w3mod:units/unitabilities.slk",
            "war3.w3mod:units/abilitydata.slk",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(Entries::<UnitSkills>::recognizes_path);

        assert_eq!(flags, [true, true, true, false, false]);
    }

    #[test]
    fn a_supplement_adds_the_abilities_a_unit_lacks() {
        let skills = fixture::skills_factory(&[&["Hamg", "AInv,_", "AHbz"]]);
        let supplement = fixture::skills_factory(&[&["Hamg", "ainv,Aloc", "AHab"]]);

        let result = skills.merge_file(supplement);

        let abilities = ["AInv", "Aloc"].map(RecordIdentity::from);
        let hero_abilities = ["AHbz", "AHab"].map(RecordIdentity::from);
        let expectation = UnitSkills {
            abilities: IdentityList::from_iter(abilities),
            hero_abilities: IdentityList::from_iter(hero_abilities),
        };
        assert_eq!(result.maybe_entry("Hamg"), Some(&expectation));
    }

    #[test]
    fn a_row_without_an_identity_or_without_abilities_states_nothing() {
        let rows: [&[&str]; 3] = [&["", "AInv", ""], &["hpea", "_", "-"], &["hfoo", "", ""]];

        let skills = fixture::skills_factory(&rows);

        assert_eq!(skills, Entries::default());
    }
}
