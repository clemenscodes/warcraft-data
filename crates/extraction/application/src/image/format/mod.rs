use crate::archive::paths::path::ArchivePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::path::Path;

const BLIZZARD_PICTURE_EXTENSION: &str = "blp";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) enum ImageFormat {
    BlizzardPicture,
    ForeignFormat,
}

impl Layer for ImageFormat {
    type Layer = ApplicationLayer;
}

impl From<&ArchivePath> for ImageFormat {
    fn from(archive_path: &ArchivePath) -> Self {
        let path = Path::new(archive_path.text());
        match path.extension() {
            Some(extension) if extension.eq_ignore_ascii_case(BLIZZARD_PICTURE_EXTENSION) => {
                Self::BlizzardPicture
            }
            Some(_) | None => Self::ForeignFormat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_of_a_path_states_its_format_in_any_case() {
        let texts = ["a.blp", "a.BLP", "a.dds", "a"];

        let formats = texts.map(|text| {
            let archive_path = ArchivePath::from(String::from(text));
            ImageFormat::from(&archive_path)
        });

        let expectation = [
            ImageFormat::BlizzardPicture,
            ImageFormat::BlizzardPicture,
            ImageFormat::ForeignFormat,
            ImageFormat::ForeignFormat,
        ];
        assert_eq!(formats, expectation);
    }
}
