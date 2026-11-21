use crate::prelude::*;

pub type InvGenKey = usize;

#[derive(Debug, Clone)]
pub struct LootEntry {
    pub chance: f32,
    pub item: ItemKey,
    pub amount: usize,
}

#[derive(Debug, Clone, Default)]
pub struct InventoryGenerator {
    table: Vec<LootEntry>,
}

impl LootEntry {
    pub fn new(chance: f32, item: ItemKey, amount: usize) -> Self {
        Self {
            chance,
            item,
            amount,
        }
    }
    pub fn roll_chance(&self) -> bool {
        random_chance(self.chance) == 0
    }
}
impl InventoryGenerator {
    pub fn generate(&self) -> Vec<ItemStack> {
        let mut inv = Vec::new();
        for entry in &self.table {
            // if 0 == random() % entry.chance {
            //     inv.push(ItemStack::new(entry.item, entry.amount));
            // }
        }
        inv
    }
    pub fn generate_into(&self, inv_ref: &mut InvRef) {
        self.generate().iter().for_each(|entry| {
            inv_ref
                .borrow_mut()
                .push_amount(&entry.item_key(), entry.amount())
        });
    }
}
