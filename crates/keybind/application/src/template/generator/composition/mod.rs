use crate::game::source::GameSource;
use crate::template::default_text::destination::DefaultTextDestination;

pub trait GeneratorComposition {
    type GameSource: GameSource;
    type DefaultTextDestination: DefaultTextDestination;
}
