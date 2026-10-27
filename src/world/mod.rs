use std::sync::MutexGuard;

use crate::prelude::*;

#[derive(Default)]
pub struct World {
    pub environment: Vec<EnvRef>,
    pub entities: Vec<EntityRef>,
    pub items: Vec<ItemRef>,
    pub log: GameDialogue,
    pub descriptions: Vec<DescRef>,
}

impl World {
    /// removes element of env on given position (if any) and inserts doors
    pub fn insert_doors(&mut self, pos: Vec2) {
        if let Some(env_id) = self
            .environment
            .iter()
            .enumerate()
            .find(|(_i, v)| v.get_pos() == pos)
            .map(|(i, _v)| i)
        {
            self.environment.remove(env_id);
        }
        self.environment.push(EnvPreset::Door.new(pos))
    }
    pub fn find_entity_at(&self, pos: Vec2) -> Option<&EntityRef> {
        self.entities
            .iter()
            .find(|entity| entity.borrow().get_pos() == pos)
    }
    pub fn find_item_at(&self, pos: Vec2) -> Option<&ItemRef> {
        self.items.iter().find(|entity| entity.get_pos() == pos)
    }
    pub fn find_env_at(&self, pos: Vec2) -> Option<&EnvRef> {
        self.environment
            .iter()
            .find(|entity| entity.get_pos() == pos)
    }
    pub fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2) {
        let mut new_pos = entity_ref.borrow().get_pos();
        new_pos.0 += v.0;
        new_pos.1 += v.1;
        if let Some(env_element) = self.find_env_at(new_pos)
            && !env_element.borrow_mut().on_interact(entity_ref)
        {
            return;
        }
        // TODO: FINISH ITEM INTERACTION
        if let Some(item_ref) = self.find_item_at(new_pos)
            && let mut item = item_ref.borrow_mut()
        {
            match item.on_interact(entity_ref) {
                ItemInteraction::Pickup => {}
            };
        }
        // TODO: Entity Interaction
        *entity_ref.borrow_mut().get_pos_mut() = new_pos;
    }
    pub fn push_into_buffer(
        visuals: &Vec<impl Visual>,
        buffer: &mut MutexGuard<'_, [(char, ColourDouble)]>,
        processed: &mut u8,
        updates: &mut u8,
        camera: &mut Vec2,
    ) {
        for object in visuals {
            *processed += 1;
            match object.get_index(*camera) {
                Some(index) => {
                    // println!("index:{}", index);
                    match buffer.get_mut(index as usize) {
                        Some(spot) => {
                            *updates += 1;
                            *spot = (object.get_char(), object.get_colour());
                        }
                        None => println!("cannot get mutable"),
                    }
                }
                None => println!("index doesn't exist"),
            }
        }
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

impl Into<Vec2> for Direction {
    fn into(self) -> Vec2 {
        match self {
            Direction::North => (0, -1),
            Direction::South => (0, 1),
            Direction::East => (1, 0),
            Direction::West => (-1, 0),
        }
    }
}
