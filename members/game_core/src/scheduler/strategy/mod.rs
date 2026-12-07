use crate::prelude::*;

mod guard;
mod idle;
mod patrol;
mod simple;

pub use guard::StrategyGuard;
pub use idle::StrategyIdle;
pub use patrol::StragetyPatrol;
pub use simple::StrategySimple;

pub trait StrategyTrait {
    fn process(
        &mut self,
        entity_ref: &EntityRef,
        world_ref: &WorldRef,
    ) -> Option<(u64, ActionHandler)>;
}
