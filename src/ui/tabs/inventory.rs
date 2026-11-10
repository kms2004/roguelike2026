use crate::prelude::*;

pub struct InventoryTab {}

impl InventoryTab {
    pub fn new() -> Self {
        InventoryTab {}
    }
}

impl InterfaceTab for InventoryTab {
    fn get_name(&self) -> &'static str {
        "Inventory"
    }

    fn update(&mut self, world: &mut Window) {
        ()
    }

    fn key_press(&mut self, code: char) {
        ()
    }
}
