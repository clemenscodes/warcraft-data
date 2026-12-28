mod baseline;
mod import;
mod mirror;
mod shop;

use crate::hotkey::UpgradeTiers;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
pub(crate) use baseline::AbilityPositions;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
pub use import::KeysImport;
use keybind_core_binding::Binding;
use keybind_core_catalog::Catalog;
use keybind_core_command_card::CatalogGrids;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::{AbilityIdentity, ButtonRole};
use keybind_core_identity::ObjectIdentity;
use keybind_core_slot::SlotIdentity;
use mirror::BindingMirrors;
pub(crate) use shop::ShopPositions;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct NormalForm {
    default_keys: CustomKeys,
    baseline: CustomKeys,
    off_slots: BTreeSet<ObjectIdentity>,
}

impl Layer for NormalForm {
    type Layer = DomainLayer;
}

impl ValueObject for NormalForm {}

impl NormalForm {
    pub fn baseline(&self) -> &CustomKeys {
        &self.baseline
    }

    pub fn normalize_keys(&self, catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
        let custom_keys = custom_keys.overlay_base(self.baseline.clone());
        let custom_keys = prune_abilities(catalog, custom_keys);
        let custom_keys = BindingMirrors.mirror_commands(custom_keys);
        let custom_keys = BindingMirrors.mirror_morphs(custom_keys);
        let custom_keys = self.align_off_buttons(custom_keys);
        let custom_keys = BindingMirrors.mirror_talents(catalog, custom_keys);
        restore_tiers(catalog, custom_keys)
    }

    pub fn import_text(&self, catalog: &Catalog, text: &str) -> KeysImport {
        let overlay = CustomKeys::from((catalog, text));
        let ability_count = overlay.ability_entries().count();
        let command_count = overlay.command_entries().count();
        let custom_keys = overlay.overlay_base(self.default_keys.clone());
        let custom_keys = self.normalize_keys(catalog, custom_keys);
        KeysImport::from((custom_keys, ability_count, command_count))
    }

    fn align_off_buttons(&self, custom_keys: CustomKeys) -> CustomKeys {
        let entries = custom_keys
            .ability_entries()
            .filter(|ability_entry| {
                let object_identity = ability_entry.ability_identity().object_identity();
                !self.off_slots.contains(&object_identity)
            })
            .filter_map(|ability_entry| {
                let ability_binding = ability_entry.ability_binding();
                let off_button = ability_binding.select_button(ButtonRole::OffButton);
                off_button.maybe_position()?;
                let on_button = ability_binding.select_button(ButtonRole::OnButton);
                let position = on_button.maybe_position()?;
                Some((ability_entry.ability_identity(), position))
            });
        let entries = Vec::from_iter(entries);
        entries
            .into_iter()
            .fold(custom_keys, |custom_keys, (ability_identity, position)| {
                custom_keys.change_ability(ability_identity, |ability_binding| {
                    ability_binding.change_button(ButtonRole::OffButton, |button| {
                        button.set_position(Some(position))
                    })
                })
            })
    }
}

impl From<(&Catalog, &CatalogGrids, CustomKeys)> for NormalForm {
    fn from((catalog, grids, default_keys): (&Catalog, &CatalogGrids, CustomKeys)) -> Self {
        let baseline = AbilityPositions.complete_keys(catalog, default_keys.clone());
        let baseline = ShopPositions.complete_keys(catalog, baseline);
        let slot_identities = grids
            .units()
            .iter()
            .flat_map(|unit_grids| unit_grids.command_grids())
            .flat_map(|command_grid| command_grid.slot_identities());
        let off_slots = slot_identities.filter_map(|slot_identity| match slot_identity {
            SlotIdentity::OffState { ability_identity } => Some(ability_identity.object_identity()),
            SlotIdentity::Ability { .. } | SlotIdentity::Command { .. } => None,
        });
        let off_slots = off_slots.collect();
        Self {
            default_keys,
            baseline,
            off_slots,
        }
    }
}

