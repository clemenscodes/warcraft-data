use crate::catalog::Catalog;
use crate::conflict::plan::CascadePlan;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct PlanReport<'plan> {
    content: keybind_core_conflict::plan::PlanReport<'plan>,
}

impl Layer for PlanReport<'_> {
    type Layer = ApplicationLayer;
}

impl ReadModel for PlanReport<'_> {}

impl<'plan> From<(&'plan Catalog, &'plan CascadePlan)> for PlanReport<'plan> {
    fn from((catalog, cascade_plan): (&'plan Catalog, &'plan CascadePlan)) -> Self {
        let core_values = (catalog.content(), cascade_plan.content());
        Self {
            content: keybind_core_conflict::plan::PlanReport::from(core_values),
        }
    }
}

impl fmt::Display for PlanReport<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.content)
    }
}
