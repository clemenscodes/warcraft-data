use crate::game::record::GameRecord;
use domain_driven_design_application::port::DrivenPort;

pub trait GameSource: DrivenPort {
    type GameSourceError;

    fn try_read_game(&self) -> Result<GameRecord, Self::GameSourceError>;
}
