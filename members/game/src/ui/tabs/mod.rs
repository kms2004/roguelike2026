#[cfg(feature = "interactive")]
mod debug;
mod inventory;
mod quit;
mod skills;

#[cfg(feature = "interactive")]
pub use debug::TabDebug;
pub use inventory::InventoryTab;
pub use quit::QuitTab;
pub use skills::SkillsTab;
