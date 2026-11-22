use crate::prelude::*;

#[derive(Debug)]
pub struct Chest {
    pos: Vec2,
    char: char,
    colour: ColourDouble,
    /// floor doesn't have to have an inventory
    inv_ref: InvRef,
}

impl Chest {
    pub fn new(pos: impl Into<Vec2>, char: char, colour: ColourDouble, inv_ref: InvRef) -> Chest {
        Chest {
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
    fn on_interact(&mut self, _entity: &EntityRef, _walk_in: bool, log: &mut Log) -> bool {
        log.push_message(format!("Item count: {}", self.inv_ref.borrow().len()));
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
}
