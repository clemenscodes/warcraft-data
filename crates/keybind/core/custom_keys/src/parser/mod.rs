use crate::CustomKeys;
use alloc::collections::BTreeMap;
use keybind_core_binding::Binding;
use keybind_core_binding::section::{Section, SectionKind, SectionLine};
use keybind_core_catalog::Catalog;
use keybind_core_identity::ObjectIdentity;
use keybind_core_object::ObjectKind;

impl From<(&Catalog, &str)> for CustomKeys {
    fn from((catalog, text): (&Catalog, &str)) -> Self {
        let mut bindings = BTreeMap::new();
        let mut maybe_section = None;
        for line in text.lines() {
            match SectionLine::from(line) {
                SectionLine::Header { identity_text } => {
                    let former_section = maybe_section.take();
                    bindings.extend(former_section.map(compose_binding));
                    maybe_section = resolve_section(catalog, identity_text)
                        .filter(|(object_identity, _)| !bindings.contains_key(object_identity));
                }
                SectionLine::Field { section_field } => {
                    maybe_section = maybe_section.map(|(object_identity, section)| {
                        (object_identity, section.add_field(section_field))
                    });
                }
                SectionLine::Remark { .. } => {}
            }
        }
        bindings.extend(maybe_section.map(compose_binding));
        Self::from(bindings)
    }
}

fn compose_binding(
    (object_identity, section): (ObjectIdentity, Section<'_>),
) -> (ObjectIdentity, Binding) {
    (object_identity, Binding::from(&section))
}

fn resolve_section<'text>(
    catalog: &Catalog,
    identity_text: &str,
) -> Option<(ObjectIdentity, Section<'text>)> {
    let maybe_object = catalog
        .maybe_identity(identity_text)
        .and_then(|object_identity| {
            catalog
                .maybe_object(object_identity)
                .zip(Some(object_identity))
        });
    if let Some((object, object_identity)) = maybe_object {
        let section_kind = match object.kind() {
            ObjectKind::Command => SectionKind::Command,
            ObjectKind::Unit | ObjectKind::Ability | ObjectKind::Upgrade | ObjectKind::Item => {
                SectionKind::Ability
            }
        };
        return Some((object_identity, Section::from(section_kind)));
    }
    if let Some(system_hotkey) = catalog.maybe_system_hotkey(identity_text) {
        let class = system_hotkey.class();
        let section = Section::from(SectionKind::System { class });
        return Some((system_hotkey.section(), section));
    }
    catalog
        .maybe_talent_variant(identity_text)
        .map(|talent_variant| {
            let section = Section::from(SectionKind::Ability);
            (talent_variant.talent(), section)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::CustomKeys;
        use alloc::string::String;
        use alloc::string::ToString;
        use keybind_core_catalog::tests::fixture::catalog_factory;

        pub fn text_factory(text: &str) -> String {
            let catalog = catalog_factory();
            CustomKeys::from((&catalog, text)).to_string()
        }
    }

    #[test]
    fn the_catalog_decides_the_kind_and_the_case_of_a_section() {
        let texts = [
            "[HPAL]\nHotkey=T",
            "[cmdmove]\nHotkey=M",
            "[CTR1]\nHotkey=49",
        ];

        let texts = texts.map(fixture::text_factory);

        let expectation = [
            "[Hpal]\nHotkey=T\n\n",
            "[CmdMove]\nHotkey=M\n\n",
            "[Ctr1]\nHotkey=49\nCtrlGroupCommand=1\n\n",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn every_class_of_system_hotkeys_has_its_sections() {
        let texts = ["[itm1]", "[THer]", "[TRpl]", "[QSav]"];

        let texts = texts.map(fixture::text_factory);

        let expectation = [
            "[itm1]\nHotkey=0\nGameCommand=1\n\n",
            "[THer]\nHotkey=0\nObserverCommand=1\n\n",
            "[TRpl]\nHotkey=0\nReplayCommand=1\n\n",
            "[QSav]\nHotkey=0\nMenuCommand=1\n\n",
        ];
        assert_eq!(texts, expectation);
    }

    #[test]
    fn a_talent_has_the_section_of_an_ability() {
        let text = "[AHg1]\nHotkey=R\nButtonpos=3,2\n\n";

        let custom_keys = fixture::text_factory(text);

        assert_eq!(custom_keys, text);
    }

    #[test]
    fn an_unknown_section_is_ignored_with_its_fields() {
        let text = "Hotkey=T\n[AHhb]\nHotkey=Q\n[ZZZUnknown]\nHotkey=W\nTip=Cancel";

        let custom_keys = fixture::text_factory(text);

        assert_eq!(custom_keys, "[AHhb]\nHotkey=Q\n\n");
    }

    #[test]
    fn the_first_section_of_an_object_is_the_one_that_counts() {
        let text = "[AHhb]\nHotkey=Q\n\n[AHhb]\nHotkey=W\nTip=Cancel\n";

        let custom_keys = fixture::text_factory(text);

        assert_eq!(custom_keys, "[AHhb]\nHotkey=Q\n\n");
    }

    #[test]
    fn remarks_and_unknown_fields_are_ignored() {
        let text = "// This is a comment\n[AHhb]\nHotkey=Q\n; Also a comment\nUnknownField=something\n//inline comment\nButtonpos=0,0\n";

        let custom_keys = fixture::text_factory(text);

        assert_eq!(custom_keys, "[AHhb]\nHotkey=Q\nButtonpos=0,0\n\n");
    }

    #[test]
    fn a_field_with_a_text_that_does_not_parse_is_ignored() {
        let text = "[AHhb]\nHotkey=\nButtonpos=notanumber\nTip=Holy Light\n";

        let custom_keys = fixture::text_factory(text);

        assert_eq!(custom_keys, "[AHhb]\nTip=Holy Light\n\n");
    }
}
