use crate::{prelude::*, ui::scrollable_list};

pub struct InventoryTab {
    world_ref: WorldRef,
    selection: usize,
    is_foreign: bool,
    show_details: bool,
}

impl std::default::Default for InventoryTab {
    fn default() -> Self {
        Self {
            world_ref: Default::default(),
            selection: Default::default(),
            is_foreign: true,
            show_details: false,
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
    pub fn item_details(&self, ui_buffer: &mut Buffer) {
        if let Some(inv_ref) = self.get_inventory()
            && let Some(item) = inv_ref.borrow().get_item_ord(&self.selection)
        {
            let data_ref = self.world_ref.borrow().data.clone();
            let item = item.item(&data_ref);
            ui_buffer.push_text_colour((1, 1), &item.name, HIGHLIGHT_FG);
            ui_buffer.push_text_colour(
                (1, 2),
                &item.get_category_name(),
                Colour::BrightBlack.into(),
            );
            match item.category {
                ItemCategory::Consumable(_) => (),
                ItemCategory::Equip(_) => (),
                ItemCategory::Tool(weapon_stats) => {
                    ui_buffer.push_text((1, 3), &weapon_stats.weapon_type.to_string());
                    ui_buffer.push_text((1, 4), &weapon_stats.dice.to_string());
                }
                ItemCategory::Miscellaneous => (),
            }
        } else {
            ui_buffer.push_text_colour((1, 1), "No data", HIGHLIGHT_ERR_BG);
            ui_buffer.push_text((1, 2), &self.selection.to_string());
        }
    }
    pub fn item_list(&self, ui_buffer: &mut Buffer) {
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
    pub fn select_details(&mut self) {
        if self.show_details {
            self.show_details = false;
        } else {
            if let Some(inv_ref) = self.get_inventory()
                && inv_ref.borrow().len() > 0
            {
                self.show_details = true;
            }
        }
    }
}

impl InterfaceTab for InventoryTab {
    fn get_name(&self) -> &'static str {
        "Inventory"
    }

    fn key_press(&mut self, key: u8, _world: &mut WorldRef, _camera: &mut Camera) -> bool {
        match key {
            b'q' => return true,
            b'i' => self.select_details(),
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            _ => (),
        }
        false
    }
    fn update(&mut self) {
        if let Some(inv) = self.get_inventory() {
            self.selection = self.selection.min(inv.borrow().len() - 1);
        }
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "INVENTORY/");
        if self.is_foreign {
            ui_buffer.push_text((10, 0), &self.world_ref.get_invtab_name());
        } else {
            ui_buffer.push_text((10, 0), "PLAYER");
        };
        if self.show_details {
            self.item_details(ui_buffer);
        } else {
            self.item_list(ui_buffer);
        }
    }
}
