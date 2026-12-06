use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

/// used for postponing and actually listing actions made in game-time.
pub enum ActionHandler {
    /// standing around... should be thrown out the queue
    Wait,
    Move(Direction),
    SimpleAttack(Direction),
    /// debug action used for tests
    Report(Rc<RefCell<Vec<String>>>),
}

impl ActionHandler {
    pub fn handle(&self, source: EntityRef, current_time: u64) -> Option<EntityTimeShare> {
        match self {
            ActionHandler::Wait => Some(EntityTimeShare::new(source, current_time + 1)),
            ActionHandler::Move(direction) => todo!(),
            ActionHandler::SimpleAttack(direction) => todo!(),
            ActionHandler::Report(callback) => {
                eprintln!("Time Share report from {}", source.borrow().get_name());
                callback
                    .borrow_mut()
                    .push(source.borrow().get_name().to_owned());
                None
            }
        }
    }
}
