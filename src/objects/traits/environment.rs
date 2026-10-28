use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

/// Piece of environment, from walls to doors and items on the floor.
pub trait Environment: Visual {
    /// fires when one tries to walk on the tile
    /// returns false when entity cannot walk onto the tile
    fn on_interact(&mut self, entity: &EntityRef) -> bool;
}

pub type EnvRef = Rc<RefCell<dyn Environment>>;

impl Visual for EnvRef {
    fn get_pos(&self) -> Vec2 {
        self.borrow().get_pos()
    }

    fn get_char(&self) -> char {
        self.borrow().get_char()
    }

    fn get_colour(&self) -> ColourDouble {
        self.borrow().get_colour()
    }
}
