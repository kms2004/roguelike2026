use crate::prelude::*;

mod guard;
mod patrol;
mod simple;

pub trait StrategyTrait {
    fn process(&mut self, entity_ref: &EntityRef, world_ref: &WorldRef) -> Option<ActionHandler>;
}
