mod level;
mod mark;
mod off_state;
mod query;
mod replacement;
mod state;

use crate::catalog::Catalog;
use crate::coordinate::Coordinate;
use crate::custom_keys::binding::CommandBinding;
use crate::custom_keys::binding::{AbilityBinding, ButtonBinding};
use crate::hotkey::{AbilityIdentity, ButtonRole, Hotkey, HotkeyToken};
use crate::identity::ObjectIdentity;
use crate::layout::GridLayout;
use crate::slot::SlotDisplay;
use crate::slot::icon::IconPath;
use crate::slot::{CardContext, SlotIdentity};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_ability::{AbilityClass, AbilityDefinition};
use keybind_core_object::Object;
use keybind_core_text::color_code::ColorlessText;
pub use level::LevelDetail;
pub use mark::DetailMark;
pub use off_state::OffStateDetail;
pub use query::SlotDetailQuery;
pub use replacement::ReplacementDetail;
use state::StateDisplay;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotDetail {
    slot_identity: SlotIdentity,
    slot_display: SlotDisplay,
    hotkey_token: Option<HotkeyToken>,
    research_token: Option<HotkeyToken>,
    position: Option<Coordinate>,
    research_position: Option<Coordinate>,
    tip: Option<String>,
    research_tip: Option<String>,
    ubertip: Option<String>,
    research_ubertip: Option<String>,
    off_state: Option<OffStateDetail>,
    levels: LevelDetail,
    replacement: Option<ReplacementDetail>,
    marks: BTreeSet<DetailMark>,
}

impl Layer for SlotDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for SlotDetail {}

impl From<(SlotIdentity, SlotDisplay)> for SlotDetail {
    fn from((slot_identity, slot_display): (SlotIdentity, SlotDisplay)) -> Self {
        Self {
            slot_identity,
            slot_display,
            hotkey_token: None,
            research_token: None,
            position: None,
            research_position: None,
            tip: None,
            research_tip: None,
            ubertip: None,
            research_ubertip: None,
            off_state: None,
            levels: LevelDetail::default(),
            replacement: None,
            marks: BTreeSet::new(),
        }
    }
}

