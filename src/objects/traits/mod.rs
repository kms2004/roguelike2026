mod entity_interface;
mod environment;
mod environment_interface;
mod inventory;
mod item;
mod item_interface;
mod mut_visual;
mod visual;

pub use entity_interface::*;
pub use environment::EnvRef;
pub use environment::Environment;
pub use environment_interface::*;
pub use inventory::*;
pub use item::Item;
pub use item::ItemInteraction;
pub use item::ItemRef;
pub use item_interface::*;
pub use mut_visual::MutVisual;
pub use visual::Visual;

// use crate::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub trait IntoRef: Sized {
    fn into_ref(self) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(self))
    }
}

impl<T> IntoRef for T {}
