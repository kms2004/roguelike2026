use crate::prelude::*;

#[derive(Debug)]
pub struct Floor {
    pos: Vec2,
    char: char,
    colour: ColourDouble,
    /// floor doesn't have to have an inventory
    inventory: Option<InvRef>,
}

impl Floor {
    pub fn new(pos: impl Into<Vec2>) -> Floor {
        Floor {
            pos: pos.into(),
            char: ' ',
            colour: ColourDouble::default(),
            inventory: None,
        }
    }
}

impl Visual for Floor {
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

impl Environment for Floor {
    fn on_interact(&mut self, _entity: &EntityRef, _walk_in: bool) -> bool {
        // if self.inventory.is_some() {
        //     false
        // } else {
        //     true
        // }
        true
    }
}

impl Inventory for Floor {
    fn get_inventory(&self) -> Option<InvRef> {
        self.inventory.clone()
    }

    fn init_inventory(&mut self) -> Result<(), InventoryExistsError> {
        match self.inventory {
            Some(_) => Err(InventoryExistsError {}),
            None => {
                self.inventory = Some(InventoryStore::new().into());
                Ok(())
            }
        }
    }
}
