use crate::prelude::*;

pub struct InventoryTab {
    world_ref: WorldRef,
}

impl InventoryTab {
    pub fn new(world_ref: WorldRef) -> Self {
        Self { world_ref }
    }
}

impl InterfaceTab for InventoryTab {
    fn get_name(&self) -> &'static str {
        "Inventory"
    }

    fn key_press(
        &mut self,
        key: u8,
        _world: &mut WorldRef,
        _log: &mut Log,
        _camera: &mut Camera,
        _flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'q' => return true,
            b'w' => (),
            _ => (),
        }
        false
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "INVENTORY");
    }
}
