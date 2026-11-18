use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use crate::prelude::*;

pub enum ItemInteraction {
    /// picked up item is placed into entity's inventory
    /// motion is continued onto item's old position
    Pickup,
}

#[derive(Debug, Clone)]
pub struct ItemRef {
    mem: Rc<RefCell<dyn Item>>,
    id: usize,
}

impl ItemRef {
    pub fn new(item: Rc<RefCell<dyn Item>>, world: &mut World) -> ItemRef {
        let id = world.item_counter;
        world.item_counter += 1;
        ItemRef { mem: item, id }
    }
    pub fn borrow(&self) -> Ref<'_, dyn Item> {
        self.mem.borrow()
    }
    pub fn get_name(&self) -> String {
        self.mem.borrow().get_name()
    }
}

impl PartialEq for ItemRef {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for ItemRef {}

pub trait Item: std::fmt::Debug {
    // in-world interaction (walking into)
    fn on_interact(&mut self, entity_ref: &EntityRef) -> ItemInteraction;
    // on use in inventory
    fn on_use(&mut self, user_ref: &EntityRef, target_ref: Option<&EntityRef>);
    fn get_name(&self) -> String;
}

// impl Visual for Rc<RefCell<dyn Item>> {
//     fn get_pos(&self) -> Vec2 {
//         self.borrow().get_pos()
//     }

//     fn get_char(&self) -> char {
//         self.borrow().get_char()
//     }

//     fn get_colour(&self) -> ColourDouble {
//         self.borrow().get_colour()
//     }
// }
