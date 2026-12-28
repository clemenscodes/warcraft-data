#![no_std]

extern crate alloc;

mod card_context;
mod command_card;
mod slot_identity;

pub use card_context::CardContext;
pub use command_card::{CommandCard, CommandCardError};
pub use slot_identity::SlotIdentity;

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        pub use crate::slot_identity::tests::fixture::{
            ability_factory, command_factory, off_state_factory,
        };
    }
}
