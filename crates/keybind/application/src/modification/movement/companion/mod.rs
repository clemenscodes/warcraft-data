use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum CompanionPolicy {
    #[default]
    Escort,
    Independence,
}

impl Layer for CompanionPolicy {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_modification::movement::CompanionPolicy> for CompanionPolicy {
    fn from(companion_policy: keybind_core_modification::movement::CompanionPolicy) -> Self {
        match companion_policy {
            keybind_core_modification::movement::CompanionPolicy::Escort => Self::Escort,
            keybind_core_modification::movement::CompanionPolicy::Independence => {
                Self::Independence
            }
        }
    }
}

impl From<CompanionPolicy> for keybind_core_modification::movement::CompanionPolicy {
    fn from(companion_policy: CompanionPolicy) -> Self {
        match companion_policy {
            CompanionPolicy::Escort => Self::Escort,
            CompanionPolicy::Independence => Self::Independence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_policy_of_a_companion_survives_the_core() {
        let companion_policies = [CompanionPolicy::Escort, CompanionPolicy::Independence];

        let core_companion_policies = companion_policies
            .map(keybind_core_modification::movement::CompanionPolicy::from);

        assert_eq!(
            core_companion_policies.map(CompanionPolicy::from),
            companion_policies
        );
    }
}
