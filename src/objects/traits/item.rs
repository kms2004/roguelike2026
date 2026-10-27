use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

pub enum ItemInteraction {
    /// picked up item is placed into entity's inventory
    /// motion is continued onto item's old position
    Pickup,
}

pub type ItemRef = Rc<RefCell<dyn Item>>;

pub trait Item: Visual + std::fmt::Debug {
    // in-world interaction (walking into)
    fn on_interact(&mut self, entity_ref: &EntityRef) -> ItemInteraction;
    // on use in inventory
    fn on_use(&mut self, user_ref: &EntityRef, target_ref: Option<&EntityRef>);
}

impl Visual for Rc<RefCell<dyn Item>> {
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
