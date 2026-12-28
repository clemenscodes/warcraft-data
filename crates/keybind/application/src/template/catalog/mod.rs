use crate::template::Templates;
use domain_driven_design_application::port::DrivenPort;

pub trait TemplateCatalog: DrivenPort {
    type TemplateCatalogError;

    fn try_read_templates(&self) -> Result<Templates, Self::TemplateCatalogError>;
}
