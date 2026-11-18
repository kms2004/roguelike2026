use crate::prelude::*;

#[derive(Debug)]
pub struct Weapon {
    name: String,
}

impl Item for Weapon {
    fn on_interact(&mut self, _entity_ref: &EntityRef) -> ItemInteraction {
        todo!()
    }

    fn on_use(&mut self, _user_ref: &EntityRef, _target_ref: Option<&EntityRef>) {
        todo!()
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }
}

impl Visual for Weapon {
    fn get_pos(&self) -> Vec2 {
        todo!()
    }

    fn get_char(&self) -> char {
        todo!()
    }

    fn get_colour(&self) -> ColourDouble {
        todo!()
    }
}
