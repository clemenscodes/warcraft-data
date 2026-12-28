use domain_driven_design_application::layer::{ApplicationLayer, Layer};
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum DisplacementPolicy {
    #[default]
    Swap,
    Obstruction,
}

impl Layer for DisplacementPolicy {
    type Layer = ApplicationLayer;
}

impl From<keybind_core_modification::movement::DisplacementPolicy> for DisplacementPolicy {
    fn from(displacement_policy: keybind_core_modification::movement::DisplacementPolicy) -> Self {
        match displacement_policy {
            keybind_core_modification::movement::DisplacementPolicy::Swap => Self::Swap,
            keybind_core_modification::movement::DisplacementPolicy::Obstruction => {
                Self::Obstruction
            }
        }
    }
}

impl From<DisplacementPolicy> for keybind_core_modification::movement::DisplacementPolicy {
    fn from(displacement_policy: DisplacementPolicy) -> Self {
        match displacement_policy {
            DisplacementPolicy::Swap => Self::Swap,
            DisplacementPolicy::Obstruction => Self::Obstruction,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_policy_of_a_displacement_survives_the_core() {
        let displacement_policies = [DisplacementPolicy::Swap, DisplacementPolicy::Obstruction];

        let core_displacement_policies = displacement_policies
            .map(keybind_core_modification::movement::DisplacementPolicy::from);

        assert_eq!(
            core_displacement_policies.map(DisplacementPolicy::from),
            displacement_policies
        );
    }
}
