pub mod target;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::slice;
use target::Target;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Targets {
    targets: Vec<Target>,
}

impl Layer for Targets {
    type Layer = ApplicationLayer;
}

impl Targets {
    pub fn target_count(&self) -> usize {
        self.targets.len()
    }
}

impl FromIterator<Target> for Targets {
    fn from_iter<Sequence: IntoIterator<Item = Target>>(sequence: Sequence) -> Self {
        let targets = sequence.into_iter().collect();
        Self { targets }
    }
}

impl<'targets> IntoIterator for &'targets Targets {
    type Item = &'targets Target;
    type IntoIter = slice::Iter<'targets, Target>;

    fn into_iter(self) -> Self::IntoIter {
        self.targets.iter()
    }
}
