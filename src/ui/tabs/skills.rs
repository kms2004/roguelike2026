use crate::prelude::*;

pub struct SkillsTab {}

impl SkillsTab {
    pub fn new() -> Self {
        SkillsTab {}
    }
}

impl InterfaceTab for SkillsTab {
    fn get_name(&self) -> &'static str {
        "Skills"
    }

    fn update(&mut self, world: &mut Window) {
        ()
    }

    fn key_press(&mut self, code: char) {
        ()
    }
}
