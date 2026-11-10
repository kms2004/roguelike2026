mod environment;
mod inventory;
mod item;
mod mut_visual;
mod visual;

pub use environment::EnvRef;
pub use environment::Environment;
pub use inventory::InvRef;
pub use inventory::Inventory;
pub use inventory::InventoryExistsError;
pub use inventory::InventoryInit;
pub use inventory::InventoryStore;
pub use item::Item;
pub use item::ItemInteraction;
pub use item::ItemRef;
pub use mut_visual::MutVisual;
pub use visual::Visual;

use crate::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::ui::InterfaceTab;

pub trait IntoRef: Sized {
    fn into_ref(self) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(self))
    }
}

impl<T> IntoRef for T {}
