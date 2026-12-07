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
    pub fn handle(&self, source: &EntityRef, current_time: u64, world_ref: &mut WorldRef) {
        match self {
            ActionHandler::Wait => (),
            ActionHandler::Move(direction) => world_ref.move_by(source, direction.into()),
            ActionHandler::SimpleAttack(direction) => {
                if let Some(target) =
                    world_ref.find_entity_at(source.get_pos() + Vec2::from(direction))
                {
                    source.borrow_mut().contest(
                        &mut target.borrow_mut(),
                        &world_ref.borrow().data,
                        false,
                    );
                }
            }
            ActionHandler::Report(callback) => {
                eprintln!("Time Share report from {}", source.borrow().get_name());
                callback
                    .borrow_mut()
                    .push(source.borrow().get_name().to_owned());
            }
        }
    }
}
