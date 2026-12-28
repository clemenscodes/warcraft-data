pub mod composition;

mod error;
mod generation;

use crate::catalog::Catalog;
use crate::game::source::GameSource;
use crate::template::default_text::DefaultText;
use crate::template::default_text::destination::DefaultTextDestination;
use crate::template::generator::composition::GeneratorComposition;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::TemplateGeneratorError;
pub use generation::TemplateGeneration;

type CompositionGameSourceError<Composition> = <<Composition as GeneratorComposition>::GameSource as GameSource>::GameSourceError;

type CompositionDefaultTextDestinationError<Composition> = <<Composition as GeneratorComposition>::DefaultTextDestination as DefaultTextDestination>::DefaultTextDestinationError;

pub struct TemplateGenerator<Composition: GeneratorComposition> {
    game_source: Composition::GameSource,
    default_text_destination: Composition::DefaultTextDestination,
}

impl<Composition: GeneratorComposition> Layer for TemplateGenerator<Composition> {
    type Layer = ApplicationLayer;
}

impl<Composition: GeneratorComposition> ApplicationService for TemplateGenerator<Composition> {}

impl<Composition: GeneratorComposition>
    From<(Composition::GameSource, Composition::DefaultTextDestination)>
    for TemplateGenerator<Composition>
{
    fn from(
        (game_source, default_text_destination): (
            Composition::GameSource,
            Composition::DefaultTextDestination,
        ),
    ) -> Self {
        Self {
            game_source,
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
            CompositionGameSourceError<Composition>,
            CompositionDefaultTextDestinationError<Composition>,
        >,
    >;

    fn dispatch_command(&self, _: TemplateGeneration) -> Self::Outcome {
        let game_record = self
            .game_source
            .try_read_game()
            .map_err(|error| TemplateGeneratorError::GameSource { error })?;
        let catalog = Catalog::from(game_record);
        let default_text = DefaultText::from(&catalog);
        self.default_text_destination
            .try_write_text(&default_text)
            .map_err(|error| TemplateGeneratorError::DefaultTextDestination { error })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::record::GameRecord;
    use crate::game::record::tests::fixture::game_record_factory;
    use domain_driven_design_application::adapter::Adapter;
    use domain_driven_design_application::layer::InfrastructureLayer;
    use domain_driven_design_application::port::{DrivenPort, Port};
    use std::cell::RefCell;
    use std::rc::Rc;

    mod helper {
        use super::*;

        #[derive(Clone, Debug)]
        pub(super) struct GameSource {
            pub(super) game_record: Result<GameRecord, String>,
        }

        impl Layer for GameSource {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for GameSource {}

        impl Port for GameSource {}

        impl DrivenPort for GameSource {}

        impl crate::game::source::GameSource for GameSource {
            type GameSourceError = String;

            fn try_read_game(&self) -> Result<GameRecord, Self::GameSourceError> {
                self.game_record.clone()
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
            type GameSource = GameSource;
            type DefaultTextDestination = DefaultTextDestination;
        }
    }

    #[test]
    fn a_generator_writes_the_text_of_the_catalog() {
        let game_record = game_record_factory();
        let game_source = helper::GameSource {
            game_record: Ok(game_record.clone()),
        };
        let default_text_destination = helper::DefaultTextDestination::default();
        let texts = Rc::clone(&default_text_destination.texts);
        let generator: TemplateGenerator<helper::Composition> = TemplateGenerator::from((
            game_source,
            default_text_destination,
        ));

        let outcome = generator.dispatch_command(TemplateGeneration);

        assert_eq!(outcome, Ok(()));
        assert_eq!(
            *texts.borrow(),
            [DefaultText::from(&Catalog::from(game_record))]
        );
    }

    #[test]
    fn a_catalog_that_fails_to_read_writes_no_template() {
        let game_source = helper::GameSource {
            game_record: Err(String::from("the store is broken")),
        };
        let default_text_destination = helper::DefaultTextDestination::default();
        let texts = Rc::clone(&default_text_destination.texts);
        let generator: TemplateGenerator<helper::Composition> = TemplateGenerator::from((
            game_source,
            default_text_destination,
        ));

        let error = generator.dispatch_command(TemplateGeneration).unwrap_err();

        let text = "the catalog cannot be read: the store is broken";
        assert_eq!(error.to_string(), text);
        assert!(texts.borrow().is_empty());
    }

    #[test]
    fn a_destination_that_fails_to_write_is_an_error() {
        let game_source = helper::GameSource {
            game_record: Ok(game_record_factory()),
        };
        let default_text_destination = helper::DefaultTextDestination {
            error: Some(String::from("the disk is full")),
            ..helper::DefaultTextDestination::default()
        };
        let generator: TemplateGenerator<helper::Composition> = TemplateGenerator::from((
            game_source,
            default_text_destination,
        ));

        let error = generator.dispatch_command(TemplateGeneration).unwrap_err();

        let text = "the template cannot be created: the disk is full";
        assert_eq!(error.to_string(), text);
    }
}
