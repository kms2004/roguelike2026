mod element_map;
mod selector;

pub use selector::*;

use std::{cell::RefCell, rc::Rc, sync::MutexGuard};

use crate::prelude::*;

#[cfg(test)]
mod tests;

/// Position is taken, could be more descriptive
#[derive(Debug)]
pub struct InsertionError;

#[derive(Debug)]
pub struct NotFound;

#[derive(Default, Debug)]
pub struct World {
    pub environment: Vec<EnvRef>,
    pub entities: Vec<EntityRef>,
    // pub items: Vec<ItemRef>,
    pub item_counter: usize,
    pub log: GameDialogue,
    // pub descriptions: Vec<DescRef>,
    pub selector: AreaSelector,
    pub data: Rc<RefCell<GameData>>,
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
    pub fn env_insert(
        &mut self,
        preset_index: EnvKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlaceingError> {
        let pos = pos.into();
        let data_ref = self.data.clone();
        let data = data_ref.borrow();
        if let Some(preset) = data.environment.get(&preset_index) {
            let object = preset.build(pos)?;
            if force {
                _ = self.free_space(pos);
            }
            // TODO: INSERT
            self.environment.push(object);
            Ok(())
        } else {
            Err(PlaceingError::PresetNotFound)
        }
    }
    pub fn entity_insert(
        &mut self,
        preset_index: EntPKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlaceingError> {
        let pos = pos.into();
        let data_ref = self.data.clone();
        let data = data_ref.borrow();
        if let Some(preset) = data.entities.get(&preset_index) {
            let object = preset.build(pos);
            if force {
                _ = self.free_space(pos);
            }
            // TODO: INSERT
            self.entities.push(object);
            Ok(())
        } else {
            Err(PlaceingError::PresetNotFound)
        }
    }

    // returns Err on nothing being there
    pub fn free_space(&mut self, pos: impl Into<Vec2>) -> Result<(), ()> {
        match self.position_free(pos) {
            Ok(_) => Err(()),
            Err(err) => {
                match err {
                    MapOccupier::EnvObject(index) => {
                        self.environment.remove(index);
                    }
                    MapOccupier::Entitiy(index) => {
                        self.entities.remove(index);
                    }
                }
                Ok(())
            }
        }
        // Ok(())
    }
    pub fn position_free(&mut self, pos: impl Into<Vec2>) -> Result<(), MapOccupier> {
        let pos = pos.into();
        if let Some((k, _)) = self
            .entities
            .iter()
            .enumerate()
            .filter(|(_, x)| x.get_pos() == pos)
            .last()
        {
            return Err(MapOccupier::Entitiy(k));
        }
        if let Some((k, _)) = self
            .environment
            .iter()
            .enumerate()
            .filter(|(_, x)| x.get_pos() == pos)
            .last()
        {
            return Err(MapOccupier::EnvObject(k));
        }
        return Ok(());
    }
    pub fn env_push(&mut self, object: EnvRef) -> Result<(), InsertionError> {
        // cannot insert with entity or environment object already there
        if self.position_free(object.get_pos()).is_err() {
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
        highlights: &[Vec2],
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

pub enum MapOccupier {
    EnvObject(usize),
    Entitiy(usize),
}