pub(crate) fn prune_abilities(catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
    let entries = custom_keys
        .into_iter()
        .filter(|(object_identity, binding)| {
            binding.maybe_ability_binding().is_none()
                || catalog.maybe_ability(*object_identity).is_none()
                || catalog.has_visible_icon(*object_identity)
        });
    CustomKeys::from_iter(entries)
}

fn restore_tiers(catalog: &Catalog, custom_keys: CustomKeys) -> CustomKeys {
    let entries = custom_keys.into_iter().map(|(object_identity, binding)| {
        let Binding::Ability { ability_binding } = binding else {
            return (object_identity, binding);
        };
        let ability_identity = AbilityIdentity::from(object_identity);
        let upgrade_tiers = UpgradeTiers::from((catalog, ability_identity));
        let ability_binding = [ButtonRole::OnButton, ButtonRole::ResearchButton]
            .into_iter()
            .fold(*ability_binding, |ability_binding, button_role| {
                ability_binding.change_button(button_role, |button| {
                    let hotkey = button.maybe_hotkey();
                    button.set_hotkey(hotkey.map(|hotkey| upgrade_tiers.restore_tiers(hotkey)))
                })
            });
        (object_identity, Binding::from(ability_binding))
    });
    CustomKeys::from_iter(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::position::tests::fixture::{coordinate_factory, custom_keys_factory};
    use helper::section_text;
    use keybind_core_catalog::tests::fixture::catalog_factory;
    use keybind_core_slot::CardContext;
    use keybind_core_slot::tests::fixture::{ability_factory, off_state_factory};

    mod fixture {
        use crate::normal_form::NormalForm;
        use crate::position::tests::fixture::custom_keys_factory;
        use keybind_core_catalog::tests::fixture::catalog_factory;
        use keybind_core_command_card::CatalogGrids;

        pub(super) fn normal_form_factory(text: &str) -> NormalForm {
            let catalog = catalog_factory();
            let grids = CatalogGrids::from(&catalog);
            NormalForm::from((&catalog, &grids, custom_keys_factory(text)))
        }
    }

    mod helper {
        use alloc::string::String;
        use alloc::string::ToString;
        use keybind_core_custom_keys::CustomKeys;
        use keybind_core_identity::ObjectIdentity;

        pub(super) fn section_text(custom_keys: &CustomKeys, text: &'static str) -> String {
            let binding = custom_keys.maybe_binding(ObjectIdentity::new(text));
            binding.map_or_else(String::new, ToString::to_string)
        }
    }

    #[test]
    fn the_baseline_completes_the_positions_of_every_visible_ability() {
        let normal_form = fixture::normal_form_factory("[AHds]\nButtonpos=0,1\n");

        let baseline = normal_form.baseline();

        let texts = ["AHds", "Amic", "AHhb", "ANic", "Aatp", "Abds"]
            .map(|text| section_text(baseline, text));
        let expectation = [
            "Buttonpos=0,1\nUnbuttonpos=1,2\nResearchbuttonpos=1,0\n",
            "Buttonpos=1,2\nUnbuttonpos=2,2\n",
            "Buttonpos=0,2\nResearchbuttonpos=0,0\n",
            "Researchbuttonpos=2,0\n",
            "Buttonpos=0,0\nUnbuttonpos=0,0\n",
            "",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn the_merchandise_of_a_shop_fills_the_empty_cells() {
        let normal_form = fixture::normal_form_factory(
            "[ngsp]\nButtonpos=1,0\n[nftb]\nButtonpos=0,0\n",
        );

        let texts = ["ngsp", "nzep", "ngir", "nftb", "nfsp", "ngrk", "nogm"]
            .map(|text| section_text(normal_form.baseline(), text));

        let expectation = [
            "Buttonpos=1,0\n",
            "Buttonpos=0,0\n",
            "Buttonpos=2,0\n",
            "Buttonpos=0,0\n",
            "Buttonpos=1,0\n",
            "Buttonpos=2,0\n",
            "Buttonpos=3,0\n",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn a_file_replaces_the_values_of_the_baseline() {
        let normal_form = fixture::normal_form_factory("[AHhb]\nHotkey=T\nTip=Holy Light\n");
        let custom_keys = custom_keys_factory("[AHhb]\nHotkey=Z\n");

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let expectation = "Hotkey=Z\nButtonpos=0,2\nResearchbuttonpos=0,0\nTip=Holy Light\n";
        assert_eq!(section_text(&custom_keys, "AHhb"), expectation);
    }

    #[test]
    fn an_ability_without_a_visible_button_is_no_part_of_the_normal_form() {
        let normal_form = fixture::normal_form_factory("[Aneu]\nHotkey=Q\n[Anei]\nHotkey=U\n");
        let custom_keys = custom_keys_factory("[Aall]\nHotkey=Q\nButtonpos=0,0\n");

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let bindings = ["Aall", "Aneu", "Anei"].map(|text| {
            custom_keys
                .maybe_binding(ObjectIdentity::new(text))
                .is_some()
        });
        assert_eq!(bindings, [false, false, true]);
    }

    #[test]
    fn a_command_of_construction_changes_the_ability_of_its_race() {
        let normal_form = fixture::normal_form_factory("");
        let custom_keys = custom_keys_factory(
            "[CmdBuildHuman]\nHotkey=Q\nButtonpos=3,1\n[CmdBuildOrc]\nButtonpos=2,1\n[CmdBuildUndead]\nTip=Build\n",
        );

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let texts = ["AHbu", "AObu", "AUbu", "AEbu"].map(|text| section_text(&custom_keys, text));
        let expectation = [
            "Hotkey=Q\nButtonpos=3,1\nResearchbuttonpos=0,2\n",
            "Buttonpos=2,1\nResearchbuttonpos=0,2\n",
            "Buttonpos=0,2\nResearchbuttonpos=0,2\n",
            "Buttonpos=0,2\nResearchbuttonpos=0,2\n",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn a_morph_ability_changes_the_section_of_its_unit() {
        let normal_form = fixture::normal_form_factory("");
        let custom_keys = custom_keys_factory(
            "[Aave]\nHotkey=R\nButtonpos=2,1\n[ubsp]\nHotkey=T\nButtonpos=0,0\n",
        );

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        assert_eq!(
            section_text(&custom_keys, "ubsp"),
            "Hotkey=R\nButtonpos=2,1\n"
        );
    }

    #[test]
    fn a_morph_ability_as_a_foreign_kind_of_section_changes_no_unit() {
        let custom_keys = CustomKeys::default()
            .change_command(ObjectIdentity::new("Aave"), |binding| binding);

        let mirror = BindingMirrors.mirror_morphs(custom_keys.clone());

        assert_eq!(mirror, custom_keys);
    }

    #[test]
    fn an_off_state_without_a_cell_of_its_own_follows_its_ability() {
        let normal_form = fixture::normal_form_factory("");
        let custom_keys = custom_keys_factory(
            "[ACf2]\nButtonpos=2,2\nUnbuttonpos=1,2\n[Abur]\nButtonpos=2,2\nUnbuttonpos=0,1\n",
        );

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let positions = ["ACf2", "Abur"].map(|text| {
            custom_keys.maybe_position(off_state_factory(text), CardContext::CommandCard)
        });
        let expectation = ["2,2", "0,1"].map(|text| Some(coordinate_factory(text)));
        assert_eq!(positions, expectation);
    }

    #[test]
    fn an_off_state_of_an_ability_without_a_position_remains_in_its_cell() {
        let normal_form = fixture::normal_form_factory("");
        let custom_keys = custom_keys_factory("[ANic]\nUnbuttonpos=1,1\n");

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let expectation = "Unbuttonpos=1,1\nResearchbuttonpos=2,0\n";
        assert_eq!(section_text(&custom_keys, "ANic"), expectation);
    }

    #[test]
    fn a_talent_takes_every_button_of_its_base() {
        let normal_form = fixture::normal_form_factory("");
        let custom_keys = custom_keys_factory(
            "\
[AHgr]
Hotkey=X
Buttonpos=1,2
Researchhotkey=W
Researchbuttonpos=1,0

[AHg1]
Hotkey=R
Buttonpos=3,2
Tip=Talent
",
        );

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let expectation = "Hotkey=X\nButtonpos=1,2\nResearchhotkey=W\nResearchbuttonpos=1,0\nTip=Talent\n";
        assert_eq!(section_text(&custom_keys, "AHg1"), expectation);
    }

    #[test]
    fn a_talent_without_a_section_of_its_base_remains() {
        let custom_keys = custom_keys_factory("[AHg1]\nHotkey=R\n");

        let mirror = BindingMirrors.mirror_talents(&catalog_factory(), custom_keys.clone());

        assert_eq!(mirror, custom_keys);
    }

    #[test]
    fn an_upgrade_has_a_token_for_every_tier() {
        let normal_form = fixture::normal_form_factory(
            "[Rhme]\nHotkey=S,S,S\n[Rhar]\nHotkey=A,B,C\n",
        );
        let custom_keys = custom_keys_factory("[Rhme]\nHotkey=Q\nButtonpos=0,0\n");

        let custom_keys = normal_form.normalize_keys(&catalog_factory(), custom_keys);

        let texts = ["Rhme", "Rhar"].map(|text| section_text(&custom_keys, text));
        assert_eq!(texts, ["Hotkey=Q,Q,Q\nButtonpos=0,0\n", "Hotkey=A,B,C\n"]);
    }

    #[test]
    fn the_normal_form_of_a_normal_form_is_equal() {
        let catalog = catalog_factory();
        let normal_form = fixture::normal_form_factory("[CmdStop]\nHotkey=S\n");
        let custom_keys = custom_keys_factory("[CmdBuildHuman]\nHotkey=Q\nButtonpos=3,1\n");
        let custom_keys = normal_form.normalize_keys(&catalog, custom_keys);

        let mirror = normal_form.normalize_keys(&catalog, custom_keys.clone());

        assert_eq!(mirror, custom_keys);
    }

    #[test]
    fn an_import_contains_the_system_hotkeys_of_its_text() {
        let catalog = catalog_factory();
        let normal_form = fixture::normal_form_factory("[Ctr1]\nCtrlGroupCommand=1,1\nHotkey=49\n");
        let text = "[Ctr1]\nCtrlGroupCommand=1,1\nHotkey=186\n\n[itm1]\nGameCommand=1,1\nHotkey=222\n\n";
        let source_keys = custom_keys_factory(text);
        let object_identities = ["Ctr1", "itm1"].map(ObjectIdentity::new);

        let keys_import = normal_form.import_text(&catalog, text);

        for object_identity in object_identities {
            let system_binding = keys_import
                .custom_keys()
                .maybe_system_binding(object_identity);
            assert!(system_binding.is_some());
            assert_eq!(
                system_binding,
                source_keys.maybe_system_binding(object_identity)
            );
        }
    }

    #[test]
    fn an_import_counts_the_sections_of_its_text() {
        let normal_form = fixture::normal_form_factory("[CmdMove]\nHotkey=M\n");
        let text = "[AHhb]\nHotkey=Z\n[AHds]\nHotkey=X\n[CmdStop]\nHotkey=S\n[itm1]\nHotkey=9\n";

        let keys_import = normal_form.import_text(&catalog_factory(), text);

        let custom_keys = keys_import.custom_keys();
        let position = custom_keys
            .maybe_position(ability_factory("AHhb"), CardContext::CommandCard);
        assert_eq!(keys_import.ability_count(), 2);
        assert_eq!(keys_import.command_count(), 1);
        assert_eq!(position, Some(coordinate_factory("0,2")));
        assert_eq!(section_text(custom_keys, "CmdMove"), "Hotkey=M\n");
    }
}
