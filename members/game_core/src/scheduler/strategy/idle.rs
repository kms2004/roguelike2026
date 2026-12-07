use crate::loader::StrategyTrait;

#[derive(Default)]
pub struct StrategyIdle {}

impl StrategyTrait for StrategyIdle {
    fn process(
        &mut self,
        _entity_ref: &crate::prelude::EntityRef,
        _world_ref: &crate::prelude::WorldRef,
    ) -> Option<(u64, crate::prelude::ActionHandler)> {
        None
    }
}
