use crate::prelude::*;

#[derive(Debug)]
pub struct Chest {
    name: String,
    pos: Vec2,
    char: char,
    colour: ColourDouble,
    /// floor doesn't have to have an inventory
    inv_ref: InvRef,
}

impl Chest {
    pub fn new(
        pos: impl Into<Vec2>,
        name: String,
        char: char,
        colour: ColourDouble,
        inv_ref: InvRef,
    ) -> Chest {
        Chest {
            name,
            pos: pos.into(),
            char,
            colour,
            inv_ref,
        }
    }
}

impl Visual for Chest {
    fn get_pos(&self) -> Vec2 {
        self.pos
    }

    fn get_char(&self) -> char {
        self.char
    }

    fn get_colour(&self) -> ColourDouble {
        self.colour
    }
}

impl Environment for Chest {
    fn on_interact(
        &mut self,
        _entity: &EntityRef,
        _walk_in: bool,
        world_ref: &mut WorldRef,
    ) -> bool {
        world_ref.set_invtab_inventory(self.name.clone(), self.inv_ref.clone());
        // world_ref.se w
        _ = COMMAND_QUEUE.write(FocusTarget::Interface.into());
        _ = COMMAND_QUEUE.write(GameCommand::InterfaceMenu("inventory"));
        false
    }
}

impl Inventory for Chest {
    fn get_inventory(&self) -> Option<InvRef> {
        Some(self.inv_ref.clone())
    }

    fn init_inventory(&mut self) -> Result<(), InventoryExistsError> {
        // on creation inventory is also created
        Err(InventoryExistsError {})
    }

    fn set_inventory(&mut self, inv_ref: InvRef) {
        self.inv_ref = inv_ref
    }
}
