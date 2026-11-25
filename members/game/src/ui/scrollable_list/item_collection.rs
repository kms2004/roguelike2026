use std::fmt::Display;

use crate::prelude::*;

pub struct ItemCollection {
    data_ref: GameDataRef,
    inventory: InvRef,
}

impl ItemCollection {
    pub fn new(data_ref: GameDataRef, inventory: InvRef) -> Self {
        Self {
            data_ref,
            inventory,
        }
    }
}

impl super::OrderedNameCollection for ItemCollection {
    fn get_ordered(&mut self, key: &usize) -> Option<String> {
        if let Some(item_stack) = self.inventory.borrow().get_item_ord(key) {
            Some(format!(
                "{}x{}",
                item_stack.amount(),
                item_stack.item(&self.data_ref).get_name()
            ))
        } else {
            None
        }
    }

    fn len(&self) -> usize {
        self.inventory.borrow().len()
    }
}
