use crate::prelude::*;

pub struct StrategyGuard {
    min_distance: i32,
    max_distance: i32,
    target: Option<EntityRef>,
}

impl StrategyTrait for StrategyGuard {
    fn process(
        &mut self,
        entity_ref: &EntityRef,
        world_ref: &WorldRef,
    ) -> Option<(u64, ActionHandler)> {
        todo!()
    }
}
