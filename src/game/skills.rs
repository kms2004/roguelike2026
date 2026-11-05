use crate::prelude::*;

#[derive(Clone, Debug)]
pub struct Skill {
    pub name: String,
}

impl Reflection for Skill {
    fn reflect() -> &'static str {
        "Skill"
    }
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
