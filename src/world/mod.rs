mod selector;

pub use selector::*;

use std::{cell::RefCell, rc::Rc, sync::MutexGuard};

use crate::prelude::*;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct InsertionError;

#[derive(Debug)]
pub struct NotFound;

#[derive(Default)]
pub struct World {
    pub environment: Vec<EnvRef>,
    pub entities: Vec<EntityRef>,
    // pub items: Vec<ItemRef>,
    pub item_counter: usize,
    pub log: GameDialogue,
    pub descriptions: Vec<DescRef>,
    pub selector: AreaSelector,
}

impl World {
    pub fn entity_push(&mut self, entity: EntityRef) -> Result<(), InsertionError> {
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
            return Err(InsertionError);
        }
        self.entities.push(entity);
        Ok(())
    }
    pub fn env_push(&mut self, object: EnvRef) -> Result<(), InsertionError> {
        // cannot insert with entity or environment object already there
        if self
            .entities
            .iter()
            .any(|x| x.get_pos() == object.get_pos())
            || self
                .environment
                .iter()
                .any(|x| x.get_pos() == object.get_pos())
        {
            return Err(InsertionError);
        }
        self.environment.push(object);
        Ok(())
    }
    pub fn entity_remat(&mut self, pos: Vec2) -> Result<(), NotFound> {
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

    pub fn env_remat(&mut self, pos: Vec2) -> Result<(), NotFound> {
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

    pub fn new_item(&mut self, item: Rc<RefCell<dyn Item>>) -> ItemRef {
        ItemRef::new(item, self)
    }
    /// removes element of env on given position (if any) and inserts doors
    pub fn insert_doors(&mut self, pos: impl Into<Vec2>) {
        let pos = pos.into();
        if let Some(env_id) = self
            .environment
            .iter()
            .enumerate()
            .find(|(_i, v)| v.get_pos() == pos)
            .map(|(i, _v)| i)
        {
            self.environment.remove(env_id);
        }
        self.environment.push(EnvPreset::Door.build(pos))
    }
    pub fn find_entity_at(&self, pos: Vec2) -> Option<&EntityRef> {
        self.entities
            .iter()
            .find(|entity| entity.borrow().get_pos() == pos)
    }
    pub fn find_env_at(&self, pos: Vec2) -> Option<&EnvRef> {
        self.environment
            .iter()
            .find(|entity| entity.get_pos() == pos)
    }
    pub fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2, _log: &mut Log) {
        let mut new_pos = entity_ref.borrow().get_pos();
        new_pos.0 += v.0;
        new_pos.1 += v.1;
        if let Some(env_element) = self.find_env_at(new_pos)
            && !env_element.borrow_mut().on_interact(entity_ref, true)
        {
            return;
        }
        // TODO: Entity Interaction
        *entity_ref.borrow_mut().get_pos_mut() = new_pos;
    }
    /// assume normal vector for dir
    pub fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2, log: &mut Log) {
        if let Some(object) = self.find_env_at(entity_ref.get_pos() + dir) {
            object.borrow_mut().on_interact(entity_ref, false);
        } else {
            log.push_message("nothing to interact with");
        }
    }
    pub fn push_into_buffer(
        visuals: &[impl Visual],
        buffer: &mut MutexGuard<'_, [(char, ColourDouble)]>,
        processed: &mut u8,
        updates: &mut u8,
        camera: &mut Camera,
        highlights: &Vec<Vec2>,
    ) {
        visuals.iter().for_each(|object| {
            *processed += 1;
            if let Some(index) = object.get_index(camera.pos())
                && let Some(spot) = buffer.get_mut(index as usize)
            {
                *updates += 1;
                *spot = (object.get_char(), object.get_colour());
            }
        });
        highlights.iter().for_each(|pos| {
            if let Some(index) = pos.get_index(camera.pos())
                && let Some(spot) = buffer.get_mut(index as usize)
            {
                spot.1 = spot.1.with_bg(Colour::Green)
            }
        });
    }
}

pub enum Direction {
    /// up
    North,
    /// down
    South,
    /// right
    East,
    /// left
    West,
}

///  up
pub const NORTH: Vec2 = Vec2(0, -1);
/// down
pub const SOUTH: Vec2 = Vec2(0, 1);
/// right
pub const EAST: Vec2 = Vec2(1, 0);
/// left
pub const WEST: Vec2 = Vec2(-1, 0);

impl From<Direction> for Vec2 {
    fn from(val: Direction) -> Self {
        match val {
            Direction::North => NORTH,
            Direction::South => SOUTH,
            Direction::East => EAST,
            Direction::West => WEST,
        }
    }
}

impl TryFrom<u8> for Direction {
    fn try_from(value: u8) -> Result<Self, ()> {
        match value {
            b'w' => Ok(Direction::North),
            b's' => Ok(Direction::South),
            b'd' => Ok(Direction::East),
            b'a' => Ok(Direction::West),
            _ => Err(()),
        }
    }

    type Error = ();
}
