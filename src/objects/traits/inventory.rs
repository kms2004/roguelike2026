use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

#[derive(Debug, Default)]
pub struct InventoryStore {
    store: Vec<ItemStack>,
}

#[derive(Debug)]
pub struct ItemStack {
    item_ref: ItemRef,
    amount: usize,
}

impl From<&ItemRef> for ItemStack {
    fn from(value: &ItemRef) -> Self {
        ItemStack {
            item_ref: value.clone(),
            amount: 1,
        }
    }
}

impl From<ItemRef> for ItemStack {
    fn from(value: ItemRef) -> Self {
        ItemStack {
            item_ref: value,
            amount: 1,
        }
    }
}

impl InventoryStore {
    pub fn new() -> InventoryStore {
        InventoryStore { store: Vec::new() }
    }
    pub fn push(&mut self, item: &ItemRef) {
        match self
            .store
            .iter_mut()
            .find(|checked| checked.item_ref == *item)
        {
            Some(v) => v.amount += 1,
            None => self.store.push(item.into()),
        }
    }
    pub fn push_stack(&mut self, stack: ItemStack) {
        match self
            .store
            .iter_mut()
            .find(|checked| checked.item_ref == stack.item_ref)
        {
            Some(v) => v.amount += stack.amount,
            None => todo!(),
        }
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
    /// uses init_inventory to create a new one if there isn't one
    fn with_inventory(&mut self) -> InvRef {
        if self.get_inventory().is_none() {
            self.init_inventory().unwrap();
        }
        (self.get_inventory().as_ref().unwrap()).clone()
    }
    fn inventory_push(&self, item: &ItemRef) {
        if let Some(inventory) = self.get_inventory() {
            inventory.borrow_mut().push(item);
        }
    }
}

impl From<InventoryStore> for InvRef {
    fn from(val: InventoryStore) -> Self {
        Rc::new(RefCell::new(val))
    }
}

pub trait InventoryInit: Sized + Inventory {
    fn with_content(mut self, items: &[ItemRef]) -> Self {
        let inv_ref = self.with_inventory();
        let mut inv = inv_ref.borrow_mut();
        items.iter().for_each(|item| inv.push(item));
        self
    }
}

impl<T: Inventory + Sized> InventoryInit for T {}
