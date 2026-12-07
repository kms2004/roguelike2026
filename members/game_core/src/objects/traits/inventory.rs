use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use crate::prelude::*;

#[derive(Debug, Clone, Default)]
pub struct InventoryStore {
    store: Vec<ItemStack>,
}

#[derive(Debug, Clone)]
pub struct ItemStack {
    item_key: ItemKey,
    amount: usize,
}

/// do not create directly in most cases, use internal functions;
impl ItemStack {
    pub fn new(item_key: ItemKey, amount: usize) -> ItemStack {
        ItemStack { item_key, amount }
    }
    pub fn item_key(&self) -> ItemKey {
        self.item_key
    }
    /// object should be only created via internal methods that require given key to exist
    /// panic means that item was created in a wrong manner
    pub fn item(&self, data_ref: &GameDataRef) -> Item {
        data_ref
            .borrow()
            .items
            .get(&self.item_key)
            .unwrap()
            .object
            .clone()
    }
    pub fn amount(&self) -> usize {
        self.amount
    }
    pub fn try_dec(&mut self, rhs: usize) -> Result<(), ()> {
        if self.amount >= rhs {
            self.amount -= rhs;
            Ok(())
        } else {
            Err(())
        }
    }
}

impl std::ops::AddAssign<usize> for ItemStack {
    fn add_assign(&mut self, rhs: usize) {
        self.amount += rhs;
    }
}

// impl std::fmt::Display for ItemStack {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "{}x{}", self.amount, self.item_ref.get_name())
//     }
// }

impl InventoryStore {
    pub fn new() -> InventoryStore {
        InventoryStore { store: Vec::new() }
    }
    pub fn get_item_ord(&self, index: &usize) -> Option<&ItemStack> {
        self.store.get(*index)
    }
    pub fn get_item_ord_mut(&mut self, index: &usize) -> Option<&mut ItemStack> {
        self.store.get_mut(*index)
    }
    pub fn get_item(&self, item_key: &ItemKey) -> Option<&ItemStack> {
        self.store
            .iter()
            .find(|element| element.item_key == *item_key)
    }
    pub fn get_item_mut(&mut self, item_key: &ItemKey) -> Option<&mut ItemStack> {
        self.store
            .iter_mut()
            .find(|element| element.item_key == *item_key)
    }
    pub fn push(&mut self, item_key: &ItemKey) {
        match self.get_item_mut(item_key) {
            Some(v) => v.amount += 1,
            None => self.store.push(ItemStack::new(*item_key, 1)),
        }
    }
    pub fn push_amount(&mut self, item_key: &ItemKey, amount: usize) {
        match self.get_item_mut(item_key) {
            Some(v) => v.amount += amount,
            None => self.store.push(ItemStack::new(*item_key, amount)),
        }
    }
    pub fn push_stack(&mut self, stack: ItemStack) {
        match self
            .store
            .iter_mut()
            .find(|checked| checked.item_key == stack.item_key)
        {
            Some(v) => v.amount += stack.amount,
            None => todo!(),
        }
    }
    pub fn get_stacks(&self) -> &Vec<ItemStack> {
        &self.store
    }
    pub fn get_stacks_mut(&mut self) -> &mut Vec<ItemStack> {
        &mut self.store
    }
    pub fn len(&self) -> usize {
        self.store.len()
    }
    pub fn get_consumable(&self, data_ref: &GameDataRef) -> Vec<&ItemStack> {
        self.store
            .iter()
            .filter(|x| {
                if let ItemCategory::Consumable(_) = x.item(data_ref).get_category() {
                    true
                } else {
                    false
                }
            })
            .collect::<Vec<&ItemStack>>()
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
    fn inventory_push(&self, item_key: &ItemKey) {
        if let Some(inventory) = self.get_inventory() {
            inventory.borrow_mut().push(item_key);
        }
    }
    /// get display objects (usually String) for all items
    fn get_displays(
        &self,
        data_ref: GameDataRef,
    ) -> Option<HashMap<usize, impl std::fmt::Display>> {
        self.get_inventory()?;
        let data = data_ref.borrow();
        Some(
            self.get_inventory()
                .unwrap()
                .borrow()
                .store
                .iter()
                .map(|x| {
                    (
                        x.amount,
                        data.items.get(&x.item_key).unwrap().element_id.clone(),
                    )
                })
                .collect(),
        )
    }
    fn set_inventory(&mut self, inv_ref: InvRef);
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
    fn with_content(mut self, items: &[ItemKey]) -> Self {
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

    fn set_inventory(&mut self, inv_ref: InvRef) {
        self.borrow_mut().set_inventory(inv_ref);
    }
}

impl PartialEq for ItemStack {
    fn eq(&self, other: &Self) -> bool {
        self.item_key == other.item_key
    }
}

impl Eq for ItemStack {}
