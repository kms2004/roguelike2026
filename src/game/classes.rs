use crate::prelude::*;

#[derive(Clone)]
pub struct Class {
    name: String,
    requirements: Vec<ClassRequirements>,
    skills: Vec<(usize, SkillIndex)>,
}

impl std::default::Default for Class {
    fn default() -> Self {
        Self {
            name: Default::default(),
            requirements: Default::default(),
            skills: Default::default(),
        }
    }
}

impl PartialEq for Class {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

#[derive(Copy, Clone, Debug)]
pub enum ClassRequirements {
    /// player of min level
    Level(usize),
    /// player has given class
    Class(ClassIndex),
    /// player maxed given class
    MaxClass(ClassIndex),
    /// player is of given race
    Race(RaceIndex),
}
