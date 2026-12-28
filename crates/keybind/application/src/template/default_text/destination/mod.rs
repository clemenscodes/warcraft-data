use crate::template::default_text::DefaultText;
use domain_driven_design_application::port::DrivenPort;

pub trait DefaultTextDestination: DrivenPort {
    type DefaultTextDestinationError;

    fn try_write_text(
        &self,
        default_text: &DefaultText,
    ) -> Result<(), Self::DefaultTextDestinationError>;
}
