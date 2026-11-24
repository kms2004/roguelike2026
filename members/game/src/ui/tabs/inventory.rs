use crate::{prelude::*, ui::scrollable_list};

pub struct InventoryTab {
    world_ref: WorldRef,
    selection: usize,
    is_foreign: bool,
}

impl std::default::Default for InventoryTab {
    fn default() -> Self {
        Self {
            world_ref: Default::default(),
            selection: Default::default(),
            is_foreign: true,
        }
    }
}

impl InventoryTab {
    pub fn get_inventory(&self) -> Option<InvRef> {
        if self.is_foreign {
            self.world_ref.get_invtab_inventory()
        } else {
            self.world_ref.get_player_inventory()
        }
    }
    pub fn new(world_ref: WorldRef) -> Self {
        Self {
            world_ref,
            ..Default::default()
        }
    }
    pub fn selection_up(&mut self) {
        self.selection = if self.selection == 0 {
            0
        } else {
            self.selection - 1
        };
    }
    pub fn selection_down(&mut self) {
        if let Some(inventory) = self.get_inventory() {
            self.selection = (inventory.borrow().len() - 1).min(self.selection + 1);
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
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            _ => (),
        }
        false
    }
    fn update(&mut self) {
        if let Some(inv) = self.get_inventory() {
            self.selection = self.selection.max(inv.borrow().len() - 1);
        }
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "INVENTORY/");
        if self.is_foreign {
            ui_buffer.push_text((10, 0), &self.world_ref.get_invtab_name());
        } else {
            ui_buffer.push_text((10, 0), "PLAYER");
        };
        let inventory_ref = if let Some(inventory_ref) = self.get_inventory() {
            inventory_ref
        } else {
            ui_buffer.push_text((0, 1), "no player or inventory");
            return;
        };
        let data_ref = self.world_ref.borrow().data.clone();
        let item_collection = ItemCollection::new(data_ref, inventory_ref);
        scrollable_list::draw_scrollable_list(
            ui_buffer,
            item_collection,
            self.selection,
            HEIGHT as usize,
            (0, 1),
        );
    }
}
