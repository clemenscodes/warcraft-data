mod combat;
mod hero;
mod skills;

use crate::icon_path::IconPath;
use crate::object::ObjectDraft;
use crate::racial_ability::RacialAbilities;
use crate::source::ObjectSource;
use crate::source::tooltip::Tooltip;
use alloc::string::String;
use alloc::vec::Vec;
use combat::CombatRow;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::objects::ObjectRecords;
use extraction_core_record::objects::object::ObjectRecord;
use extraction_core_record::objects::object::definition::DefinitionRecord;
use extraction_core_record::objects::object::definition::unit::UnitRecord;
use extraction_core_record::objects::object::definition::unit::combat::UnitCombat;
use extraction_core_record::objects::object::definition::unit::editor::{
    EditorPresence, EditorVisibility,
};
use extraction_core_record::objects::object::definition::unit::{
    UnitKind, UnitMode, UnitSpecialty,
};
use extraction_core_rule::game_data::GameData;
use extraction_core_rule::object::group::ObjectGroup;
use extraction_core_rule::unit::balance::UnitBalance;
use extraction_core_rule::unit::visibility::UnitVisibility;
use hero::HeroRow;
use skills::ButtonAbilities;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct UnitObjects {
    records: ObjectRecords,
}

impl Layer for UnitObjects {
    type Layer = DomainLayer;
}

impl ValueObject for UnitObjects {}

impl UnitObjects {
    pub(crate) fn records(self) -> ObjectRecords {
        self.records
    }

    fn maybe_name(source: &ObjectSource<'_>, balance: &UnitBalance) -> Option<String> {
        let race_group = ObjectGroup::Race { race: balance.race };
        [race_group, ObjectGroup::Campaign]
            .into_iter()
            .flat_map(|group| source.game_data.unit_texts.maybe_entries(group))
            .find_map(|texts| texts.maybe_entry(source.identity_text))
            .map(|text| text.name.clone())
    }

    fn maybe_ubertip(source: &ObjectSource<'_>, balance: &UnitBalance) -> Option<String> {
        let race_group = ObjectGroup::Race { race: balance.race };
        [race_group, ObjectGroup::Campaign, ObjectGroup::Commons]
            .into_iter()
            .flat_map(|group| source.game_data.unit_texts.maybe_entries(group))
            .flat_map(|texts| texts.maybe_similar_entry(source.identity_text))
            .find_map(|text| text.ubertip.as_deref())
            .map(|ubertip| Tooltip::resolve_legible_text(source.game_data, ubertip))
    }

    fn resolve_visibility(source: &ObjectSource<'_>) -> UnitVisibility {
        let visibilities = &source.game_data.unit_visibilities;
        let visibility = visibilities.maybe_entry(source.identity_text);
        visibility.copied().unwrap_or(UnitVisibility {
            mode: UnitMode::Melee,
            editor_presence: EditorPresence::Absence,
            editor_visibility: EditorVisibility::Visibility,
            specialty: UnitSpecialty::Standard,
        })
    }

