use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const TEXTURE_PREFIX: &str = "replaceabletextures/";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct IconPath {
    text: String,
}

impl Layer for IconPath {
    type Layer = DomainLayer;
}

impl ValueObject for IconPath {}

impl IconPath {
    pub(crate) fn maybe_text(self) -> Option<String> {
        let Self { text } = self;
        Some(text).filter(|text| !text.is_empty())
    }
}

impl From<&str> for IconPath {
    fn from(path_text: &str) -> Self {
        let lowercase_text = path_text.to_lowercase();
        let text = match lowercase_text.strip_prefix(TEXTURE_PREFIX) {
            Some(icon_text) => String::from(icon_text),
            None => lowercase_text,
        };
        Self { text }
    }
}

impl From<IconPath> for String {
    fn from(icon_path: IconPath) -> Self {
        icon_path.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directory_of_the_textures_is_no_part_of_an_icon() {
        let texts = [
            r"ReplaceableTextures/CommandButtons/BTNSlow.blp",
            "Icons/A.blp",
        ];

        let icon_texts = texts.map(|text| String::from(IconPath::from(text)));

        assert_eq!(icon_texts, ["commandbuttons/btnslow.blp", "icons/a.blp"]);
    }

    #[test]
    fn an_empty_path_has_no_text() {
        let paths = ["", "a.blp"].map(IconPath::from);

        let texts = paths.map(IconPath::maybe_text);

        assert_eq!(texts, [None, Some(String::from("a.blp"))]);
    }
}
