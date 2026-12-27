use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum TemplateGeneratorError<CatalogSourceError, DefaultTextDestinationError> {
    CatalogSource { error: CatalogSourceError },
    DefaultTextDestination { error: DefaultTextDestinationError },
}

impl<CatalogSourceError, DefaultTextDestinationError> Layer
    for TemplateGeneratorError<CatalogSourceError, DefaultTextDestinationError>
{
    type Layer = ApplicationLayer;
}

impl<CatalogSourceError, DefaultTextDestinationError> fmt::Display
    for TemplateGeneratorError<CatalogSourceError, DefaultTextDestinationError>
where
    CatalogSourceError: fmt::Display,
    DefaultTextDestinationError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CatalogSource { error } => {
                write!(formatter, "the catalog cannot be read: {error}")
            }
            Self::DefaultTextDestination { error } => {
                write!(formatter, "the template cannot be created: {error}")
            }
        }
    }
}

impl<CatalogSourceError, DefaultTextDestinationError> core::error::Error
    for TemplateGeneratorError<CatalogSourceError, DefaultTextDestinationError>
where
    CatalogSourceError: fmt::Debug + fmt::Display,
    DefaultTextDestinationError: fmt::Debug + fmt::Display,
{
}
