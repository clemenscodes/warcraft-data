use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::entries::{Entries, Entry};
use crate::list_text::ListText;
use crate::section_values::SectionValues;
use crate::source_file::SourceFile;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::identity::IdentityList;
use extraction_core_section::Section;
use extraction_core_section::text::{HeaderSyntax, SectionedText};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitProduction {
    pub structures: IdentityList,
    pub trained_units: IdentityList,
    pub researches: IdentityList,
    pub upgrades: IdentityList,
    pub sold_items: IdentityList,
    pub sold_units: IdentityList,
    pub crafted_items: IdentityList,
}

impl Layer for UnitProduction {
    type Layer = DomainLayer;
}

impl ValueObject for UnitProduction {}

impl UnitProduction {
    fn parse_list(section: &Section, key_text: &str) -> IdentityList {
        section
            .filter_values(&[key_text])
            .next_back()
            .map(|value| ListText::from(value.text()))
            .map(IdentityList::from)
            .unwrap_or_default()
    }
}

impl From<&Section> for UnitProduction {
    fn from(section: &Section) -> Self {
        Self {
            structures: Self::parse_list(section, "builds"),
            trained_units: Self::parse_list(section, "trains"),
            researches: Self::parse_list(section, "researches"),
            upgrades: Self::parse_list(section, "upgrade"),
            sold_items: Self::parse_list(section, "sellitems"),
            sold_units: Self::parse_list(section, "sellunits"),
            crafted_items: Self::parse_list(section, "makeitems"),
        }
    }
}

impl Entry for UnitProduction {
    fn merge_entry(self, supplement: Self) -> Self {
        Self {
            structures: self.structures.merge_list(&supplement.structures),
            trained_units: self.trained_units.merge_list(&supplement.trained_units),
            researches: self.researches.merge_list(&supplement.researches),
            upgrades: self.upgrades.merge_list(&supplement.upgrades),
            sold_items: self.sold_items.merge_list(&supplement.sold_items),
            sold_units: self.sold_units.merge_list(&supplement.sold_units),
            crafted_items: self.crafted_items.merge_list(&supplement.crafted_items),
        }
    }
}

impl Rule for Entries<UnitProduction> {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name().ends_with("unitfunc.txt")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        SectionedText::from((text, HeaderSyntax::LineEnd))
            .join_preamble()
            .sections()
            .rev()
            .map(|section| {
                let identity_text = String::from(section.identity().trimmed_text());
                (identity_text, UnitProduction::from(section))
            })
            .filter(|(_, production)| *production != UnitProduction::default())
            .collect()
    }

    fn merge_file(self, supplement: Self) -> Self {
        self.merge_entries(supplement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;
    use extraction_core_record::identity::RecordIdentity;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/humanunitfunc.txt";

        pub(super) fn productions_factory(text: &str) -> Entries<UnitProduction> {
            let source_file = source_file_factory(PATH, text);
            Entries::parse_file(&source_file)
        }

        pub(super) fn identity_list_factory(texts: &[&str]) -> IdentityList {
            texts.iter().copied().map(RecordIdentity::from).collect()
        }
    }

    #[test]
    fn a_base_file_alone_states_what_units_produce() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:_balance/custom_v0.w3mod:units/humanunitfunc.txt",
            "war3.w3mod:units/itemfunc.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths
            .each_ref()
            .map(Entries::<UnitProduction>::recognizes_path);

        assert_eq!(flags, [true, false, false]);
    }

    #[test]
    fn a_section_states_every_list_of_a_unit() {
        let text = "[ htow ]\nBuilds=hhou\nTrains=hpea,_\nResearches=Rhpm\nUpgrade=hkee\n\
                    Sellitems=stwp\nSellunits=nmer\nMakeitems=ankh\n";

        let productions = fixture::productions_factory(text);

        let expectation = UnitProduction {
            structures: fixture::identity_list_factory(&["hhou"]),
            trained_units: fixture::identity_list_factory(&["hpea"]),
            researches: fixture::identity_list_factory(&["Rhpm"]),
            upgrades: fixture::identity_list_factory(&["hkee"]),
            sold_items: fixture::identity_list_factory(&["stwp"]),
            sold_units: fixture::identity_list_factory(&["nmer"]),
            crafted_items: fixture::identity_list_factory(&["ankh"]),
        };
        assert_eq!(productions.maybe_entry("htow"), Some(&expectation));
    }

    #[test]
    fn the_last_value_of_a_key_and_the_first_section_of_an_identity_win() {
        let text = "[htow]\nTrains=hfoo\nTrains=hpea\n[htow]\nTrains=hkni\n[hhou]\nTrains=_\n";

        let productions = fixture::productions_factory(text);

        let expectation = UnitProduction {
            trained_units: fixture::identity_list_factory(&["hpea"]),
            ..UnitProduction::default()
        };
        assert_eq!(productions.maybe_entry("htow"), Some(&expectation));
        assert_eq!(productions.entry_count(), 1);
    }

    #[test]
    fn a_supplement_adds_the_identities_a_unit_lacks() {
        let productions = fixture::productions_factory("[htow]\nTrains=hpea\n");
        let supplement = fixture::productions_factory(
            "[htow]\nTrains=HPEA,hmil\nResearches=Rhpm\n",
        );

        let result = productions.merge_file(supplement);

        let expectation = UnitProduction {
            trained_units: fixture::identity_list_factory(&["hpea", "hmil"]),
            researches: fixture::identity_list_factory(&["Rhpm"]),
            ..UnitProduction::default()
        };
        assert_eq!(result.maybe_entry("htow"), Some(&expectation));
    }
}
