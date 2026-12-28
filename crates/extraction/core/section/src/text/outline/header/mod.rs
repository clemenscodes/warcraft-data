use crate::identity::SectionIdentity;
use crate::remark::Remark;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) enum Header {
    #[default]
    Preamble,
    Section {
        section_identity: SectionIdentity,
        remark: Option<Remark>,
    },
    Gap,
}

impl Layer for Header {
    type Layer = DomainLayer;
}

impl ValueObject for Header {}
