use crate::{prelude::*, ui::scrollable_list};

pub struct InventoryTab {
    world_ref: WorldRef,
    selection: usize,
}

impl InventoryTab {
    pub fn new(world_ref: WorldRef) -> Self {
        Self {
            world_ref,
            selection: 0,
        }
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
        let inventory_ref = if let Some(player) = self.world_ref.get_player()
            && let Some(inventory_ref) = player.get_inventory()
        {
            inventory_ref
        } else {
            ui_buffer.push_text((0, 1), "no player or inventory");
            return;
        };
        let inventory = inventory_ref.borrow();
        scrollable_list::draw_scrollable_list(
            ui_buffer,
            inventory.get_stacks(),
            self.selection,
            HEIGHT as usize,
            (0, 1),
        );
    }
}
