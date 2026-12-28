pub mod image_pattern;
pub mod pattern;
pub mod targets;

use crate::archive::paths::path::ArchivePath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use targets::Targets;

pub trait Selection: Layer<Layer = ApplicationLayer> {
    fn select_targets(&self, archive_path: &ArchivePath) -> Targets;
}
