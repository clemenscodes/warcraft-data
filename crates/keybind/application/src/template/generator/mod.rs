pub mod composition;

mod error;
mod generation;

use crate::template::default_text::DefaultText;
use crate::template::default_text::destination::DefaultTextDestination;
use crate::template::generator::composition::GeneratorComposition;
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
pub use error::TemplateGeneratorError;
pub use generation::TemplateGeneration;
use warcraft_application::catalog_source::CatalogSource;

type CompositionCatalogSourceError<Composition> = <<Composition as GeneratorComposition>::CatalogSource as CatalogSource>::CatalogSourceError;

type CompositionDefaultTextDestinationError<Composition> = <<Composition as GeneratorComposition>::DefaultTextDestination as DefaultTextDestination>::DefaultTextDestinationError;

pub struct TemplateGenerator<Composition: GeneratorComposition> {
    catalog_source: Composition::CatalogSource,
    default_text_destination: Composition::DefaultTextDestination,
}

impl<Composition: GeneratorComposition> Layer for TemplateGenerator<Composition> {
    type Layer = ApplicationLayer;
}

impl<Composition: GeneratorComposition> ApplicationService for TemplateGenerator<Composition> {}

impl<Composition: GeneratorComposition>
    From<(
        Composition::CatalogSource,
        Composition::DefaultTextDestination,
    )> for TemplateGenerator<Composition>
{
    fn from(
        (catalog_source, default_text_destination): (
            Composition::CatalogSource,
            Composition::DefaultTextDestination,
        ),
    ) -> Self {
        Self {
            catalog_source,
            default_text_destination,
        }
    }
}

impl<Composition: GeneratorComposition> SynchronousCommandHandler<TemplateGeneration>
    for TemplateGenerator<Composition>
{
    type Outcome = Result<
        (),
        TemplateGeneratorError<
            CompositionCatalogSourceError<Composition>,
            CompositionDefaultTextDestinationError<Composition>,
        >,
    >;

    fn dispatch_command(&self, _: TemplateGeneration) -> Self::Outcome {
        let catalog = self
            .catalog_source
            .try_read_catalog()
            .map_err(|error| TemplateGeneratorError::CatalogSource { error })?;
        self.default_text_destination
            .try_write_text(&DefaultText::from(&catalog))
            .map_err(|error| TemplateGeneratorError::DefaultTextDestination { error })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_driven_design_core::adapter::Adapter;
    use domain_driven_design_core::layer::InfrastructureLayer;
    use domain_driven_design_core::port::{DrivenPort, Port};
    use std::cell::RefCell;
    use std::rc::Rc;
    use warcraft_core_catalog::Catalog;
    use warcraft_core_catalog::tests::fixture::catalog_factory;

    mod helper {
        use super::*;

        #[derive(Clone, Debug)]
        pub(super) struct CatalogSource {
            pub(super) catalog: Result<Catalog, String>,
        }

        impl Layer for CatalogSource {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for CatalogSource {}

        impl Port for CatalogSource {}

        impl DrivenPort for CatalogSource {}

        impl warcraft_application::catalog_source::CatalogSource for CatalogSource {
            type CatalogSourceError = String;

            fn try_read_catalog(&self) -> Result<Catalog, Self::CatalogSourceError> {
                self.catalog.clone()
            }
        }

        #[derive(Clone, Debug, Default)]
        pub(super) struct DefaultTextDestination {
            pub(super) error: Option<String>,
            pub(super) texts: Rc<RefCell<Vec<DefaultText>>>,
        }

        impl Layer for DefaultTextDestination {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for DefaultTextDestination {}

        impl Port for DefaultTextDestination {}

        impl DrivenPort for DefaultTextDestination {}

        impl crate::template::default_text::destination::DefaultTextDestination for DefaultTextDestination {
            type DefaultTextDestinationError = String;

            fn try_write_text(
                &self,
                default_text: &DefaultText,
            ) -> Result<(), Self::DefaultTextDestinationError> {
                self.texts.borrow_mut().push(default_text.clone());
                self.error.clone().map_or(Ok(()), Err)
            }
        }

        pub(super) struct Composition;

        impl GeneratorComposition for Composition {
            type CatalogSource = CatalogSource;
            type DefaultTextDestination = DefaultTextDestination;
        }
    }

    #[test]
    fn a_generator_writes_the_text_of_the_catalog() {
        let catalog = catalog_factory();
        let catalog_source = helper::CatalogSource {
            catalog: Ok(catalog.clone()),
        };
        let default_text_destination = helper::DefaultTextDestination::default();
        let texts = Rc::clone(&default_text_destination.texts);
        let generator: TemplateGenerator<helper::Composition> = TemplateGenerator::from((
            catalog_source,
            default_text_destination,
        ));

        let outcome = generator.dispatch_command(TemplateGeneration);

        assert_eq!(outcome, Ok(()));
        assert_eq!(*texts.borrow(), [DefaultText::from(&catalog)]);
    }

    #[test]
    fn a_catalog_that_fails_to_read_writes_no_template() {
        let catalog_source = helper::CatalogSource {
            catalog: Err(String::from("the store is broken")),
        };
        let default_text_destination = helper::DefaultTextDestination::default();
        let texts = Rc::clone(&default_text_destination.texts);
        let generator: TemplateGenerator<helper::Composition> = TemplateGenerator::from((
            catalog_source,
            default_text_destination,
        ));

        let error = generator.dispatch_command(TemplateGeneration).unwrap_err();

        let text = "the catalog cannot be read: the store is broken";
        assert_eq!(error.to_string(), text);
        assert!(texts.borrow().is_empty());
    }

    #[test]
    fn a_destination_that_fails_to_write_is_an_error() {
        let catalog_source = helper::CatalogSource {
            catalog: Ok(catalog_factory()),
        };
        let default_text_destination = helper::DefaultTextDestination {
            error: Some(String::from("the disk is full")),
            ..helper::DefaultTextDestination::default()
        };
        let generator: TemplateGenerator<helper::Composition> = TemplateGenerator::from((
            catalog_source,
            default_text_destination,
        ));

        let error = generator.dispatch_command(TemplateGeneration).unwrap_err();

        let text = "the template cannot be created: the disk is full";
        assert_eq!(error.to_string(), text);
    }
}
