mod element_map;
mod map;
mod selector;
mod world_interface;

pub use map::*;
pub use selector::*;
pub use world_interface::*;

use std::{cell::RefCell, rc::Rc, sync::MutexGuard};

use crate::prelude::*;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct NotFound;

pub type WorldRef = Rc<RefCell<World>>;

#[derive(Default, Debug)]
pub struct World {
    pub player: Option<EntityRef>,
    pub map: MapRef,
    // TODO: Can I remove it
    pub item_counter: usize,
    // pub log: GameDialogue,
    // pub descriptions: Vec<DescRef>,
    pub area_selector: AreaSelector,
    pub invtab_selector: InvTabSelector,
    pub data: GameDataRef,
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

impl From<&Direction> for Vec2 {
    fn from(val: &Direction) -> Self {
        match val {
            Direction::North => NORTH,
            Direction::South => SOUTH,
            Direction::East => EAST,
            Direction::West => WEST,
        }
    }
}

impl TryFrom<Vec2> for Direction {
    type Error = ();

    fn try_from(value: Vec2) -> Result<Self, Self::Error> {
        Ok(match value {
            NORTH => Direction::North,
            SOUTH => Direction::South,
            EAST => Direction::East,
            WEST => Direction::West,
            _ => return Err(()),
        })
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