    fn aggregate_unit(
        source: ObjectSource<'_>,
        balance: &UnitBalance,
        racial_abilities: &RacialAbilities<'_>,
    ) -> UnitRecord {
        let game_data = source.game_data;
        let skills = game_data.unit_skills.maybe_entry(source.identity_text);
        let skills = skills.cloned().unwrap_or_default();
        let productions = &game_data.unit_productions;
        let production = productions.maybe_entry(source.identity_text);
        let production = production.cloned().unwrap_or_default();
        let visibility = Self::resolve_visibility(&source);
        let production_kind = if production.structures.is_empty() {
            UnitKind::Soldier
        } else {
            UnitKind::Worker
        };
        let kind = if balance.kind == UnitKind::Worker {
            production_kind
        } else {
            balance.kind
        };
        let abilities = ButtonAbilities {
            game_data,
            race: balance.race,
            racial_abilities,
            abilities: skills.abilities,
        };
        let hero_abilities = ButtonAbilities {
            abilities: skills.hero_abilities,
            ..abilities.clone()
        };
        UnitRecord {
            kind,
            construction_time: balance.construction_time,
            level: balance.level,
            gold_cost: balance.gold_cost,
            abilities: abilities.select_abilities(&source.identity()),
            hero_abilities: hero_abilities.select_hero_abilities(balance.kind),
            researches: production
                .researches
                .into_iter()
                .chain(production.upgrades)
                .collect(),
            structures: production.structures,
            trained_units: production.trained_units,
            sold_items: production.sold_items.merge_list(&production.crafted_items),
            sold_units: production.sold_units,
            mode: visibility.mode,
            editor_presence: visibility.editor_presence,
            editor_visibility: visibility.editor_visibility,
            specialty: visibility.specialty,
            combat: UnitCombat::from(CombatRow::from(source)),
            hero_attributes: HeroRow::from(source).maybe_attributes(),
        }
    }

    fn maybe_record(
        source: ObjectSource<'_>,
        balance: &UnitBalance,
        racial_abilities: &RacialAbilities<'_>,
    ) -> Option<ObjectRecord> {
        let name = Self::maybe_name(&source, balance)?;
        let icon_text = source
            .game_data
            .unit_icons
            .icons()
            .maybe_path(source.identity_text);
        let icon_path = IconPath::from(icon_text.unwrap_or_default());
        let unit = Self::aggregate_unit(source, balance, racial_abilities);
        let record = ObjectRecord::from(ObjectDraft {
            source,
            names: Vec::from([name]),
            icons: icon_path.maybe_text().into_iter().collect(),
            race: Some(balance.race),
            definition: DefinitionRecord::from(unit),
        });
        let ubertips = match Self::maybe_ubertip(&source, balance) {
            Some(ubertip) => Vec::from([ubertip]),
            None => record.ubertips,
        };
        Some(ObjectRecord { ubertips, ..record })
    }
}

