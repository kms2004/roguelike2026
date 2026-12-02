use crate::prelude::*;

pub type InvPKey = usize;

#[derive(Debug, Clone)]
pub enum InventoryPreset {
    Static(InventoryStore),
    Random(InventoryGenerator),
    Empty,
}

impl InventoryPreset {
    pub fn build(&self) -> InvRef {
        match self {
            InventoryPreset::Static(inventory_store) => inventory_store.clone().into_ref(),
            InventoryPreset::Random(inventory_generator) => {
                let mut inv_ref = InventoryStore::new().into_ref();
                inventory_generator.generate_into(&mut inv_ref);
                inv_ref
            }
            InventoryPreset::Empty => InventoryStore::new().into_ref(),
        }
    }
}

impl Reflection for InventoryPreset {
    fn reflect() -> &'static str {
        "InventoryPreset"
    }
}

impl std::default::Default for InventoryPreset {
    fn default() -> Self {
        InventoryPreset::Static(InventoryStore::new())
    }
}

#[derive(Debug, Clone)]
pub struct LootEntry {
    pub chance: f32,
    pub item_key: ItemKey,
    pub amount: usize,
}

#[derive(Debug, Clone, Default)]
pub struct InventoryGenerator {
    table: Vec<LootEntry>,
}

impl InventoryGenerator {
    pub fn push_entry(&mut self, chance: f32, item_key: ItemKey, amount: usize) {
        self.table.push(LootEntry {
            chance,
            item_key,
            amount,
        });
    }
    pub fn generate(&self) -> Vec<ItemStack> {
        let mut inv = Vec::new();
        for entry in &self.table {
            // println!("{}", random_chance(entry.chance));
            if (entry.chance == 1.0 || random_chance(entry.chance)) && entry.chance != 0.0 {
                inv.push(ItemStack::new(entry.item_key, entry.amount));
            }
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
