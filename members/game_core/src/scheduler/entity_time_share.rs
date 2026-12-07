use crate::prelude::*;

pub struct EntityTimeShare {
    pub entity_ref: EntityRef,
    pub strategy: Box<dyn StrategyTrait>,
    pub finish_time: u64,
    pub action: Option<ActionHandler>,
}

impl EntityTimeShare {
    pub fn new(entity_ref: EntityRef, begin_time: u64, strategy: Box<dyn StrategyTrait>) -> Self {
        EntityTimeShare {
            entity_ref: entity_ref,
            strategy: strategy,
            finish_time: begin_time,
            action: None,
        }
    }
    pub fn with_finish_time(mut self, finish_time: u64) -> Self {
        self.finish_time = finish_time;
        self
    }
    pub fn with_action(mut self, action: ActionHandler) -> Self {
        self.action = Some(action);
        self
    }
}

impl std::cmp::PartialEq for EntityTimeShare {
    fn eq(&self, other: &Self) -> bool {
        self.finish_time == other.finish_time
    }
}

impl std::cmp::Eq for EntityTimeShare {}

impl std::cmp::PartialOrd for EntityTimeShare {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.finish_time.partial_cmp(&self.finish_time)
    }
}

impl std::cmp::Ord for EntityTimeShare {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.finish_time.cmp(&self.finish_time)
    }
}

pub trait TimeShareSource {
    fn as_time_share(self, strategy: Box<dyn StrategyTrait>) -> EntityTimeShare;
}

impl TimeShareSource for EntityRef {
    fn as_time_share(self, strategy: Box<dyn StrategyTrait>) -> EntityTimeShare {
        EntityTimeShare {
            entity_ref: self,
            finish_time: 0,
            action: None,
            strategy,
        }
    }
}
