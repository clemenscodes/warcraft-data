//! [`MatchType`] and its sub-kinds: how a game was set up (melee / custom /
//! campaign).

use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchType {
    Melee(MeleeMatchType),
    Custom(CustomMatchType),
    Campaign(CampaignMatchType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeleeMatchType {
    OneVsOne,
    TwoVsTwo,
    ThreeVsThree,
    FourVsFour,
    FreeForAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomMatchType {
    DirectStrike,
    Legion,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampaignMatchType {}

// DDD roles: match-setup value objects (equality-by-value).
impl Layer for MatchType {
    type Layer = DomainLayer;
}
impl ValueObject for MatchType {}

impl Layer for MeleeMatchType {
    type Layer = DomainLayer;
}
impl ValueObject for MeleeMatchType {}

impl Layer for CustomMatchType {
    type Layer = DomainLayer;
}
impl ValueObject for CustomMatchType {}

impl Layer for CampaignMatchType {
    type Layer = DomainLayer;
}
impl ValueObject for CampaignMatchType {}
