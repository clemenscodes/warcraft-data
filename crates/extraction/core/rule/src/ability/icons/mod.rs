use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::icons::Icons;
use crate::source_file::SourceFile;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct AbilityIcons {
    icons: Icons,
    off_icons: Icons,
}

impl Layer for AbilityIcons {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityIcons {}

impl AbilityIcons {
    pub fn icons(&self) -> &Icons {
        &self.icons
    }

    pub fn off_icons(&self) -> &Icons {
        &self.off_icons
    }
}

impl Rule for AbilityIcons {
    fn recognizes_path(path: &ArchivePath) -> bool {
        path.is_base_file() && path.file_name() == "abilityskin.txt"
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let text = source_file.text();
        let icons = Icons::from((text, "Art"));
        let off_icons = Icons::from((text, "Unart"));
        Self { icons, off_icons }
    }

    fn merge_file(self, supplement: Self) -> Self {
        supplement
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;

    #[test]
    fn one_file_alone_states_the_icons() {
        let paths = [
            "war3.w3mod:units/abilityskin.txt",
            "war3.w3mod:units/commandfunc.txt",
            "x/enus.w3mod:units/abilityskin.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(AbilityIcons::recognizes_path);

        assert_eq!(flags, [true, false, false]);
    }

    #[test]
    fn the_last_file_replaces_the_icons() {
        let source_file = source_file_factory(
            "war3.w3mod:units/abilityskin.txt",
            "[Aslo]\nArt=slow.blp\nUnart=stop.blp\n",
        );
        let counterpart_file = source_file_factory(
            "war3.w3mod:units/abilityskin.txt",
            "[Aslo]\nArt=former.blp\n",
        );

        let icons = AbilityIcons::parse_file(&counterpart_file).append_file(&source_file);

        assert_eq!(icons.icons().maybe_path("Aslo"), Some("slow.blp"));
        assert_eq!(icons.off_icons().maybe_path("Aslo"), Some("stop.blp"));
    }
}
