use crate::prelude::*;
use std::{cell::RefCell, collections::BinaryHeap, rc::Rc};

mod combat_simulation;
mod entity_time_share;
mod handler;
mod strategy;

pub use combat_simulation::*;
pub use entity_time_share::*;
pub use handler::*;
pub use strategy::*;

/// Order of events is handled with a priority queue;
/// Underlaying structure is binary heap (std implementation);
/// This heap is max, but uses standard comparison traits;
/// Thus their implementation down the line is REVERSED;
/// EntityTimeShare that is "greater" is the one which will occure quicker;
#[derive(Default)]
pub struct Scheduler {
    data: BinaryHeap<EntityTimeShare>,
    current_time: u64,
}

impl Scheduler {
    pub fn register_entity(&mut self, entity_ref: EntityRef, strategy: Box<dyn StrategyTrait>) {
        self.data.push(EntityTimeShare::new(
            entity_ref,
            self.current_time,
            strategy,
        ))
    }
    pub fn register_entity_postpone(
        &mut self,
        entity_ref: EntityRef,
        strategy: Box<dyn StrategyTrait>,
        offset: u64,
    ) {
        self.data.push(EntityTimeShare::new(
            entity_ref,
            self.current_time + offset,
            strategy,
        ))
    }
    pub fn push_time_share(&mut self, entity_time_share: EntityTimeShare) -> Result<(), ()> {
        if self.current_time > entity_time_share.finish_time {
            return Err(());
        }
        self.data.push(entity_time_share);
        Ok(())
    }
    pub fn proceed(&mut self, world_ref: &mut WorldRef) {
        while !self.data.is_empty() {
            // check top if current top element exists and is of current time
            if let Some(share) = self.data.peek()
                && share.finish_time > self.current_time
            {
                // println!("{}?={}", share.finish_time, self.current_time);
                break;
            }
            let mut share = self
                .data
                .pop()
                .expect("After checking (.peek) element's parameters, it didn't exist (.pop)");
            // println!("{}\n", share.entity_ref.borrow().get_name());
            if let Some(action) = &share.action {
                // println!("HANDLING ACTION");
                action.handle(&share.entity_ref, self.current_time, world_ref);
            }
            if let Some((time, new_action)) = share.strategy.process(&share.entity_ref, world_ref) {
                share.action = Some(new_action);
                share.finish_time += time;
                _ = self.push_time_share(share);
            }
        }
        self.current_time += 1;
    }
    pub fn clear(&mut self) {
        self.data.clear();
    }
    pub fn reset_time(&mut self) {
        self.current_time = 0;
    }
}

#[test]
pub fn test_scheduler_1() -> Result<(), ()> {
    let mut scheduler = Scheduler::default();
    let mut world_ref = World::default().into_ref();
    let callback_ref = Rc::new(RefCell::new(Vec::new()));
    scheduler.push_time_share(
        Entity::default()
            .name("Entity1")
            .into_ref()
            .as_time_share(Box::new(StrategyIdle::default()))
            .with_finish_time(scheduler.current_time + 2)
            .with_action(ActionHandler::Report(callback_ref.clone())),
    )?;
    scheduler.push_time_share(
        Entity::default()
            .name("Entity2")
            .into_ref()
            .as_time_share(Box::new(StrategyIdle::default()))
            .with_finish_time(scheduler.current_time + 1)
            .with_action(ActionHandler::Report(callback_ref.clone())),
    )?;
    scheduler.push_time_share(
        Entity::default()
            .name("Entity3")
            .into_ref()
            .as_time_share(Box::new(StrategyIdle::default()))
            .with_finish_time(scheduler.current_time + 3)
            .with_action(ActionHandler::Report(callback_ref.clone())),
    )?;
    while scheduler.data.len() > 0 {
        scheduler.proceed(&mut world_ref);
    }
    let callback = callback_ref.borrow();
    assert!("Entity2" == callback.get(0).unwrap());
    assert!("Entity1" == callback.get(1).unwrap());
    assert!("Entity3" == callback.get(2).unwrap());
    Ok(())
}