impl From<&GameData> for UnitObjects {
    fn from(game_data: &GameData) -> Self {
        let racial_abilities = RacialAbilities::from(game_data);
        let records = (&game_data.unit_balances)
            .into_iter()
            .flat_map(|(identity_text, balance)| {
                let source = ObjectSource {
                    game_data,
                    identity_text,
                };
                let record = Self::maybe_record(source, balance, &racial_abilities);
                record.map(|record| (source.identity(), record))
            })
            .collect();
        Self { records }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::tests::fixture::{game_data_factory, identity_list_factory};
    use extraction_core_record::identity::RecordIdentity;

    mod fixture {
        use super::*;

        pub(super) fn records_factory(files: &[(&str, &str)]) -> ObjectRecords {
            let game_data = game_data_factory(files);
            UnitObjects::from(&game_data).records()
        }

        pub(super) fn unit_factory(records: &ObjectRecords, identity_text: &str) -> UnitRecord {
            let identity = RecordIdentity::from(identity_text);
            let record = records.maybe_object(&identity).unwrap();
            match &record.definition {
                DefinitionRecord::Unit { unit } => UnitRecord::clone(unit),
                definition => panic!("{definition:?} is no unit"),
            }
        }
    }

    #[test]
    fn a_unit_without_a_name_is_no_object() {
        let records = fixture::records_factory(&[
            ("unitbalance.slk", "unitBalanceID\nhfoo\nhkni\nhcam"),
            ("humanunitstrings.txt", "[hfoo]\nName=Footman\n"),
            ("campaignunitstrings.txt", "[hcam]\nName=Captain\n"),
            ("unitskin.txt", "[hfoo]\nArt=Foot.blp\n"),
        ]);

        let results: Vec<(&[String], &[String])> = (&records)
            .into_iter()
            .map(|(_, record)| (record.names.as_slice(), record.icons.as_slice()))
            .collect();
        let [counterpart_name, name, icon] = ["Captain", "Footman", "foot.blp"].map(String::from);
        let expectation = [(&[counterpart_name][..], &[][..]), (&[name], &[icon])];
        assert_eq!(results, expectation);
    }

    #[test]
    fn the_production_of_a_unit_decides_its_kind() {
        let records = fixture::records_factory(&[
            (
                "unitbalance.slk",
                "unitBalanceID|defType|isbldg\nhpea||\nhfoo||\nHpal|hero|\nhbar||1",
            ),
            (
                "humanunitstrings.txt",
                "[hpea]\nName=A\n[hfoo]\nName=B\n[Hpal]\nName=C\n[hbar]\nName=D\n",
            ),
            (
                "humanunitfunc.txt",
                "[hpea]\nBuilds=hbar\n\
                 [hbar]\nResearches=Rhde\nUpgrade=hkee\nSellitems=phea\nMakeitems=pman\n",
            ),
        ]);

        let units = ["hpea", "hfoo", "Hpal", "hbar"]
            .map(|identity_text| fixture::unit_factory(&records, identity_text));

        let kinds = units.each_ref().map(|unit| unit.kind);
        let [_, _, _, structure] = &units;
        let expectation = [
            UnitKind::Worker,
            UnitKind::Soldier,
            UnitKind::Hero,
            UnitKind::Structure,
        ];
        assert_eq!(kinds, expectation);
        assert_eq!(
            structure.researches,
            identity_list_factory(&["Rhde", "hkee"])
        );
        assert_eq!(
            structure.sold_items,
            identity_list_factory(&["phea", "pman"])
        );
    }

    #[test]
    fn a_unit_without_a_row_of_visibility_is_absent_from_the_editor() {
        let records = fixture::records_factory(&[
            ("unitbalance.slk", "unitBalanceID\nhfoo\nhkni"),
            ("humanunitstrings.txt", "[hfoo]\nName=A\n[hkni]\nName=B\n"),
            (
                "unitui.slk",
                "unitUIID|campaign|inEditor|hiddenInEditor|special\nhkni|1|1|1|1",
            ),
        ]);

        let units = ["hfoo", "hkni"]
            .map(|identity_text| fixture::unit_factory(&records, identity_text));

        let results = units.map(|unit| {
            let UnitRecord {
                mode,
                editor_presence,
                editor_visibility,
                specialty,
                ..
            } = unit;
            UnitVisibility {
                mode,
                editor_presence,
                editor_visibility,
                specialty,
            }
        });
        let expectation = [
            UnitVisibility {
                mode: UnitMode::Melee,
                editor_presence: EditorPresence::Absence,
                editor_visibility: EditorVisibility::Visibility,
                specialty: UnitSpecialty::Standard,
            },
            UnitVisibility {
                mode: UnitMode::Campaign,
                editor_presence: EditorPresence::Presence,
                editor_visibility: EditorVisibility::Concealment,
                specialty: UnitSpecialty::Specialty,
            },
        ];
        assert_eq!(results, expectation);
    }

    #[test]
    fn the_text_of_a_unit_precedes_the_text_of_its_object() {
        let records = fixture::records_factory(&[
            ("unitbalance.slk", "unitBalanceID|level\nhfoo|2\nhkni|4"),
            (
                "humanunitstrings.txt",
                "[hfoo]\nName=A\nUbertip=\"Level <hfoo,level>|n\"\n[hkni]\nName=B\n",
            ),
            ("campaignunitstrings.txt", "[hkni]\nUbertip=Campaign\n"),
        ]);

        let ubertips: Vec<&[String]> = (&records)
            .into_iter()
            .map(|(_, record)| record.ubertips.as_slice())
            .collect();

        let expectation = [["Level 2"], ["Campaign"]];
        assert_eq!(ubertips, expectation);
    }
}
