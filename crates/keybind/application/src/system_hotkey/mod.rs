mod class;
mod conflict;
mod context;
mod effective_hotkey;
mod hotkey;
mod modifier;
mod query;
mod view;

use crate::catalog::Catalog;
use crate::identity::ObjectIdentity;
pub use class::SystemHotkeyClass;
pub use conflict::KeyConflicts;
pub use context::HotkeyContext;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
pub use effective_hotkey::EffectiveHotkey;
pub use hotkey::SystemHotkey;
pub use modifier::HotkeyModifier;
pub use query::SystemHotkeyQuery;
use std::collections::BTreeMap;
pub use view::SystemHotkeyView;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SystemHotkeyOverview {
    views: BTreeMap<ObjectIdentity, SystemHotkeyView>,
}

impl Layer for SystemHotkeyOverview {
    type Layer = ApplicationLayer;
}

impl ReadModel for SystemHotkeyOverview {}

impl From<(&Catalog, SystemHotkeyQuery<'_>)> for SystemHotkeyOverview {
    fn from((catalog, hotkey_query): (&Catalog, SystemHotkeyQuery<'_>)) -> Self {
        let custom_keys = hotkey_query.custom_keys();
        let views = catalog.system_hotkeys().iter().map(|system_hotkey| {
            let view = SystemHotkeyView::from((system_hotkey, custom_keys));
            (view.section(), view)
        });
        Self {
            views: views.collect(),
        }
    }
}

impl SystemHotkeyOverview {
    pub fn maybe_view(&self, section: ObjectIdentity) -> Option<&SystemHotkeyView> {
        self.views.get(&section)
    }

    pub fn list_collisions(
        &self,
        section: ObjectIdentity,
        effective_hotkey: EffectiveHotkey,
    ) -> impl Iterator<Item = &SystemHotkeyView> {
        self.select_neighbors(section)
            .filter(move |view| view.effective_hotkey() == effective_hotkey)
    }

    pub fn resolve_conflicts(
        &self,
        section: ObjectIdentity,
        modifier: HotkeyModifier,
    ) -> KeyConflicts {
        self.select_neighbors(section)
            .filter(|view| view.effective_hotkey().modifier() == modifier)
            .map(|view| {
                let key_code = view.effective_hotkey().key_code();
                (key_code, String::from(view.comment()))
            })
            .collect()
    }

    fn select_neighbors(&self, section: ObjectIdentity) -> impl Iterator<Item = &SystemHotkeyView> {
        let view = self.maybe_view(section);
        let context = view.map(SystemHotkeyView::context).unwrap_or_default();
        self.views
            .values()
            .filter(move |view| view.section() != section && context.overlaps(view.context()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom_keys::CustomKeys;
    use crate::game::record::GameRecord;
    use crate::game::record::system_hotkey::SystemHotkeyRecord;
    use crate::key::KeyCode;

    mod fixture {
        use super::*;

        pub(super) fn overview_factory() -> SystemHotkeyOverview {
            let system_hotkeys = [
                ("itm1", "Item 1", HotkeyModifier::Absence),
                ("itm2", "Item 2", HotkeyModifier::Absence),
                ("itm3", "Item 3", HotkeyModifier::Control),
                ("TMap", "Observer Map", HotkeyModifier::Absence),
                ("Chat", "Chat", HotkeyModifier::Absence),
            ]
            .map(|(section, comment, default_modifier)| SystemHotkeyRecord {
                section: ObjectIdentity::new(section),
                comment: String::from(comment),
                default_key_code: u32::from(KeyCode::EscapeKey),
                default_modifier,
                class: SystemHotkeyClass::Game,
            });
            let catalog = Catalog::from(GameRecord {
                system_hotkeys: system_hotkeys.to_vec(),
                ..GameRecord::default()
            });
            let custom_keys = CustomKeys::default();
            SystemHotkeyOverview::from((&catalog, SystemHotkeyQuery::from(&custom_keys)))
        }
    }

    #[test]
    fn an_overview_contains_the_effective_hotkey_of_every_section() {
        let overview = fixture::overview_factory();

        let view = overview.maybe_view(ObjectIdentity::new("itm3"));

        let effective_hotkey = EffectiveHotkey::from((KeyCode::EscapeKey, HotkeyModifier::Control));
        let view = view.unwrap();
        assert_eq!(view.comment(), "Item 3");
        assert_eq!(view.effective_hotkey(), effective_hotkey);
        assert_eq!(overview.maybe_view(ObjectIdentity::new("AHhb")), None);
    }

    #[test]
    fn a_section_collides_where_the_hotkey_and_the_context_are_the_same() {
        let overview = fixture::overview_factory();
        let effective_hotkey = EffectiveHotkey::from((KeyCode::EscapeKey, HotkeyModifier::Absence));

        let collisions = overview.list_collisions(ObjectIdentity::new("itm1"), effective_hotkey);

        let sections: Vec<&str> = collisions.map(|view| view.section().text()).collect();
        assert_eq!(sections, ["Chat", "itm2"]);
    }

    #[test]
    fn an_unknown_section_collides_in_every_context() {
        let overview = fixture::overview_factory();
        let section = ObjectIdentity::new("none");

        let conflicts = overview.resolve_conflicts(section, HotkeyModifier::Absence);

        assert_eq!(
            conflicts.comments(KeyCode::EscapeKey),
            ["Chat", "Item 1", "Item 2", "Observer Map"]
        );
        let key_conflicts = overview
            .resolve_conflicts(ObjectIdentity::new("itm3"), HotkeyModifier::Control);
        assert_eq!(key_conflicts, KeyConflicts::default());
        assert!(key_conflicts.comments(KeyCode::EscapeKey).is_empty());
    }
}
