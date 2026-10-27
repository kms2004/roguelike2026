use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

#[derive(Debug, Default)]
pub struct InventoryStore {
    store: Vec<ItemRef>,
}

impl InventoryStore {
    pub fn new() -> InventoryStore {
        InventoryStore { store: Vec::new() }
    }
}

#[derive(Debug)]
pub struct InventoryExistsError {}

pub type InvRef = Rc<RefCell<InventoryStore>>;

pub trait Inventory {
    fn get_inventory(&self) -> &Option<InvRef>;
    // fn get_inventory_mut(&mut self) -> &mut Option<InvRef>;
    /// returns Ok if created a new inventory
    /// otherwise Err(InventoryExistsError)
    fn init_inventory(&mut self) -> Result<(), InventoryExistsError>;
    fn inventory_push(&self, item: ItemRef) {
        if let Some(inventory) = self.get_inventory() {
            inventory.borrow_mut().store.push(item);
        }
    }
}

impl Into<InvRef> for InventoryStore {
    fn into(self) -> InvRef {
        Rc::new(RefCell::new(self))
    }
}
