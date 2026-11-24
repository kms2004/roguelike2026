use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;
use std::fmt::Debug;

/// Piece of environment, from walls to doors and items on the floor.
pub trait Environment: Visual + Debug {
    /// fires when one tries to walk on the tile
    /// returns false when entity cannot walk onto the tile
    /// flag walk_in provides distinction for cases when interaction is a result of moving the entity
    /// DUE TO BEING CALLED FROM INSIDE MAP, U CANNOT BORROW MAP INSIDE THIS METHOD
    fn on_interact(
        &mut self,
        _entity_ref: &EntityRef,
        _walk_in: bool,
        _log: &mut Log,
        _world: &mut WorldRef,
    ) -> bool {
        false
    }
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
