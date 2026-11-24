use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;

pub type MapRef = Rc<RefCell<Map>>;

#[derive(Default, Debug)]
pub struct Map {
    pub environment: Vec<EnvRef>,
    pub entities: Vec<EntityRef>,
}

pub trait MapInterface {
    fn get_entity(&self, index: usize) -> Option<EntityRef>;
    fn entity_push(&mut self, entity: EntityRef) -> Result<(), PlacingError>;
    fn entity_remat(&mut self, pos: Vec2) -> Result<(), NotFound>;
    fn env_remat(&mut self, pos: Vec2) -> Result<(), NotFound>;
    fn find_entity_at(&self, pos: Vec2) -> Option<EntityRef>;
    fn find_env_at(&self, pos: Vec2) -> Option<EnvRef>;
    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2, log: &mut Log);
    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2, log: &mut Log);
}

impl MapInterface for Map {
    fn entity_push(&mut self, entity: EntityRef) -> Result<(), PlacingError> {
        // cannot insert with entity or environment object already there
        if self
            .entities
            .iter()
            .any(|x| x.get_pos() == entity.get_pos())
            || self
                .environment
                .iter()
                .any(|x| x.get_pos() == entity.get_pos())
        {
            return Err(PlacingError::PositionTaken);
        }
        self.entities.push(entity);
        Ok(())
    }
    fn entity_remat(&mut self, pos: Vec2) -> Result<(), NotFound> {
        match self
            .entities
            .iter()
            .enumerate()
            .find(|(_, entity)| entity.get_pos() == pos)
        {
            Some((index, _)) => {
                self.entities.remove(index);
                Ok(())
            }
            None => Err(NotFound),
        }
    }

    fn env_remat(&mut self, pos: Vec2) -> Result<(), NotFound> {
        match self
            .environment
            .iter()
            .enumerate()
            .find(|(_, object)| object.get_pos() == pos)
        {
            Some((index, _)) => {
                self.environment.remove(index);
                Ok(())
            }
            None => Err(NotFound),
        }
    }

    fn find_entity_at(&self, pos: Vec2) -> Option<EntityRef> {
        self.entities
            .iter()
            .find(|entity| entity.borrow().get_pos() == pos)
            .cloned()
    }
    fn find_env_at(&self, pos: Vec2) -> Option<EnvRef> {
        self.environment
            .iter()
            .find(|entity| entity.get_pos() == pos)
            .cloned()
    }
    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2, log: &mut Log) {
        let mut new_pos = entity_ref.borrow().get_pos();
        new_pos.0 += v.0;
        new_pos.1 += v.1;
        if let Some(env_element) = self.find_env_at(new_pos)
            && !env_element.borrow_mut().on_interact(entity_ref, true, log)
        {
            return;
        }
        // TODO: Entity Interaction
        *entity_ref.borrow_mut().get_pos_mut() = new_pos;
    }
    /// assume normal vector for dir
    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2, log: &mut Log) {
        if let Some(object) = self.find_env_at(entity_ref.get_pos() + dir) {
            object.borrow_mut().on_interact(entity_ref, false, log);
        } else {
            log.push_message("nothing to interact with");
        }
    }

    fn get_entity(&self, index: usize) -> Option<EntityRef> {
        match self.entities.get(index) {
            Some(entity) => Some(entity.clone()),
            None => None,
        }
    }
}

impl MapInterface for WorldRef {
    fn entity_push(&mut self, entity: EntityRef) -> Result<(), PlacingError> {
        self.borrow_mut().map.borrow_mut().entity_push(entity)
    }

    fn entity_remat(&mut self, pos: Vec2) -> Result<(), NotFound> {
        self.borrow_mut().map.borrow_mut().entity_remat(pos)
    }

    fn env_remat(&mut self, pos: Vec2) -> Result<(), NotFound> {
        self.borrow_mut().map.borrow_mut().env_remat(pos)
    }

    fn find_entity_at(&self, pos: Vec2) -> Option<EntityRef> {
        self.borrow_mut().map.borrow().find_entity_at(pos)
    }

    fn find_env_at(&self, pos: Vec2) -> Option<EnvRef> {
        self.borrow_mut().map.borrow().find_env_at(pos)
    }

    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2, log: &mut Log) {
        self.borrow_mut()
            .map
            .borrow_mut()
            .move_by(entity_ref, v, log);
    }

    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2, log: &mut Log) {
        self.borrow_mut()
            .map
            .borrow_mut()
            .interact(entity_ref, dir, log);
    }

    fn get_entity(&self, index: usize) -> Option<EntityRef> {
        self.borrow_mut().map.borrow().get_entity(index)
    }
}
