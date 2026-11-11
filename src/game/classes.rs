use crate::prelude::*;

#[derive(Clone, Debug, Default)]
pub struct Class {
    pub name: String,
    pub requirements: Vec<ClassRequirements>,
    /// (tier,skillIndex)
    pub skills: Vec<(usize, SkillIndex)>,
}

impl std::fmt::Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Class {}\nRequirements\n{:#?}\nSkills\n{:#?}",
            self.name, self.requirements, self.skills
        )
    }
}

impl Reflection for Class {
    fn reflect() -> &'static str {
        "Class"
    }
}

// impl std::default::Default for Class {
//     fn default() -> Self {
//         Self {
//             name: Default::default(),
//             requirements: Default::default(),
//             skills: Default::default(),
//         }
//     }
// }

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