impl From<(&Catalog, SlotDetailQuery<'_>)> for SlotDetail {
    fn from((catalog, detail_query): (&Catalog, SlotDetailQuery<'_>)) -> Self {
        let slot_identity = detail_query.slot_identity();
        let custom_keys = detail_query.custom_keys();
        let slot_display = SlotDisplay::from((catalog, custom_keys, slot_identity));
        let base = Self {
            position: custom_keys.maybe_position(slot_identity, CardContext::CommandCard),
            ..Self::from((slot_identity, slot_display))
        };
        match slot_identity {
            SlotIdentity::Ability { ability_identity } => {
                base.complete_ability(catalog, &detail_query, ability_identity)
            }
            SlotIdentity::OffState { ability_identity } => {
                let ability_binding = custom_keys.maybe_ability_binding(ability_identity);
                Self {
                    hotkey_token: maybe_token(ability_binding, ButtonRole::OffButton),
                    ..base.display_off_state(catalog)
                }
            }
            SlotIdentity::Command { command_identity } => {
                let command_binding = custom_keys.maybe_command_binding(command_identity);
                base.complete_command(catalog, command_binding)
            }
        }
    }
}

impl SlotDetail {
    pub fn slot_identity(&self) -> SlotIdentity {
        self.slot_identity
    }

    pub fn object_identity(&self) -> ObjectIdentity {
        self.slot_identity.object_identity()
    }

    pub fn name(&self) -> &str {
        self.slot_display.name()
    }

    pub fn maybe_icon(&self) -> Option<&IconPath> {
        self.slot_display.maybe_icon()
    }

    pub fn maybe_hotkey_token(&self) -> Option<HotkeyToken> {
        self.hotkey_token
    }

    pub fn maybe_research_token(&self) -> Option<HotkeyToken> {
        self.research_token
    }

    pub fn maybe_position(&self) -> Option<Coordinate> {
        self.position
    }

    pub fn maybe_research_position(&self) -> Option<Coordinate> {
        self.research_position
    }

    pub fn maybe_effective_token(&self, grid_layout: &GridLayout) -> Option<HotkeyToken> {
        let layout_token = maybe_layout_token(grid_layout, self.position);
        self.hotkey_token.or(layout_token)
    }

    pub fn maybe_effective_research_token(&self, grid_layout: &GridLayout) -> Option<HotkeyToken> {
        let position = self.research_position.or(self.position);
        let layout_token = maybe_layout_token(grid_layout, position);
        self.research_token.or(layout_token)
    }

    pub fn maybe_tip(&self) -> Option<&str> {
        self.tip.as_deref()
    }

    pub fn maybe_research_tip(&self) -> Option<&str> {
        self.research_tip.as_deref()
    }

    pub fn maybe_ubertip(&self) -> Option<&str> {
        self.ubertip.as_deref()
    }

    pub fn maybe_research_ubertip(&self) -> Option<&str> {
        self.research_ubertip.as_deref()
    }

    pub fn maybe_off_state(&self) -> Option<&OffStateDetail> {
        self.off_state.as_ref()
    }

    pub fn levels(&self) -> &LevelDetail {
        &self.levels
    }

    pub fn maybe_replacement(&self) -> Option<&ReplacementDetail> {
        self.replacement.as_ref()
    }

    pub fn has_mark(&self, detail_mark: DetailMark) -> bool {
        self.marks.contains(&detail_mark)
    }

    pub fn has_command(&self) -> bool {
        matches!(self.slot_identity, SlotIdentity::Command { .. })
    }

    pub fn has_off_slot(&self) -> bool {
        matches!(self.slot_identity, SlotIdentity::OffState { .. })
    }

    fn complete_ability(
        self,
        catalog: &Catalog,
        detail_query: &SlotDetailQuery<'_>,
        ability_identity: AbilityIdentity,
    ) -> Self {
        let custom_keys = detail_query.custom_keys();
        let ability_binding = custom_keys.maybe_ability_binding(ability_identity);
        let on_button = maybe_button(ability_binding, ButtonRole::OnButton);
        let research_button = maybe_button(ability_binding, ButtonRole::ResearchButton);
        let on_hotkey = on_button.and_then(|button| button.maybe_hotkey());
        let research_hotkey = research_button.and_then(|button| button.maybe_hotkey());
        let hotkey = on_hotkey.or(research_hotkey);
        let tip = on_button.and_then(|button| button.maybe_tip());
        let research_tip = research_button.and_then(|button| button.maybe_tip());
        let object = catalog.maybe_object(ability_identity.object_identity());
        let definition = catalog.maybe_ability(ability_identity.object_identity());
        let research_ubertip = definition.and_then(AbilityDefinition::maybe_research_ubertip);
        let replacement_unit = detail_query.maybe_replacement_unit();
        let detail = Self {
            hotkey_token: hotkey.as_ref().and_then(Hotkey::maybe_first_token),
            research_token: maybe_token(ability_binding, ButtonRole::ResearchButton),
            research_position: research_button.and_then(|button| button.maybe_position()),
            tip: tip.map(strip_color_codes),
            research_tip: research_tip.map(strip_color_codes),
            ubertip: object
                .and_then(Object::maybe_ubertip)
                .map(strip_color_codes),
            research_ubertip: research_ubertip.map(strip_color_codes),
            levels: object.map(LevelDetail::from).unwrap_or_default(),
            replacement: replacement_unit
                .map(|unit| ReplacementDetail::from((catalog, custom_keys, unit))),
            marks: resolve_marks(catalog, detail_query, definition),
            ..self
        };
        match StateDisplay::from((catalog, detail_query, ability_identity)) {
            StateDisplay::OnState => detail,
            StateDisplay::OffState => {
                let off_slot = SlotIdentity::OffState { ability_identity };
                let slot_display = SlotDisplay::from((catalog, custom_keys, off_slot));
                let off_detail = Self {
                    slot_display,
                    ..detail
                };
                off_detail.display_off_state(catalog)
            }
            StateDisplay::BothStates => {
                let text = object.map(Object::text);
                let off_tip = text.and_then(|text| text.maybe_off_tip());
                let off_ubertip = text.and_then(|text| text.maybe_off_ubertip());
                let off_state = OffStateDetail::from((
                    off_tip.map(strip_color_codes),
                    off_ubertip.map(strip_color_codes),
                    maybe_token(ability_binding, ButtonRole::OffButton),
                ));
                Self {
                    off_state: Some(off_state),
                    ..detail
                }
            }
        }
    }

    fn display_off_state(self, catalog: &Catalog) -> Self {
        let text = catalog
            .maybe_object(self.object_identity())
            .map(Object::text);
        let off_tip = text.and_then(|text| text.maybe_off_tip());
        let off_ubertip = text.and_then(|text| text.maybe_off_ubertip());
        let slot_display = match off_tip {
            Some(off_tip) => self.slot_display.set_name(strip_color_codes(off_tip)),
            None => self.slot_display,
        };
        Self {
            slot_display,
            ubertip: off_ubertip.map(strip_color_codes),
            ..self
        }
    }

    fn complete_command(
        self,
        catalog: &Catalog,
        command_binding: Option<CommandBinding<'_>>,
    ) -> Self {
        let object = catalog.maybe_object(self.object_identity());
        let file_tip = command_binding.and_then(|command_binding| command_binding.maybe_tip());
        let tip = object.and_then(Object::maybe_tip).or(file_tip);
        let hotkey = command_binding.and_then(|command_binding| command_binding.maybe_hotkey());
        Self {
            hotkey_token: hotkey.as_ref().and_then(Hotkey::maybe_first_token),
            tip: tip.map(strip_color_codes),
            ubertip: object
                .and_then(Object::maybe_ubertip)
                .map(strip_color_codes),
            ..self
        }
    }
}

fn resolve_marks(
    catalog: &Catalog,
    detail_query: &SlotDetailQuery<'_>,
    definition: Option<&AbilityDefinition>,
) -> BTreeSet<DetailMark> {
    let object_identity = detail_query.slot_identity().object_identity();
    let has_passive_icon = catalog.has_passive_icon(object_identity);
    let has_single_level = definition.is_some_and(|definition| {
        definition.maximum_level() == 1 && definition.class() != AbilityClass::Ultimate
    });
    let has_information_purpose = detail_query.grid_role().is_research() && has_single_level;
    let marks = [
        has_passive_icon.then_some(DetailMark::PassiveIcon),
        has_information_purpose.then_some(DetailMark::InformationPurpose),
    ];
    marks.into_iter().flatten().collect()
}

fn maybe_button(
    ability_binding: Option<AbilityBinding<'_>>,
    button_role: ButtonRole,
) -> Option<ButtonBinding<'_>> {
    ability_binding.map(|ability_binding| ability_binding.select_button(button_role))
}

