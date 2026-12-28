#![no_std]

extern crate alloc;

pub mod assignments;
pub mod identity;
pub mod lists;
pub mod remark;
pub mod text;

use assignments::Assignments;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use identity::SectionIdentity;
use remark::Remark;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Section {
    identity: SectionIdentity,
    remark: Option<Remark>,
    assignments: Assignments,
}

impl Layer for Section {
    type Layer = DomainLayer;
}

impl ValueObject for Section {}

impl Section {
    pub fn identity(&self) -> &SectionIdentity {
        &self.identity
    }

    pub fn maybe_remark(&self) -> Option<&Remark> {
        self.remark.as_ref()
    }

    pub fn assignments(&self) -> &Assignments {
        &self.assignments
    }

    pub(crate) fn prepend_assignments(self, preamble: Assignments) -> Self {
        let Self {
            identity,
            remark,
            assignments,
        } = self;
        let assignments = preamble + assignments;
        Self {
            identity,
            remark,
            assignments,
        }
    }
}

impl From<(SectionIdentity, Option<Remark>, Assignments)> for Section {
    fn from(
        (identity, remark, assignments): (SectionIdentity, Option<Remark>, Assignments),
    ) -> Self {
        Self {
            identity,
            remark,
            assignments,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assignments::assignment::Assignment;

    #[test]
    fn a_section_yields_its_identity_its_remark_and_its_assignments() {
        let identity = SectionIdentity::from("hfoo");
        let remark = Remark::from("Footman");
        let assignment = Assignment::from(("Art", "a.blp"));
        let assignments = Assignments::from_iter([assignment]);

        let section = Section::from((identity.clone(), Some(remark.clone()), assignments.clone()));

        assert_eq!(section.identity(), &identity);
        assert_eq!(section.maybe_remark(), Some(&remark));
        assert_eq!(section.assignments(), &assignments);
    }

    #[test]
    fn the_assignments_of_a_preamble_come_first() {
        let identity = SectionIdentity::from("hfoo");
        let preamble_assignment = Assignment::from(("Art", "a.blp"));
        let assignment = Assignment::from(("Art", "b.blp"));
        let preamble = Assignments::from_iter([preamble_assignment.clone()]);
        let assignments = Assignments::from_iter([assignment.clone()]);
        let section = Section::from((identity, None, assignments));

        let joined_section = section.prepend_assignments(preamble);

        let expectation = Assignments::from_iter([preamble_assignment, assignment]);
        assert_eq!(joined_section.assignments(), &expectation);
    }
}
