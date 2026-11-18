use crate::prelude::*;

#[derive(Debug)]
pub struct Food {
    name: String,
    effects: Vec<StatEffect>,
}

impl Food {
    pub fn new(name: impl ToString, effects: Vec<StatEffect>) -> Food {
        Food {
            effects,
            name: name.to_string(),
        }
    }
    pub fn single(name: impl ToString, effect: StatEffect) -> Food {
        Food {
            effects: vec![effect],
            name: name.to_string(),
        }
    }
}
impl Item for Food {
    /// picking up food doesn't do anything special
    fn on_interact(&mut self, _entity_ref: &EntityRef) -> ItemInteraction {
        ItemInteraction::Pickup
    }

    /// consuming should
    fn on_use(&mut self, _user_ref: &EntityRef, _target_ref: Option<&EntityRef>) {
        todo!()
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }
}
