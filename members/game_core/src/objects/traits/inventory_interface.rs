use crate::prelude::*;

pub trait InventoryInterface {
    fn generate_inventory(&self, invp_key: InvPKey) -> Option<InvRef>;
}

impl InventoryInterface for WorldRef {
    fn generate_inventory(&self, invp_key: InvPKey) -> Option<InvRef> {
        // find given preset by key
        let data_ref = self.borrow().data.clone();
        if let Some(preset) = data_ref.borrow().inventory.get(&invp_key) {
            preset;
            // create new inventory
            Some(preset.object.build())
        } else {
            None
        }
    }
}
