use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum TemplateGeneratorError<GameSourceError, DefaultTextDestinationError> {
    GameSource { error: GameSourceError },
    DefaultTextDestination { error: DefaultTextDestinationError },
}

impl<GameSourceError, DefaultTextDestinationError> Layer
    for TemplateGeneratorError<GameSourceError, DefaultTextDestinationError>
{
    type Layer = ApplicationLayer;
}

impl<GameSourceError, DefaultTextDestinationError> fmt::Display
    for TemplateGeneratorError<GameSourceError, DefaultTextDestinationError>
where
    GameSourceError: fmt::Display,
    DefaultTextDestinationError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GameSource { error } => {
                write!(formatter, "the catalog cannot be read: {error}")
            }
            Self::DefaultTextDestination { error } => {
                write!(formatter, "the template cannot be created: {error}")
            }
        }
    }
}

impl<GameSourceError, DefaultTextDestinationError> core::error::Error
    for TemplateGeneratorError<GameSourceError, DefaultTextDestinationError>
where
    GameSourceError: fmt::Debug + fmt::Display,
    DefaultTextDestinationError: fmt::Debug + fmt::Display,
{
}
