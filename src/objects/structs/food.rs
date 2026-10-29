use crate::prelude::*;

#[derive(Debug)]
pub struct Food {
    effects: Vec<StatEffect>,
}

impl Food {
    pub fn new(effects: Vec<StatEffect>) -> Food {
        Food { effects }
    }
    pub fn single(effect: StatEffect) -> Food {
        Food {
            effects: Vec::from([effect]),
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
}
