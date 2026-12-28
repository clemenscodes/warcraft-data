pub mod assignment;

use alloc::vec::Vec;
use assignment::Assignment;
use assignment::value::Value;
use core::ops::Add;
use core::slice;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Assignments {
    assignments: Vec<Assignment>,
}

impl Layer for Assignments {
    type Layer = DomainLayer;
}

impl ValueObject for Assignments {}

impl Assignments {
    pub(crate) fn append_assignment(self, assignment: Assignment) -> Self {
        let Self { mut assignments } = self;
        assignments.push(assignment);
        Self { assignments }
    }

    pub fn maybe_last_value(&self, key_text: &str) -> Option<&Value> {
        self.assignments
            .iter()
            .rev()
            .find(|assignment| assignment.key().text() == key_text)
            .map(Assignment::value)
    }
}

impl FromIterator<Assignment> for Assignments {
    fn from_iter<Sequence: IntoIterator<Item = Assignment>>(sequence: Sequence) -> Self {
        let assignments = sequence.into_iter().collect();
        Self { assignments }
    }
}

impl<'assignments> IntoIterator for &'assignments Assignments {
    type Item = &'assignments Assignment;
    type IntoIter = slice::Iter<'assignments, Assignment>;

    fn into_iter(self) -> Self::IntoIter {
        self.assignments.iter()
    }
}

impl Add for Assignments {
    type Output = Self;

    fn add(self, appendix: Self) -> Self::Output {
        let Self { mut assignments } = self;
        assignments.extend(appendix.assignments);
        Self { assignments }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sequences_of_assignments_add_up_in_their_order() {
        let assignment = Assignment::from(("Art", "a.blp"));
        let appendix_assignment = Assignment::from(("Tip", "Footman"));
        let assignments = Assignments::from_iter([assignment.clone()]);
        let appendix = Assignments::from_iter([appendix_assignment.clone()]);

        let sum = assignments + appendix;

        let sequence: Vec<&Assignment> = (&sum).into_iter().collect();
        assert_eq!(sequence, [&assignment, &appendix_assignment]);
    }

    #[test]
    fn the_last_value_of_a_key_is_the_value_of_its_last_assignment() {
        let assignments = Assignments::from_iter([
            Assignment::from(("Art", "a.blp")),
            Assignment::from(("Art", "b.blp")),
            Assignment::from(("art", "c.blp")),
        ]);

        let value = assignments.maybe_last_value("Art");

        assert_eq!(value, Some(&Value::from("b.blp")));
    }

    #[test]
    fn a_key_without_an_assignment_has_no_last_value() {
        let assignment = Assignment::from(("Art ", "a.blp"));
        let assignments = Assignments::from_iter([assignment]);

        let value = assignments.maybe_last_value("Art");

        assert_eq!(value, None);
    }
}
