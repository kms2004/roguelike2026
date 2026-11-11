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

    fn key_press(
        &mut self,
        key: u8,
        world: &mut World,
        log: &mut Log,
        camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'q' => return true,
            _ => (),
        }
        false
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "INVENTORY");
    }
}
