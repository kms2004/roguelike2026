use std::{cell::RefCell, rc::Rc, slice::Iter};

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

impl std::fmt::Display for ItemStack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.amount, self.item_ref.get_name())
    }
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
    pub fn get_item_mut(&mut self, item_ref: &ItemRef) -> Option<&mut ItemStack> {
        self.store
            .iter_mut()
            .find(|element| element.item_ref == *item_ref)
    }
    pub fn push(&mut self, item_ref: &ItemRef) {
        match self.get_item_mut(item_ref) {
            Some(v) => v.amount += 1,
            None => self.store.push(item_ref.into()),
        }
    }
    pub fn push_amount(&mut self, item_ref: &ItemRef, amount: usize) {
        match self.get_item_mut(item_ref) {
            Some(v) => v.amount += amount,
            None => self.store.push(ItemStack::new(item_ref.clone(), amount)),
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
    pub fn get_stacks(&self) -> &Vec<ItemStack> {
        &self.store
    }
    pub fn len(&self) -> usize {
        self.store.len()
    }
}

#[derive(Debug)]
pub struct InventoryExistsError {}

pub type InvRef = Rc<RefCell<InventoryStore>>;

pub trait Inventory {
    fn get_inventory(&self) -> Option<InvRef>;
    // fn get_inventory_mut(&mut self) -> &mut Option<InvRef>;
    /// returns Ok if created a new inventory
    /// otherwise Err(InventoryExistsError)
    fn init_inventory(&mut self) -> Result<(), InventoryExistsError>;
    /// uses init_inventory to create a new one if there isn't one
    fn force_inventory(&mut self) -> InvRef {
        if self.get_inventory().is_none() {
            self.init_inventory().unwrap();
        }
        (self.get_inventory().as_ref().unwrap()).clone()
    }
    /// inserts item into the player inventory
    fn inventory_push(&self, item: &ItemRef) {
        if let Some(inventory) = self.get_inventory() {
            inventory.borrow_mut().push(item);
        }
    }
}

pub trait WithInventory: Inventory + Sized {
    fn with_inventory(mut self) -> Self {
        if self.get_inventory().is_none() {
            self.init_inventory().unwrap();
        }
        self
    }
}

impl<T: Inventory + Sized> WithInventory for T {}

impl From<InventoryStore> for InvRef {
    fn from(val: InventoryStore) -> Self {
        Rc::new(RefCell::new(val))
    }
}

pub trait InventoryInit: Sized + Inventory {
    fn with_content(mut self, items: &[ItemRef]) -> Self {
        let inv_ref = self.force_inventory();
        let mut inv = inv_ref.borrow_mut();
        items.iter().for_each(|item| inv.push(item));
        self
    }
}

impl<T: Inventory + Sized> InventoryInit for T {}

impl<T: Inventory> Inventory for Rc<RefCell<T>> {
    fn get_inventory(&self) -> Option<InvRef> {
        self.borrow().get_inventory()
    }

    fn init_inventory(&mut self) -> Result<(), InventoryExistsError> {
        self.borrow_mut().init_inventory()
    }
}

impl ItemStack {
    pub fn new(item_ref: ItemRef, amount: usize) -> ItemStack {
        ItemStack { item_ref, amount }
    }
}
