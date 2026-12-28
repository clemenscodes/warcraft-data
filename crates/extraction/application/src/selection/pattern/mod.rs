use super::Selection;
use super::targets::Targets;
use super::targets::target::{Representation, Target};
use crate::archive::paths::path::ArchivePath;
use crate::file_destination::path::DestinationPath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct PathPattern {
    text: String,
}

impl Layer for PathPattern {
    type Layer = ApplicationLayer;
}

impl From<&str> for PathPattern {
    fn from(text: &str) -> Self {
        let text = text.replace('\\', "/").to_lowercase();
        Self { text }
    }
}

impl Selection for PathPattern {
    fn select_targets(&self, archive_path: &ArchivePath) -> Targets {
        let path_text = archive_path.text().to_lowercase();
        path_text
            .contains(&self.text)
            .then(|| {
                let destination_path = DestinationPath::from(archive_path);
                Target::from((destination_path, Representation::Content))
            })
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_selects_the_content_of_a_path_that_contains_it_in_any_case() {
        let archive_path = ArchivePath::from(String::from(r"war3.w3mod:Units\UnitData.slk"));
        let path_pattern = PathPattern::from(r"units\UNITdata");

        let targets = path_pattern.select_targets(&archive_path);

        let destination_path = DestinationPath::from(&archive_path);
        let target = Target::from((destination_path, Representation::Content));
        assert_eq!(targets, Targets::from_iter([target]));
    }

    #[test]
    fn a_pattern_selects_no_path_without_it() {
        let archive_path = ArchivePath::from(String::from("war3.w3mod:units/unitdata.slk"));
        let path_pattern = PathPattern::from("abilitydata");

        let targets = path_pattern.select_targets(&archive_path);

        assert_eq!(targets, Targets::default());
    }

    #[test]
    fn the_default_pattern_selects_every_path() {
        let archive_path = ArchivePath::from(String::from("war3.w3mod:units/unitdata.slk"));
        let path_pattern = PathPattern::default();

        let targets = path_pattern.select_targets(&archive_path);

        assert_eq!(targets.target_count(), 1);
    }
}
