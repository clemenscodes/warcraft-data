use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::specification::{CandidateDecision, Specification};
use warcraft_core_identity::ObjectIdentity;

const ARMED_STRUCTURES: [ObjectIdentity; 12] = [
    ObjectIdentity::new("hgtw"),
    ObjectIdentity::new("hatw"),
    ObjectIdentity::new("hctw"),
    ObjectIdentity::new("owtw"),
    ObjectIdentity::new("otrb"),
    ObjectIdentity::new("unp1"),
    ObjectIdentity::new("unp2"),
    ObjectIdentity::new("uzg1"),
    ObjectIdentity::new("uzg2"),
    ObjectIdentity::new("nadt"),
    ObjectIdentity::new("ndgt"),
    ObjectIdentity::new("ntt1"),
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct StructureAttack;

impl Layer for StructureAttack {
    type Layer = DomainLayer;
}

impl Specification<ObjectIdentity> for StructureAttack {
    fn decide_acceptance(&self, candidate: &ObjectIdentity) -> CandidateDecision {
        match ARMED_STRUCTURES.contains(candidate) {
            true => CandidateDecision::Acceptance,
            false => CandidateDecision::Rejection,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tower_and_a_ziggurat_attack_and_a_town_hall_does_not() {
        let structures = ["hgtw", "unp1", "htow"].map(ObjectIdentity::from);

        let candidate_decisions = structures
            .map(|structure| StructureAttack.decide_acceptance(&structure));

        let expectation = [
            CandidateDecision::Acceptance,
            CandidateDecision::Acceptance,
            CandidateDecision::Rejection,
        ];
        assert_eq!(candidate_decisions, expectation);
    }
}
