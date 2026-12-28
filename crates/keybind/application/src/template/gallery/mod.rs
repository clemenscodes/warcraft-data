use crate::catalog::Catalog;
use crate::command_card::UnitGrids;
use crate::custom_keys::CustomKeys;
use crate::identity::ObjectIdentity;
use crate::template::catalog::TemplateCatalog;
use crate::template::{TemplatePreview, Templates};
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

const PREVIEW_UNIT: ObjectIdentity = ObjectIdentity::new("Hamg");

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TemplateGallery<TemplateCatalogType> {
    catalog: Catalog,
    template_catalog: TemplateCatalogType,
}

impl<TemplateCatalogType> Layer for TemplateGallery<TemplateCatalogType> {
    type Layer = ApplicationLayer;
}

impl<TemplateCatalogType> ApplicationService for TemplateGallery<TemplateCatalogType> {}

impl<TemplateCatalogType> From<(Catalog, TemplateCatalogType)>
    for TemplateGallery<TemplateCatalogType>
{
    fn from((catalog, template_catalog): (Catalog, TemplateCatalogType)) -> Self {
        Self {
            catalog,
            template_catalog,
        }
    }
}

impl<TemplateCatalogType: TemplateCatalog> TemplateGallery<TemplateCatalogType> {
    pub fn try_resolve_previews(
        &self,
    ) -> Result<Vec<TemplatePreview>, TemplateCatalogType::TemplateCatalogError> {
        let templates = self.template_catalog.try_read_templates();
        templates.map(|templates| self.resolve_previews(&templates))
    }

    fn resolve_previews(&self, templates: &Templates) -> Vec<TemplatePreview> {
        let catalog = &self.catalog;
        let unit_grids = UnitGrids::from((catalog, PREVIEW_UNIT));
        let default_text = templates.default_template().text();
        let default_keys = CustomKeys::from((catalog, default_text));
        let previews = templates
            .templates()
            .map(|template| TemplatePreview::from((catalog, &unit_grids, &default_keys, template)));
        previews.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::fixture::catalog_factory;
    use crate::template::tests::fixture::template_factory;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};

    mod helper {
        use super::*;

        #[derive(Clone, Debug)]
        pub(super) struct TemplateCatalog {
            pub(super) templates: Result<Templates, String>,
        }

        impl Layer for TemplateCatalog {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for TemplateCatalog {}

        impl Port for TemplateCatalog {}

        impl DrivenPort for TemplateCatalog {}

        impl crate::template::catalog::TemplateCatalog for TemplateCatalog {
            type TemplateCatalogError = String;

            fn try_read_templates(&self) -> Result<Templates, Self::TemplateCatalogError> {
                self.templates.clone()
            }
        }
    }

    #[test]
    fn a_gallery_previews_every_template_with_the_default_first() {
        let default_template = template_factory("[AHhb]\nHotkey=T\nButtonpos=0,2\n");
        let alternative = template_factory("[AHhb]\nHotkey=Y\nButtonpos=0,2\n");
        let templates = Templates::from((default_template.clone(), vec![alternative.clone()]));
        let templates = Ok(templates);
        let template_catalog = helper::TemplateCatalog { templates };
        let gallery = TemplateGallery::from((catalog_factory(), template_catalog));

        let previews = gallery.try_resolve_previews().unwrap();

        let templates: Vec<_> = previews.iter().map(TemplatePreview::template).collect();
        assert_eq!(templates, [&default_template, &alternative]);
        assert_eq!(previews[1].grid_layout().to_string(), "QWERASDFYXCV");
    }

    #[test]
    fn a_catalog_that_fails_to_read_is_an_error() {
        let templates = Err(String::from("the store is broken"));
        let template_catalog = helper::TemplateCatalog { templates };
        let gallery = TemplateGallery::from((catalog_factory(), template_catalog));

        let error = gallery.try_resolve_previews().unwrap_err();

        assert_eq!(error, "the store is broken");
    }
}
