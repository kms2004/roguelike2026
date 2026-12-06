use crate::prelude::*;

pub trait InventoryInterface {
    fn generate_inventory(&self, invp_key: InvPKey) -> Option<InvRef>;
}

impl InventoryInterface for GameDataRef {
    fn generate_inventory(&self, invp_key: InvPKey) -> Option<InvRef> {
        // find given preset by key
        if let Some(preset) = self.borrow().inventory.get(&invp_key) {
            // create new inventory
            Some(preset.object.build())
        } else {
            None
        }
    }
}

impl InventoryInterface for WorldRef {
    fn generate_inventory(&self, invp_key: InvPKey) -> Option<InvRef> {
        self.borrow().data.generate_inventory(invp_key)
    }
}
