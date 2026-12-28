use super::Selection;
use super::pattern::PathPattern;
use super::targets::Targets;
use super::targets::target::{Representation, Target};
use crate::archive::paths::path::ArchivePath;
use crate::file_destination::path::DestinationPath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

const IMAGE_EXTENSIONS: [&str; 2] = [".blp", ".dds"];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImagePattern {
    path_pattern: PathPattern,
}

impl Layer for ImagePattern {
    type Layer = ApplicationLayer;
}

impl From<PathPattern> for ImagePattern {
    fn from(path_pattern: PathPattern) -> Self {
        Self { path_pattern }
    }
}

impl Selection for ImagePattern {
    fn select_targets(&self, archive_path: &ArchivePath) -> Targets {
        let path_text = archive_path.text().to_lowercase();
        let has_image = IMAGE_EXTENSIONS
            .into_iter()
            .any(|extension| path_text.ends_with(extension));
        let targets = self.path_pattern.select_targets(archive_path);
        let has_target = has_image && targets.target_count() > 0;
        has_target
            .then(|| {
                let destination_path = DestinationPath::from(archive_path);
                Target::from((destination_path, Representation::Image))
            })
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_with_the_pattern_has_a_target() {
        let image_pattern = ImagePattern::from(PathPattern::from("icons/"));
        let paths = ["Icons/A.DDS", "icons/a.blp", "icons/a.txt", "units/a.dds"];

        let target_counts = paths.map(|text| {
            let archive_path = ArchivePath::from(String::from(text));
            image_pattern.select_targets(&archive_path).target_count()
        });

        assert_eq!(target_counts, [1, 1, 0, 0]);
    }
}
