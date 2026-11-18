use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;
// pub trait Entity: Visual + MutVisual + Inventory {}

pub type EntityRef = Rc<RefCell<Entity>>;

#[derive(Debug)]
pub struct Entity {
    // desc_ref: Option<DescRef>,
    name: String,
    pos: Vec2,
    char: char,
    colour: ColourDouble,
    inventory: Option<InvRef>,
}

impl std::default::Default for Entity {
    fn default() -> Self {
        Self {
            // desc_ref: None,
            name: String::new(),
            pos: Vec2(0, 0),
            char: 'I',
            colour: Colour::White.into(),
            inventory: None,
        }
    }
}

impl Entity {
    pub fn pos(mut self, pos: Vec2) -> Entity {
        self.pos = pos;
        self
    }
    pub fn char(mut self, char: char) -> Entity {
        self.char = char;
        self
    }
    pub fn colour(mut self, colour: ColourDouble) -> Entity {
        self.colour = colour;
        self
    }
    pub fn name(mut self, name: impl ToString) -> Entity {
        self.name = name.to_string();
        self
    }
}

impl Visual for Entity {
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

impl MutVisual for Entity {
    fn get_pos_mut(&mut self) -> &mut Vec2 {
        &mut self.pos
    }
}

impl Inventory for Entity {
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

impl Visual for EntityRef {
    fn get_pos(&self) -> Vec2 {
        self.borrow().pos
    }

    fn get_char(&self) -> char {
        self.borrow().char
    }

    fn get_colour(&self) -> ColourDouble {
        self.borrow().colour
    }
}

// impl Described for Entity {
//     fn get_desc(&self) -> Option<&str> {
//         if let Some(reference) = &self.desc_ref {
//             Some(reference.desc())
//         } else {
//             None
//         }
//     }
//     fn get_name(&self) -> Option<&str> {
//         if let Some(reference) = &self.desc_ref {
//             Some(reference.name())
//         } else {
//             None
//         }
//     }
// }

impl Inventory for EntityRef {
    fn get_inventory(&self) -> Option<InvRef> {
        self.borrow().inventory.clone()
    }

    fn init_inventory(&mut self) -> Result<(), InventoryExistsError> {
        todo!()
    }
}
