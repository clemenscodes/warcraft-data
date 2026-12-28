#![no_std]

extern crate alloc;

mod class;
mod context;
mod modifier;
mod section;
mod system;

pub use class::SystemHotkeyClass;
pub use context::HotkeyContext;
pub use modifier::{HotkeyModifier, HotkeyModifierError};
pub use section::{SectionHotkeys, SectionHotkeysBlueprint};
pub use system::{SystemHotkey, SystemHotkeyBlueprint};