fn maybe_token(
    ability_binding: Option<AbilityBinding<'_>>,
    button_role: ButtonRole,
) -> Option<HotkeyToken> {
    let button = maybe_button(ability_binding, button_role);
    let hotkey = button.and_then(|button| button.maybe_hotkey());
    hotkey.as_ref().and_then(Hotkey::maybe_first_token)
}

fn maybe_layout_token(
    grid_layout: &GridLayout,
    position: Option<Coordinate>,
) -> Option<HotkeyToken> {
    position.map(|coordinate| HotkeyToken::from(grid_layout.letter(coordinate)))
}

fn strip_color_codes(text: &str) -> String {
    ColorlessText::from(text).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::command_card::GridRole;
    use crate::custom_keys::CustomKeys;
    use crate::grid::query::tests::fixture::token_factory;
    use crate::grid::query::tests::fixture::{coordinate_factory, custom_keys_factory};
    use crate::slot::identity::tests::fixture::{
        ability_factory, command_factory, off_state_factory,
    };

    mod fixture {
        use super::*;

        pub(super) fn detail_factory(text: &str, slot_identity: SlotIdentity) -> SlotDetail {
            let catalog = catalog_factory();
            let custom_keys = custom_keys_factory(text);
            let detail_query = SlotDetailQuery::from((&custom_keys, slot_identity));
            SlotDetail::from((&catalog, detail_query))
        }

        pub(super) fn unit_detail_factory(
            slot_identity: SlotIdentity,
            host_unit: &'static str,
        ) -> SlotDetail {
            let catalog = catalog_factory();
            let custom_keys = CustomKeys::default();
            let detail_query = SlotDetailQuery::from((&custom_keys, slot_identity))
                .set_host_unit(Some(ObjectIdentity::new(host_unit)));
            SlotDetail::from((&catalog, detail_query))
        }
    }

    #[test]
    fn the_hotkey_of_an_ability_precedes_the_letter_of_the_layout() {
        let grid_layout = GridLayout::default();
        let text = "[AHhb]\nHotkey=R\nButtonpos=0,0\nResearchhotkey=T\n";

        let detail = fixture::detail_factory(text, ability_factory("AHhb"));

        assert_eq!(
            detail.maybe_effective_token(&grid_layout),
            Some(token_factory('R'))
        );
        assert_eq!(
            detail.maybe_effective_research_token(&grid_layout),
            Some(token_factory('T'))
        );
    }

    #[test]
    fn an_ability_without_a_hotkey_has_the_letter_of_its_position() {
        let grid_layout = GridLayout::default();
        let texts = [
            "[AHhb]\nButtonpos=0,0\n",
            "[AHhb]\nButtonpos=0,0\nResearchbuttonpos=1,0\n",
        ];

        let details = texts.map(|text| fixture::detail_factory(text, ability_factory("AHhb")));

        let tokens = details
            .each_ref()
            .map(|detail| detail.maybe_effective_token(&grid_layout));
        let research_tokens = details
            .each_ref()
            .map(|detail| detail.maybe_effective_research_token(&grid_layout));
        assert_eq!(tokens, [Some(token_factory('Q')); 2]);
        assert_eq!(
            research_tokens,
            [Some(token_factory('Q')), Some(token_factory('W'))]
        );
    }

    #[test]
    fn a_slot_without_a_hotkey_and_a_position_has_no_token() {
        let grid_layout = GridLayout::default();

        let detail = fixture::detail_factory("", ability_factory("AHhb"));

        assert_eq!(detail.maybe_effective_token(&grid_layout), None);
        assert_eq!(detail.maybe_effective_research_token(&grid_layout), None);
    }

    #[test]
    fn an_ability_has_the_texts_of_the_file_and_of_the_catalog() {
        let text = "[AHhb]\nResearchhotkey=T\nButtonpos=0,2\nResearchbuttonpos=0,0\n\
            Tip=Holy (|cffffcc00T|r)\nResearchtip=Learn |cffffcc00Holy|r\n";

        let detail = fixture::detail_factory(text, ability_factory("AHhb"));

        let catalog = catalog_factory();
        let object = catalog.maybe_object(detail.object_identity()).unwrap();
        let definition = catalog.maybe_ability(detail.object_identity()).unwrap();
        let ubertip = object.maybe_ubertip().map(strip_color_codes);
        let research_ubertip = definition.maybe_research_ubertip().map(strip_color_codes);
        assert_eq!(detail.name(), "Holy Light");
        assert_eq!(detail.slot_identity(), ability_factory("AHhb"));
        assert_eq!(detail.maybe_hotkey_token(), Some(token_factory('T')));
        assert_eq!(detail.maybe_research_token(), Some(token_factory('T')));
        assert_eq!(detail.maybe_position(), Some(coordinate_factory("0,2")));
        assert_eq!(
            detail.maybe_research_position(),
            Some(coordinate_factory("0,0"))
        );
        assert_eq!(detail.maybe_tip(), Some("Holy (T)"));
        assert_eq!(detail.maybe_research_tip(), Some("Learn Holy"));
        assert_eq!(detail.maybe_ubertip(), ubertip.as_deref());
        assert_eq!(detail.maybe_research_ubertip(), research_ubertip.as_deref());
        assert_eq!(detail.levels().names(), object.names());
        assert_eq!(
            detail.levels().ubertips().len(),
            object.text().ubertip_levels().len()
        );
        assert_eq!(detail.levels().icon_count(), object.icons().len());
        assert_eq!(detail.maybe_off_state(), None);
        assert!(!detail.has_command());
        assert!(!detail.has_off_slot());
    }

    #[test]
    fn a_toggle_contains_the_detail_of_its_off_state() {
        let text = "[Adef]\nHotkey=D\nUnhotkey=X\n";

        let detail = fixture::detail_factory(text, ability_factory("Adef"));

        let off_state = detail.maybe_off_state().unwrap();
        assert_eq!(detail.name(), "Defend");
        assert_eq!(off_state.maybe_name(), Some("Stop Defend"));
        assert_eq!(off_state.maybe_hotkey_token(), Some(token_factory('X')));
        assert!(
            off_state
                .maybe_ubertip()
                .is_some_and(|ubertip| ubertip.starts_with("Deactivate"))
        );
    }

    #[test]
    fn an_ability_of_a_host_in_the_alternate_state_displays_its_off_state() {
        let slot_identity = ability_factory("Amil");

        let detail = fixture::unit_detail_factory(slot_identity, "hmil");

        let path = String::from("commandbuttons/btnbacktowork.blp");
        assert_eq!(detail.name(), "Back to Work");
        assert_eq!(detail.maybe_icon(), Some(&IconPath::CatalogIcon { path }));
        assert_eq!(detail.maybe_ubertip(), None);
        assert_eq!(detail.maybe_off_state(), None);
        assert!(!detail.has_off_slot());
    }

    #[test]
    fn an_off_state_has_its_own_hotkey_and_the_name_of_the_ability_without_one() {
        let text = "[Adef]\nHotkey=D\nUnhotkey=X\nButtonpos=0,2\nUnbuttonpos=1,2\n[AHhb]\nTip=T\n";

        let details = ["Adef", "AHhb"]
            .map(|ability| fixture::detail_factory(text, off_state_factory(ability)));

        let names = details.each_ref().map(SlotDetail::name);
        assert_eq!(names, ["Stop Defend", "Holy Light"]);
        assert_eq!(details[0].maybe_hotkey_token(), Some(token_factory('X')));
        assert_eq!(details[0].maybe_position(), Some(coordinate_factory("1,2")));
        assert_eq!(details[0].maybe_tip(), None);
        assert_eq!(details[1].maybe_hotkey_token(), None);
        assert!(details[0].has_off_slot());
    }

    #[test]
    fn a_command_has_the_tip_of_the_catalog_and_else_of_the_file() {
        let catalog = catalog_factory();
        let slot_identities = [command_factory("CmdStop"), command_factory("CmdUnknown")];
        let tip = String::from("|cffffcc00Rest|r");
        let custom_keys = custom_keys_factory("[CmdStop]\nHotkey=S\nTip=Halt\n");
        let core_keys = keybind_core_custom_keys::CustomKeys::from(custom_keys);
        let command_identity = slot_identities[1].object_identity();
        let custom_keys = CustomKeys::from(
            core_keys.change_command(command_identity.into(), |command_binding| {
                command_binding.set_tip(Some(tip))
            }),
        );

        let details = slot_identities.map(|slot_identity| {
            let detail_query = SlotDetailQuery::from((&custom_keys, slot_identity));
            SlotDetail::from((&catalog, detail_query))
        });

        let tips = details.each_ref().map(SlotDetail::maybe_tip);
        assert_eq!(tips, [Some("Stop"), Some("Rest")]);
        assert_eq!(details[0].name(), "Halt");
        assert_eq!(details[0].maybe_hotkey_token(), Some(token_factory('S')));
        assert!(details[0].has_command());
    }

    #[test]
    fn an_ability_with_a_single_level_informs_in_the_research_menu_alone() {
        let catalog = catalog_factory();
        let custom_keys = CustomKeys::default();
        let detail_queries = ["Ault", "AHad", "AHre"].map(|ability| {
            SlotDetailQuery::from((&custom_keys, ability_factory(ability)))
                .set_grid_role(GridRole::HeroSkillTree)
        });
        let card_query = SlotDetailQuery::from((&custom_keys, ability_factory("Ault")));

        let details = detail_queries.map(|detail_query| SlotDetail::from((&catalog, detail_query)));

        let card_detail = SlotDetail::from((&catalog, card_query));
        let marks = details
            .each_ref()
            .map(|detail| detail.has_mark(DetailMark::InformationPurpose));
        assert_eq!(marks, [true, false, false]);
        assert!(!card_detail.has_mark(DetailMark::InformationPurpose));
        assert!(details[1].has_mark(DetailMark::PassiveIcon));
        assert!(!details[2].has_mark(DetailMark::PassiveIcon));
    }

    #[test]
    fn a_trained_unit_contains_the_unit_that_replaces_it() {
        let catalog = catalog_factory();
        let custom_keys = custom_keys_factory("[hrtt]\nHotkey=E\n");
        let replacement_unit = ObjectIdentity::new("hrtt");
        let detail_query = SlotDetailQuery::from((&custom_keys, ability_factory("hmtt")))
            .set_replacement_unit(Some(replacement_unit));

        let detail = SlotDetail::from((&catalog, detail_query));

        let replacement = detail.maybe_replacement().unwrap();
        assert_eq!(replacement.unit(), replacement_unit);
        assert_eq!(replacement.maybe_name(), Some("Siege Engine"));
        assert_eq!(replacement.maybe_hotkey_token(), Some(token_factory('E')));
    }
}
