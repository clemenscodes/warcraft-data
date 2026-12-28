use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_rule::ability::hero::ability::HeroAbility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) enum AbilityOrigin<'source> {
    HeroRow { ability: &'source HeroAbility },
    HeroList,
    UnitList,
    Engine,
}

impl Layer for AbilityOrigin<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for AbilityOrigin<'_> {}
