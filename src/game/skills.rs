use crate::prelude::*;

#[derive(Clone)]
pub struct Skill {
    name: String,
}

impl std::default::Default for Skill {
    fn default() -> Self {
        Self {
            name: Default::default(),
        }
    }
}

impl PartialEq for Skill {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
